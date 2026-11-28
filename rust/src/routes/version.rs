use axum::{extract::{Path, State}, Json, Router};

use crate::auth::{check_permission, project_by_version, CurrentUser};
use crate::error::AppResult;
use crate::models::Version;
use crate::perms::perm;
use crate::services::version;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/versions/{id}",
        axum::routing::patch(update_version).delete(delete_version),
    )
}

async fn update_version(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<version::UpdateVersionInput>,
) -> AppResult<Json<Version>> {
    let pid = project_by_version(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::VERSION_MANAGE).await?;
    Ok(Json(version::update_version(&state.pool, &id, &body).await?))
}

async fn delete_version(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_version(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::VERSION_MANAGE).await?;
    version::delete_version(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
