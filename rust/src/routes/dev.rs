use axum::{extract::State, Router};

use crate::error::{AppError, AppResult};
use crate::seed;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/dev/reset", axum::routing::post(reset))
}

async fn reset(State(state): State<AppState>) -> AppResult<axum::http::StatusCode> {
    let node_env = std::env::var("NODE_ENV").unwrap_or_else(|_| "development".to_string());
    if node_env == "production" {
        return Err(AppError::not_found("接口不存在"));
    }
    seed::seed_database(&state.pool)
        .await
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
