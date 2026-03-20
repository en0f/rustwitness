use crate::server::handlers;
use crate::storage::Storage;
use axum::{routing::get, Router};
use std::path::PathBuf;
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub struct AppState {
    pub storage: Arc<dyn Storage>,
    pub screenshot_dir: PathBuf,
    pub enable_submit: bool,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::ping,
        handlers::list_results,
        handlers::get_result,
        handlers::get_screenshot,
        handlers::delete_result,
        handlers::search,
        handlers::stats,
    ),
    components(schemas(
        crate::models::ScanResult,
        crate::models::Header,
        crate::models::TlsCertificate,
        crate::models::Technology,
        crate::storage::StorageStats,
    ))
)]
struct ApiDoc;

pub fn build_router(
    storage: Arc<dyn Storage>,
    screenshot_dir: PathBuf,
    enable_submit: bool,
    base_path: Option<String>,
) -> Router {
    let state = Arc::new(AppState {
        storage,
        screenshot_dir,
        enable_submit,
    });

    let api = Router::new()
        .route("/api/ping", get(handlers::ping))
        .route("/api/results", get(handlers::list_results))
        .route(
            "/api/results/{id}",
            get(handlers::get_result).delete(handlers::delete_result),
        )
        .route(
            "/api/results/{id}/screenshot",
            get(handlers::get_screenshot),
        )
        .route("/api/search", get(handlers::search))
        .route("/api/stats", get(handlers::stats))
        .merge(SwaggerUi::new("/swagger/{tail}").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .fallback(handlers::static_files)
        .with_state(state);

    match base_path {
        Some(path) => Router::new().nest(&path, api),
        None => api,
    }
}
