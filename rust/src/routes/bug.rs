use axum::{extract::{Path, State}, routing::get, Json, Router};

use crate::auth::{check_permission, project_by_bug, CurrentUser};
use crate::error::AppResult;
use crate::models::Bug;
use crate::perms::perm;
use crate::services::bug;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/bugs/{id}",
        get(get_bug).patch(update_bug).delete(delete_bug),
    )
}

async fn get_bug(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Bug>> {
    let pid = project_by_bug(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PROJECT_VIEW).await?;
    Ok(Json(bug::get_bug(&state.pool, &id).await?))
}

async fn update_bug(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<bug::UpdateBugInput>,
) -> AppResult<Json<Bug>> {
    let pid = project_by_bug(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::BUG_CREATE).await?;
    Ok(Json(bug::update_bug(&state.pool, &id, &body, Some(&user_id)).await?))
}

async fn delete_bug(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_bug(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::BUG_CREATE).await?;
    bug::delete_bug(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
