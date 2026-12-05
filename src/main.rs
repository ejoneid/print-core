use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde_json::json;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/printer/status", get(get_printer_status))
        .route("/files", get(get_files))
        .route("/files/cache", get(get_files_cache).post(post_files_cache))
        .route("/print", post(start_print));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:18000")
        .await
        .unwrap();

    axum::serve(listener, app).await;
}

async fn health_check() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::OK, Json(json!({ "status": "ok" })))
}

async fn get_printer_status() -> &'static str {
    todo!()
}

async fn get_files() -> &'static str {
    todo!()
}

async fn get_files_cache() -> &'static str {
    todo!()
}

async fn post_files_cache() -> &'static str {
    todo!()
}

async fn start_print() -> &'static str {
    todo!()
}
