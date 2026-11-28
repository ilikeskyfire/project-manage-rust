use axum::{extract::{Path, State}, Router};

use crate::auth::{check_permission, project_by_time_entry, CurrentUser};
use crate::error::AppResult;
use crate::perms::perm;
use crate::services::time;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/time-entries/{id}", axum::routing::delete(delete_entry))
}

async fn delete_entry(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_time_entry(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::TIME_MANAGE).await?;
    time::delete_time_entry(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
