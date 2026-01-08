use crate::app_state::AppState;
use actix_web::{HttpResponse, Responder};
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub struct StatusResponse {
    pub source_healthy: bool,
    pub items: Vec<crate::app_state::ItemSummary>,
}

pub async fn state(app_state: actix_web::web::Data<Arc<AppState>>) -> impl Responder {
    let response = StatusResponse {
        source_healthy: app_state.source_healthy(),
        items: app_state.list_summaries(),
    };
    HttpResponse::Ok().json(response)
}
