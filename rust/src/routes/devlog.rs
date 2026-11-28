use axum::{extract::{Path, State}, routing::get, Json, Router};

use crate::auth::{check_permission, project_by_devlog, CurrentUser};
use crate::error::AppResult;
use crate::models::DevLog;
use crate::perms::perm;
use crate::services::devlog;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/devlogs/{id}",
        get(get_devlog).patch(update_devlog).delete(delete_devlog),
    )
}

async fn get_devlog(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<DevLog>> {
    let pid = project_by_devlog(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PROJECT_VIEW).await?;
    Ok(Json(devlog::get_devlog(&state.pool, &id).await?))
}

async fn update_devlog(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<devlog::UpdateDevlogInput>,
) -> AppResult<Json<DevLog>> {
    let pid = project_by_devlog(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::DEVLOG_MANAGE).await?;
    Ok(Json(devlog::update_devlog(&state.pool, &id, &body).await?))
}

async fn delete_devlog(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_devlog(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::DEVLOG_MANAGE).await?;
    devlog::delete_devlog(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
