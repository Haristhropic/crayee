use std::{
    net::SocketAddr,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tower_http::services::{ServeDir, ServeFile};

const CHART_PATH: &str = "charts/mariners-apartment-complex.json";

#[derive(Clone)]
struct AppState {
    chart: Arc<Value>,
    best_score: Arc<AtomicU32>,
}

#[derive(Serialize, Deserialize)]
struct BestPayload {
    best: u32,
}

#[tokio::main]
async fn main() {
    let chart_raw = std::fs::read_to_string(CHART_PATH)
        .expect("charts/mariners-apartment-complex.json harus ada");
    let chart: Value =
        serde_json::from_str(&chart_raw).expect("format chart JSON harus valid");

    let state = AppState {
        chart: Arc::new(chart),
        best_score: Arc::new(AtomicU32::new(0)),
    };

    let app = Router::new()
        .route("/api/health", get(|| async { StatusCode::OK }))
        .route("/api/chart", get(get_chart))
        .route("/api/best", get(get_best).post(post_best))
        .nest_service("/music", ServeDir::new("music"))
        .fallback_service(ServeDir::new("dist").fallback(ServeFile::new("dist/index.html")))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Ritma server berjalan di http://localhost:{port}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("gagal bind port server");
    axum::serve(listener, app)
        .await
        .expect("server error");
}

async fn get_chart(State(state): State<AppState>) -> impl IntoResponse {
    Json((*state.chart).clone())
}

async fn get_best(State(state): State<AppState>) -> Json<BestPayload> {
    Json(BestPayload {
        best: state.best_score.load(Ordering::Relaxed),
    })
}

async fn post_best(
    State(state): State<AppState>,
    Json(payload): Json<BestPayload>,
) -> Json<BestPayload> {
    let updated = state.best_score.fetch_max(payload.best, Ordering::Relaxed)
        .max(payload.best);
    Json(BestPayload { best: updated })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_file_is_valid_json() {
        let raw = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../charts/mariners-apartment-complex.json"
        ))
        .expect("chart file should exist");
        let parsed: Value = serde_json::from_str(&raw).expect("chart JSON should parse");
        assert!(parsed.get("notes").and_then(|n| n.as_array()).is_some());
    }
}
