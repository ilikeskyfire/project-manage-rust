use axum::{extract::{Path, State}, Json, Router};

use crate::auth::{check_permission, project_by_milestone, project_by_phase, CurrentUser};
use crate::error::AppResult;
use crate::models::{Milestone, Phase};
use crate::perms::perm;
use crate::services::roadmap;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/phases/{id}",
            axum::routing::patch(update_phase).delete(delete_phase),
        )
        .route(
            "/api/milestones/{id}",
            axum::routing::patch(update_milestone).delete(delete_milestone),
        )
}

async fn update_phase(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<roadmap::UpdatePhaseInput>,
) -> AppResult<Json<Phase>> {
    let pid = project_by_phase(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PHASE_MANAGE).await?;
    Ok(Json(roadmap::update_phase(&state.pool, &id, &body).await?))
}

async fn delete_phase(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_phase(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PHASE_MANAGE).await?;
    roadmap::delete_phase(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn update_milestone(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<roadmap::UpdateMilestoneInput>,
) -> AppResult<Json<Milestone>> {
    let pid = project_by_milestone(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::MILESTONE_MANAGE).await?;
    Ok(Json(roadmap::update_milestone(&state.pool, &id, &body).await?))
}

async fn delete_milestone(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_milestone(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::MILESTONE_MANAGE).await?;
    roadmap::delete_milestone(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
