use crate::app_state::AppState;
use crate::configuration::Settings;
use crate::routes::{
    activate, activate_type, health_check, inactivate, inactivate_type, list_alerts,
    list_all_alerts, resolve, resolve_all, state, webhook,
};
use actix_cors::Cors;
use actix_web::dev::Server;
use actix_web::web::Data;
use actix_web::{App, HttpServer};
use std::net::TcpListener;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::sleep;
use std::time::Duration;
use tracing_actix_web::TracingLogger;

pub struct BackendServer(Server);

impl BackendServer {
    pub async fn build(
        configuration: &Settings,
        app_state: Arc<AppState>,
    ) -> Result<Self, std::io::Error> {
        let address = format!("0.0.0.0:{}", configuration.webhook_port);
        let listener = TcpListener::bind(address)?;
        let server = run(listener, app_state)?;
        Ok(BackendServer(server))
    }

    pub async fn run_until_stopped(self, running: Arc<AtomicBool>) -> Result<(), std::io::Error> {
        let server_handle = self.0.handle();
        tokio::spawn({
            let running = running.clone();
            async move {
                while running.load(Ordering::SeqCst) {
                    sleep(Duration::from_millis(100));
                }
                server_handle.stop(true).await;
            }
        });

        // Wait for HttpServer to stop
        self.0.await?;
        Ok(())
    }
}

pub fn run(listener: TcpListener, app_state: Arc<AppState>) -> Result<Server, std::io::Error> {
    let server = HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_header()
            .allow_any_method();
        App::new()
            .wrap(cors)
            .wrap(TracingLogger::default())
            .app_data(Data::new(app_state.clone()))
            .route("/healthz", actix_web::web::get().to(health_check))
            .route("/api/status", actix_web::web::get().to(state))
            .route(
                "/api/items/{name}/alerts",
                actix_web::web::get().to(list_alerts),
            )
            .route(
                "/api/items/{name}/alerts/resolve",
                actix_web::web::post().to(resolve),
            )
            .route(
                "/api/alerts/resolve",
                actix_web::web::post().to(resolve_all),
            )
            .route(
                "/api/items/{name}/activate",
                actix_web::web::post().to(activate),
            )
            .route(
                "/api/items/{name}/inactivate",
                actix_web::web::post().to(inactivate),
            )
            .route(
                "/api/types/{monitor_type}/activate",
                actix_web::web::post().to(activate_type),
            )
            .route(
                "/api/types/{monitor_type}/inactivate",
                actix_web::web::post().to(inactivate_type),
            )
            .route(
                "/api/alerts/history",
                actix_web::web::get().to(list_all_alerts),
            )
            .route("/api/webhook", actix_web::web::post().to(webhook))
    })
    .listen(listener)?
    .run();
    Ok(server)
}
