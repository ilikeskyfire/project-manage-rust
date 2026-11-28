use axum::{extract::{Path, State}, Json, Router};
use sqlx::SqlitePool;

use crate::auth::{check_permission, CurrentUser};
use crate::error::AppResult;
use crate::models::ProjectMember;
use crate::perms::perm;
use crate::services::member;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/members/{id}",
        axum::routing::patch(update_member).delete(remove_member),
    )
}

async fn member_project_id(pool: &SqlitePool, id: &str) -> AppResult<String> {
    let pid: Option<String> = sqlx::query_scalar("SELECT project_id FROM project_members WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(pid.unwrap_or_default())
}

async fn update_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<member::UpdateMemberInput>,
) -> AppResult<Json<ProjectMember>> {
    let pid = member_project_id(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::MEMBER_MANAGE).await?;
    Ok(Json(member::update_member(&state.pool, &id, &body).await?))
}

async fn remove_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = member_project_id(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::MEMBER_MANAGE).await?;
    member::remove_member(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
