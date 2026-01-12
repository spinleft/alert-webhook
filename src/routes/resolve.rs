use crate::app_state::AppState;
use actix_web::{HttpResponse, web};
use std::sync::Arc;

pub async fn resolve(
    path: web::Path<String>,
    app_state: actix_web::web::Data<Arc<AppState>>,
) -> HttpResponse {
    let name = path.into_inner();
    let response = match app_state.resolve(&name) {
        Some(record) => HttpResponse::Ok().json(serde_json::json!({"resolved": record})),
        None => HttpResponse::NotFound()
            .json(serde_json::json!({"error": "item not found or no unresolved alerts"})),
    };
    if app_state.is_items_all_resolved() {
        app_state.set_gpio_pin_low();
    }
    response
}

pub async fn resolve_all(app_state: actix_web::web::Data<Arc<AppState>>) -> HttpResponse {
    app_state.set_gpio_pin_low();
    HttpResponse::Ok().json(serde_json::json!({"gpio": "set_low"}))
}
