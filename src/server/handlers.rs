use axum::{
    extract::{State, Path, Query},
    http::StatusCode,
    response::{Json, IntoResponse},
};
use serde::Deserialize;
use std::sync::Arc;
use crate::server::routes::AppState;

#[utoipa::path(
    get,
    path = "/api/ping",
    responses(
        (status = 200, description = "Server health check", body = String)
    )
)]
pub async fn ping() -> &'static str {
    "pong"
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct PaginationParams {
    /// Page number (default: 1)
    page: Option<i64>,
    /// Results per page (default: 20)
    per_page: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/api/results",
    params(PaginationParams),
    responses(
        (status = 200, description = "List of scan results", body = Vec<crate::models::ScanResult>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_results(
    State(state): State<Arc<AppState>>,
    Query(params): Query<PaginationParams>,
) -> impl IntoResponse {
    let per_page = params.per_page.unwrap_or(20);
    let page = params.page.unwrap_or(1);
    let offset = (page - 1) * per_page;
    match state.storage.list_results(per_page, offset).await {
        Ok(results) => Json(results).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/results/{id}",
    params(
        ("id" = i64, Path, description = "Scan result ID")
    ),
    responses(
        (status = 200, description = "Scan result details", body = crate::models::ScanResult),
        (status = 404, description = "Result not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_result(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.storage.get_result(id).await {
        Ok(Some(result)) => Json(result).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/results/{id}/screenshot",
    params(
        ("id" = i64, Path, description = "Scan result ID")
    ),
    responses(
        (status = 200, description = "Screenshot image or PDF", content_type = "application/octet-stream"),
        (status = 404, description = "Screenshot not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_screenshot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.storage.get_result(id).await {
        Ok(Some(result)) => {
            if let Some(path) = result.screenshot_path {
                let full_path = state.screenshot_dir.join(&path);
                match tokio::fs::read(&full_path).await {
                    Ok(bytes) => {
                        let content_type = if path.ends_with(".pdf") {
                            "application/pdf"
                        } else {
                            "image/png"
                        };
                        ([(axum::http::header::CONTENT_TYPE, content_type)], bytes)
                            .into_response()
                    }
                    Err(_) => StatusCode::NOT_FOUND.into_response(),
                }
            } else {
                StatusCode::NOT_FOUND.into_response()
            }
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/api/results/{id}",
    params(
        ("id" = i64, Path, description = "Scan result ID")
    ),
    responses(
        (status = 200, description = "Result deleted"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_result(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    // Also delete screenshot file if exists
    if let Ok(Some(result)) = state.storage.get_result(id).await {
        if let Some(path) = &result.screenshot_path {
            let full_path = state.screenshot_dir.join(path);
            tokio::fs::remove_file(&full_path).await.ok();
        }
    }
    match state.storage.delete_result(id).await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct SearchParams {
    /// Search query string
    q: String,
    /// Page number (default: 1)
    page: Option<i64>,
    /// Results per page (default: 20)
    per_page: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/api/search",
    params(SearchParams),
    responses(
        (status = 200, description = "Search results", body = Vec<crate::models::ScanResult>),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn search(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> impl IntoResponse {
    let per_page = params.per_page.unwrap_or(20);
    let page = params.page.unwrap_or(1);
    let offset = (page - 1) * per_page;
    match state.storage.search(&params.q, per_page, offset).await {
        Ok(results) => Json(results).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/stats",
    responses(
        (status = 200, description = "Storage statistics", body = crate::storage::StorageStats),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn stats(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    match state.storage.get_stats().await {
        Ok(stats) => Json(stats).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

/// Static file fallback — serves embedded UI files
pub async fn static_files(uri: axum::http::Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    match crate::server::assets::get_asset(path) {
        Some((content_type, bytes)) => {
            ([(axum::http::header::CONTENT_TYPE, content_type)], bytes).into_response()
        }
        None => {
            // Fallback to index.html for SPA routing
            match crate::server::assets::get_asset("index.html") {
                Some((ct, bytes)) => {
                    ([(axum::http::header::CONTENT_TYPE, ct)], bytes).into_response()
                }
                None => StatusCode::NOT_FOUND.into_response(),
            }
        }
    }
}
