use alert_webhook::app_state::AppState;
use alert_webhook::configuration::get_configuration;
use alert_webhook::source_health_check::SourceHealthCheckThread;
use alert_webhook::startup_server::BackendServer;
use alert_webhook::telemetry::{get_subscriber, init_subscriber};
use rppal::gpio::Gpio;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    Mutex
};

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    // Initialize logging
    let subscriber = get_subscriber("alert_webhook".into(), "warn".into(), std::io::stdout);
    init_subscriber(subscriber);

    // Load the configuration
    let configuration = get_configuration().expect("Failed to read configuration");

    // Create a thread to listen for shutdown signals and stop the server
    let running = start_shutdown_listener();

    let gpio = Gpio::new().map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let relay_gpio_pin = Mutex::new(
        gpio.get(26)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
            .into_output(),
    );
    relay_gpio_pin.lock().unwrap().set_low();
    let app_state = Arc::new(AppState::new(configuration.monitoring_items.clone(), relay_gpio_pin));

    let source_health_check_thread = SourceHealthCheckThread::new(
        configuration.source_url.clone(),
        running.clone(),
        app_state.clone(),
        std::time::Duration::from_secs(configuration.check_interval_secs),
    );
    let source_health_check_handle = source_health_check_thread.run();

    // Webhook server
    let server = BackendServer::build(&configuration, app_state.clone()).await?;
    server.run_until_stopped(running.clone()).await?;

    source_health_check_handle.join().unwrap();
    Ok(())
}

fn start_shutdown_listener() -> Arc<AtomicBool> {
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            tracing::info!("Ctrl+C received, shutting down...");
            running_clone.store(false, Ordering::SeqCst);
        }
    });
    running
}
