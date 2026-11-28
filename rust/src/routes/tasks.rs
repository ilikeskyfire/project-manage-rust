use axum::{extract::{Path, State}, routing::get, Json, Router};

use crate::auth::{check_permission, project_by_status, project_by_task, CurrentUser};
use crate::error::AppResult;
use crate::models::{Task, TaskStatus};
use crate::perms::perm;
use crate::services::task;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/tasks/{id}", get(get_task).patch(update_task).delete(delete_task))
        .route(
            "/api/task-statuses/{id}",
            axum::routing::patch(update_status).delete(delete_status),
        )
}

async fn get_task(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Task>> {
    let pid = project_by_task(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PROJECT_VIEW).await?;
    Ok(Json(task::get_task(&state.pool, &id).await?))
}

async fn update_task(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<task::UpdateTaskInput>,
) -> AppResult<Json<Task>> {
    let pid = project_by_task(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::TASK_MANAGE).await?;
    Ok(Json(task::update_task(&state.pool, &id, &body).await?))
}

async fn delete_task(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_task(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::TASK_MANAGE).await?;
    task::delete_task(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn update_status(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<task::UpdateStatusInput>,
) -> AppResult<Json<TaskStatus>> {
    let pid = project_by_status(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::TASK_MANAGE).await?;
    Ok(Json(task::update_status(&state.pool, &id, &body).await?))
}

async fn delete_status(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_status(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::TASK_MANAGE).await?;
    task::delete_status(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
