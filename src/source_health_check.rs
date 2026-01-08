use crate::app_state::AppState;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

pub struct SourceHealthCheckThread {
    source_url: String,
    running: Arc<AtomicBool>,
    app_state: Arc<AppState>,
    check_interval: std::time::Duration,
}

impl SourceHealthCheckThread {
    pub fn new(
        source_url: String,
        running: Arc<AtomicBool>,
        app_state: Arc<AppState>,
        check_interval: std::time::Duration,
    ) -> Self {
        SourceHealthCheckThread {
            source_url,
            running,
            app_state,
            check_interval,
        }
    }

    pub fn run(self) -> thread::JoinHandle<()> {
        let rt_handle = tokio::runtime::Handle::current();

        thread::spawn(move || {
            while self.running.load(Ordering::SeqCst) {
                let was_healthy = self.app_state.source_healthy();
                match rt_handle.block_on(reqwest::get(&self.source_url)) {
                    Ok(response) if response.status().is_success() => {
                        if !was_healthy {
                            tracing::warn!("Source {} recovered", self.source_url);
                        }
                        self.app_state.set_source_health(true);
                    }
                    Ok(_) | Err(_) => {
                        tracing::error!("Cannot reach source URL: {}", self.source_url);
                        self.app_state.set_source_health(false);
                    }
                }
                std::thread::sleep(self.check_interval);
            }
        })
    }
}
