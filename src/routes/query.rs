use crate::app_state::AppState;
use actix_web::{HttpResponse, web};
use std::sync::Arc;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PageQuery {
    #[serde(default)]
    pub offset: Option<usize>,
    #[serde(default)]
    pub limit: Option<usize>,
}

impl PageQuery {
    pub fn normalized(&self) -> (usize, usize) {
        let offset = self.offset.unwrap_or(0);
        let limit = self.limit.unwrap_or(20).min(200);
        (offset, limit)
    }
}

pub async fn list_alerts(
    path: web::Path<String>,
    query: web::Query<PageQuery>,
    app_state: web::Data<Arc<AppState>>,
) -> HttpResponse {
    let name = path.into_inner();
    let (offset, limit) = query.normalized();
    match app_state.list_alerts_paged(&name, offset, limit) {
        Some((alerts, total)) => HttpResponse::Ok().json(serde_json::json!({
            "data": alerts,
            "total": total,
        })),
        None => HttpResponse::NotFound().json(serde_json::json!({"error": "item not found"})),
    }
}

pub async fn list_all_alerts(
    query: web::Query<PageQuery>,
    app_state: web::Data<Arc<AppState>>,
) -> HttpResponse {
    let (offset, limit) = query.normalized();
    let (alerts, total) = app_state.list_history_paged(offset, limit);
    HttpResponse::Ok().json(serde_json::json!({
        "data": alerts,
        "total": total,
    }))
}
