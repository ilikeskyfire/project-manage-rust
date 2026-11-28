use axum::{extract::{Path, State}, routing::get, Json, Router};

use crate::auth::{check_permission, project_by_doc, CurrentUser};
use crate::error::AppResult;
use crate::models::Doc;
use crate::perms::perm;
use crate::services::doc;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/docs/{id}",
        get(get_doc).patch(update_doc).delete(delete_doc),
    )
}

async fn get_doc(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Doc>> {
    let pid = project_by_doc(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::PROJECT_VIEW).await?;
    Ok(Json(doc::get_doc(&state.pool, &id).await?))
}

async fn update_doc(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<doc::UpdateDocInput>,
) -> AppResult<Json<Doc>> {
    let pid = project_by_doc(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::DOC_MANAGE).await?;
    Ok(Json(doc::update_doc(&state.pool, &id, &body).await?))
}

async fn delete_doc(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    let pid = project_by_doc(&state.pool, &id).await?;
    check_permission(&state.pool, &user_id, &pid, perm::DOC_MANAGE).await?;
    doc::delete_doc(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
