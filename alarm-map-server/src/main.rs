mod data;
use axum::{Json, Router, extract::State, routing::get};
use clap::Parser;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing::Level;
use tracing_subscriber::EnvFilter;

use crate::data::{Alarm, read_excel};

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
        .with_max_level(Level::INFO)
        .init();

    let cli = Cli::parse();
    let alarms = read_excel(&cli.data);

    // Create shared state
    let state = Arc::new(RwLock::new(AppState { alarms }));

    // Build our application with a route
    let app = Router::new()
        .route("/alarms", get(get_alarms))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

// Handler for GET /alarms
async fn get_alarms(State(state): State<Arc<RwLock<AppState>>>) -> Json<Vec<Alarm>> {
    let state = state.read().await;
    Json(state.alarms.clone())
}
