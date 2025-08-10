mod data;
use crate::data::read_excel;
use alarm_map_types::Alarm;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use clap::Parser;
use include_dir::{Dir, include_dir};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing::Level;
use tracing_subscriber::EnvFilter;

static WASM_PKG: Dir<'_> = include_dir!("$OUT_DIR/wasm_pkg");

#[derive(Parser)]
#[command(name = "alarm-map-server")]
#[command(version = "0.1.0")]
#[command(about = "Serves alarm markers to show on a leaflet map")]
struct Cli {
    /// Path to the data file
    #[arg(long)]
    data: PathBuf,

    /// Port to listen on
    #[arg(long, default_value = "3000")]
    port: u16,
}

// Shared application state
struct AppState {
    alarms: Vec<Alarm>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing for better logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_max_level(Level::DEBUG)
        .init();

    let cli = Cli::parse();
    let alarms = read_excel(&cli.data);

    // Create shared state
    let state = Arc::new(RwLock::new(AppState { alarms }));

    // Build our application with a route
    let app = Router::new()
        .route("/", get(serve_index))
        .route("/{*file}", get(serve_files))
        .route("/alarms", get(get_alarms))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn serve_index() -> Response {
    get_files_from_wasm_pkg("index.html").await
}

async fn serve_files(Path(file_path): Path<String>) -> Response {
    get_files_from_wasm_pkg(&file_path).await
}

async fn get_files_from_wasm_pkg(file_name: &str) -> Response {
    let file = WASM_PKG.get_file(&file_name);

    if file.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }

    let content_type = match file_name.split('.').last() {
        Some("html") => "text/html",
        Some("js") => "application/javascript",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .body(file.unwrap().contents().into())
        .unwrap()
}

async fn get_alarms(State(state): State<Arc<RwLock<AppState>>>) -> Json<Vec<Alarm>> {
    let state = state.read().await;
    Json(state.alarms.clone())
}
