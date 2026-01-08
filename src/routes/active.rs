use crate::app_state::AppState;
use crate::configuration::MonitorType;
use actix_web::{HttpResponse, web};
use std::sync::Arc;

fn parse_monitor_type(input: &str) -> Option<MonitorType> {
    match input.to_ascii_lowercase().as_str() {
        "vacuum" => Some(MonitorType::Vacuum),
        "temperature" => Some(MonitorType::Temperature),
        "flow" => Some(MonitorType::Flow),
        _ => None,
    }
}

pub async fn activate(
    path: web::Path<String>,
    app_state: actix_web::web::Data<Arc<AppState>>,
) -> HttpResponse {
    let name = path.into_inner();
    match app_state.set_enabled(&name, true) {
        Some(_) => {
            HttpResponse::Ok().json(serde_json::json!({"item": name, "alert_enabled": true}))
        }
        None => HttpResponse::NotFound().json(serde_json::json!({"error": "item not found"})),
    }
}

pub async fn inactivate(
    path: web::Path<String>,
    app_state: actix_web::web::Data<Arc<AppState>>,
) -> HttpResponse {
    let name = path.into_inner();
    match app_state.set_enabled(&name, false) {
        Some(_) => {
            HttpResponse::Ok().json(serde_json::json!({"item": name, "alert_enabled": false}))
        }
        None => HttpResponse::NotFound().json(serde_json::json!({"error": "item not found"})),
    }
}

pub async fn activate_type(
    path: web::Path<String>,
    app_state: actix_web::web::Data<Arc<AppState>>,
) -> HttpResponse {
    let monitor_type = match parse_monitor_type(&path.into_inner()) {
        Some(t) => t,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "unknown monitor type"}));
        }
    };
    let updated = app_state.set_enabled_type(&monitor_type, true);
    HttpResponse::Ok().json(serde_json::json!({
        "monitor_type": monitor_type,
        "items": updated,
        "alert_enabled": true,
    }))
}

pub async fn inactivate_type(
    path: web::Path<String>,
    app_state: actix_web::web::Data<Arc<AppState>>,
) -> HttpResponse {
    let monitor_type = match parse_monitor_type(&path.into_inner()) {
        Some(t) => t,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "unknown monitor type"}));
        }
    };
    let updated = app_state.set_enabled_type(&monitor_type, false);
    HttpResponse::Ok().json(serde_json::json!({
        "monitor_type": monitor_type,
        "items": updated,
        "alert_enabled": false,
    }))
}
