use axum::{extract::State, routing::get, Json, Router};

use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::models::{User, UserListResponse, UserSummary};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/me", get(me))
        .route("/api/me/users", get(users))
}

async fn me(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> AppResult<Json<User>> {
    let user: Option<User> = sqlx::query_as(
        "SELECT id, name, job_title, email, avatar_color FROM users WHERE id = ?",
    )
    .bind(&user_id)
    .fetch_optional(&state.pool)
    .await?;
    user.map(Json).ok_or_else(|| AppError::not_found("未找到用户"))
}

async fn users(State(state): State<AppState>) -> AppResult<Json<UserListResponse>> {
    let items: Vec<UserSummary> = sqlx::query_as(
        "SELECT id, name, job_title, avatar_color FROM users ORDER BY created_at ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(UserListResponse { items }))
}
