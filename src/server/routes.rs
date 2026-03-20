use axum::{Router, routing::get};
use std::sync::Arc;
use std::path::PathBuf;
use crate::storage::Storage;
use crate::server::handlers;

pub struct AppState {
    pub storage: Arc<dyn Storage>,
    pub screenshot_dir: PathBuf,
    pub enable_submit: bool,
}

pub fn build_router(
    storage: Arc<dyn Storage>,
    screenshot_dir: PathBuf,
    enable_submit: bool,
    base_path: Option<String>,
) -> Router {
    let state = Arc::new(AppState { storage, screenshot_dir, enable_submit });

    let api = Router::new()
        .route("/api/ping", get(handlers::ping))
        .route("/api/results", get(handlers::list_results))
        .route("/api/results/{id}", get(handlers::get_result).delete(handlers::delete_result))
        .route("/api/results/{id}/screenshot", get(handlers::get_screenshot))
        .route("/api/search", get(handlers::search))
        .route("/api/stats", get(handlers::stats))
        .fallback(handlers::static_files)
        .with_state(state);

    match base_path {
        Some(path) => Router::new().nest(&path, api),
        None => api,
    }
}
