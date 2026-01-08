use crate::app_state::AppState;
use actix_web::{HttpResponse, web};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct AlertPayload {
    #[serde(default)]
    pub message: Option<String>, // Accept object or stringified JSON
}

#[derive(Debug, Deserialize)]
pub struct Message {
    #[serde(default)]
    pub alerts: Option<Vec<Alert>>,
}

#[derive(Debug, Deserialize)]
pub struct Alert {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub item_name: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
}

pub async fn webhook(
    payload: web::Json<AlertPayload>,
    app_state: web::Data<Arc<AppState>>,
) -> HttpResponse {
    // Handle message a stringified JSON
    let message = match payload.message.as_ref() {
        Some(s) => match serde_json::from_str::<Message>(s) {
            Ok(m) => Some(m),
            Err(err) => {
                tracing::error!("Failed to parse string message field: {}", err);
                None
            }
        },
        None => None,
    };

    if let Some(alerts) = message
        .as_ref()
        .and_then(|m| m.alerts.as_ref())
        .filter(|a| !a.is_empty())
    {
        let mut errors = Vec::new();
        for alert in alerts {
            let item_name = alert.item_name.clone();
            let Some(item_name) = item_name else {
                errors.push("missing item_name label".to_string());
                continue;
            };

            let status = alert.status.clone().unwrap_or_else(|| "firing".to_string());
            let value = match alert.value {
                Some(v) => {
                    if v.abs() < 1e-2 && v != 0.0 {
                        format!(" Value: {:.2e}", v)
                    } else {
                        format!(" Value: {:.2}", v)
                    }
                }
                None => "".to_string(),
            };
            let message = format!("[Alert] {}", value);
            if status.eq_ignore_ascii_case("resolved") {
                app_state.resolve(&item_name);
            } else {
                app_state.add_alert(&item_name, message);
            }
        }
        if app_state.is_items_all_resolved() {
            app_state.set_gpio_pin_low();
        } else {
            app_state.set_gpio_pin_high();
        }

        return HttpResponse::Ok().json(serde_json::json!({
            "errors": errors,
        }));
    }
    HttpResponse::BadRequest().json(serde_json::json!({
        "error": "no alerts in payload",
    }))
}
