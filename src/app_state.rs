use crate::configuration::{MonitorType, MonitoringItem};
use chrono::{DateTime, Utc};
use rppal::gpio::OutputPin;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

const MAX_ITEM_ALERTS: usize = 100;
const MAX_HISTORY_ALERTS: usize = 1000;

#[derive(Debug, Clone, Serialize)]
pub struct AlertRecord {
    pub id: u64,
    pub item_name: String,
    pub message: String,
    pub created_at: DateTime<Utc>,
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemSummary {
    pub item_name: String,
    pub display_name: String,
    pub monitor_type: MonitorType,
    pub alert_enabled: bool,
    pub currently_alerting: bool,
    pub total_alerts: usize,
}

#[derive(Debug, Clone)]
struct ItemState {
    item_name: String,
    display_name: String,
    monitor_type: MonitorType,
    alert_enabled: bool,
    alerts: Vec<AlertRecord>,
    next_id: u64,
}

impl ItemState {
    fn new(item: MonitoringItem) -> Self {
        let display_name = item.display_name.unwrap_or_else(|| item.name.clone());
        Self {
            monitor_type: item.monitor_type,
            item_name: item.name,
            display_name,
            alert_enabled: true,
            alerts: Vec::new(),
            next_id: 1,
        }
    }

    fn push_alert(&mut self, message: String) -> AlertRecord {
        if let Some(existing) = self.alerts.iter_mut().rev().find(|a| !a.resolved) {
            existing.message = message;
            return existing.clone();
        }
        let record = AlertRecord {
            item_name: self.item_name.clone(),
            id: self.next_id,
            message,
            created_at: Utc::now(),
            resolved: false,
        };
        self.next_id += 1;
        self.alerts.push(record.clone());
        if self.alerts.len() > MAX_ITEM_ALERTS {
            let _ = self.alerts.drain(0..self.alerts.len() - MAX_ITEM_ALERTS);
        }
        record
    }

    fn resolve_latest(&mut self) -> Option<AlertRecord> {
        if let Some(last) = self.alerts.iter_mut().rev().find(|a| !a.resolved) {
            last.resolved = true;
            return Some(last.clone());
        }
        None
    }

