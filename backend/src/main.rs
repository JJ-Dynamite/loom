use axum::{
    routing::{get, post},
    Router, Json, response::IntoResponse,
};
use tower_http::cors::{CorsLayer, Any};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize)]
struct HealthResponse { status: String, service: String, version: String }
#[derive(Serialize)]
struct RootResponse { service: String, version: String, description: String, endpoints: Vec<String> }
#[derive(Serialize)]
struct RecordResponse { id: String, status: String, message: String }
#[derive(Serialize)]
struct Video { id: String, title: String, duration: String, url: String, created_at: String }
#[derive(Serialize)]
struct VideoListResponse { videos: Vec<Video>, total: usize }

async fn health() -> impl IntoResponse {
    Json(HealthResponse { status: "healthy".into(), service: "loom".into(), version: "0.1.0".into() })
}

async fn root() -> impl IntoResponse {
    Json(RootResponse {
        service: "loom".into(), version: "0.1.0".into(),
        description: "Record quick screen videos".into(),
        endpoints: vec!["GET /health".into(), "POST /record".into(), "GET /videos".into()],
    })
}

async fn start_record() -> impl IntoResponse {
    let id = Uuid::new_v4().to_string();
    Json(RecordResponse { id, status: "recording".into(), message: "Screen recording started".into() })
}

async fn list_videos() -> impl IntoResponse {
    let videos = vec![
        Video { id: Uuid::new_v4().to_string(), title: "Demo Recording".into(), duration: "2:34".into(), url: "/videos/demo.mp4".into(), created_at: "2024-01-15".into() },
        Video { id: Uuid::new_v4().to_string(), title: "Product Walkthrough".into(), duration: "5:12".into(), url: "/videos/walkthrough.mp4".into(), created_at: "2024-01-14".into() },
    ];
    Json(VideoListResponse { videos, total: 2 })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);
    let app = Router::new()
        .route("/", get(root)).route("/health", get(health))
        .route("/record", post(start_record)).route("/videos", get(list_videos))
        .layer(cors);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    tracing::info!("loom backend running on port 3001");
    axum::serve(listener, app).await.unwrap();
}
