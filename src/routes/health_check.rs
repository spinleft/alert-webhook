use crate::app_state::AppState;
use actix_web::HttpResponse;
use std::sync::Arc;

#[tracing::instrument(name = "Health Check", level = "info", skip(app_state))]
pub async fn health_check(app_state: actix_web::web::Data<Arc<AppState>>) -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "running": true,
        "source_healthy": app_state.source_healthy(),
    }))
}