    fn summary(&self) -> ItemSummary {
        let currently_alerting = matches!(self.alerts.last(), Some(a) if !a.resolved);
        let total_alerts = self.alerts.len();

        ItemSummary {
            item_name: self.item_name.clone(),
            display_name: self.display_name.clone(),
            monitor_type: self.monitor_type.clone(),
            alert_enabled: self.alert_enabled,
            currently_alerting,
            total_alerts,
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    source_healthy: AtomicBool,
    items: Mutex<HashMap<String, ItemState>>,
    history: Mutex<Vec<AlertRecord>>,
    gpio_pin: Mutex<OutputPin>,
}

impl AppState {
    pub fn new(monitoring_items: Vec<MonitoringItem>, relay_gpio_pin: Mutex<OutputPin>) -> Self {
        let items = monitoring_items
            .into_iter()
            .map(|item| (item.name.clone(), ItemState::new(item)))
            .collect();
        Self {
            source_healthy: AtomicBool::new(true),
            items: Mutex::new(items),
            history: Mutex::new(Vec::new()),
            gpio_pin: relay_gpio_pin,
        }
    }

    pub fn source_healthy(&self) -> bool {
        self.source_healthy.load(Ordering::SeqCst)
    }

    pub fn set_source_health(&self, healthy: bool) {
        self.source_healthy.store(healthy, Ordering::SeqCst);
    }

    pub fn list_summaries(&self) -> Vec<ItemSummary> {
        let items = self.items.lock().expect("item store poisoned");
        items.values().map(|i| i.summary()).collect()
    }

    pub fn set_enabled(&self, item_name: &str, enabled: bool) -> Option<bool> {
        let mut items = self.items.lock().expect("item store poisoned");
        let item = items.get_mut(item_name)?;
        item.alert_enabled = enabled;
        let resolved_now = if !enabled {
            item.resolve_latest()
        } else {
            None
        };
        if let Some(r) = resolved_now
            && let Some(entry) = self
                .history
                .lock()
                .expect("history store poisoned")
                .iter_mut()
                .rev()
                .find(|h| h.item_name == r.item_name && h.id == r.id)
        {
            entry.resolved = true;
        }
        Some(enabled)
    }

    pub fn is_enabled(&self, item_name: &str) -> Option<bool> {
        let items = self.items.lock().expect("item store poisoned");
        items.get(item_name).map(|i| i.alert_enabled)
    }

    pub fn add_alert(&self, item_name: &str, message: impl Into<String>) -> Option<AlertRecord> {
        let mut items = self.items.lock().expect("item store poisoned");
        let item = items.get_mut(item_name);
        if item.is_none() {
            tracing::error!("Attempted to add alert for unknown item: {}", item_name);
            return None;
        }
        let item = item.unwrap();
        if !item.alert_enabled {
            return None;
        }
        let record = item.push_alert(message.into());
        let mut history = self.history.lock().expect("history store poisoned");
        if let Some(entry) = history
            .iter_mut()
            .rev()
            .find(|h| h.item_name == item_name && h.id == record.id)
        {
            entry.message = record.message.clone();
        } else {
            history.push(record.clone());
        }
        if history.len() > MAX_HISTORY_ALERTS {
            let len = history.len();
            let _ = history.drain(0..len - MAX_HISTORY_ALERTS);
        }
        Some(record)
    }

    pub fn resolve(&self, item_name: &str) -> Option<AlertRecord> {
        let mut items = self.items.lock().expect("item store poisoned");
        let item = items.get_mut(item_name)?;
        let resolved = item.resolve_latest()?;
        if let Some(entry) = self
            .history
            .lock()
            .expect("history store poisoned")
            .iter_mut()
            .rev()
            .find(|h| h.item_name == item_name && h.id == resolved.id)
        {
            entry.resolved = true;
        }
        Some(resolved)
    }

    pub fn set_enabled_type(&self, monitor_type: &MonitorType, enabled: bool) -> Vec<String> {
        let mut items = self.items.lock().expect("item store poisoned");
        let mut updated = Vec::new();
        let mut resolved_now = Vec::new();
        for (name, item) in items.iter_mut() {
            if &item.monitor_type == monitor_type {
                item.alert_enabled = enabled;
                if !enabled && let Some(r) = item.resolve_latest() {
                    resolved_now.push(r);
                }
                updated.push(name.clone());
            }
        }
        if !resolved_now.is_empty() {
            let mut history = self.history.lock().expect("history store poisoned");
            for r in resolved_now {
                if let Some(entry) = history
                    .iter_mut()
                    .rev()
                    .find(|h| h.item_name == r.item_name && h.id == r.id)
                {
                    entry.resolved = true;
                }
            }
        }
        updated
    }

    pub fn list_alerts_paged(
        &self,
        item_name: &str,
        offset: usize,
        limit: usize,
    ) -> Option<(Vec<AlertRecord>, usize)> {
        let items = self.items.lock().expect("item store poisoned");
        let item = items.get(item_name)?;
        let total = item.alerts.len();
        let slice = item
            .alerts
            .iter()
            .rev()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect();
        Some((slice, total))
    }

    pub fn list_history_paged(&self, offset: usize, limit: usize) -> (Vec<AlertRecord>, usize) {
        let history = self.history.lock().expect("history store poisoned");
        let total = history.len();
        let slice = history
            .iter()
            .rev()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect();
        (slice, total)
    }

    pub fn set_gpio_pin_high(&self) {
        self.gpio_pin
            .lock()
            .expect("GPIO pin mutex poisoned")
            .set_high();
    }

    pub fn set_gpio_pin_low(&self) {
        self.gpio_pin
            .lock()
            .expect("GPIO pin mutex poisoned")
            .set_low();
    }

    pub fn is_items_all_resolved(&self) -> bool {
        let items = self.items.lock().expect("item store poisoned");
        for item in items.values() {
            if item.alerts.iter().any(|a| !a.resolved) {
                return false;
            }
        }
        true
    }
}