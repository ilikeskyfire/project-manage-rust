use axum::{extract::{Path, State}, routing::get, Json, Router};

use crate::auth::CurrentUser;
use crate::error::AppResult;
use crate::models::NotificationListResponse;
use crate::services::notification;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/notifications", get(list))
        .route(
            "/api/notifications/{id}/read",
            axum::routing::patch(mark_read),
        )
        .route("/api/notifications/read-all", axum::routing::post(mark_all_read))
}

async fn list(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> AppResult<Json<NotificationListResponse>> {
    Ok(Json(notification::list_notifications(&state.pool, &user_id).await?))
}

async fn mark_read(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    notification::mark_read(&state.pool, &id, &user_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn mark_all_read(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> AppResult<axum::http::StatusCode> {
    notification::mark_all_read(&state.pool, &user_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
