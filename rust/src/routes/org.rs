use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};

use crate::auth::CurrentUser;
use crate::error::AppResult;
use crate::models::{
    MyOrganization, OrgMember, OrgMemberListResponse, OrgPosition, OrgPositionListResponse,
};
use crate::services::org;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/me/organization", get(my_organization))
        .route(
            "/api/organizations/{id}/positions",
            get(list_positions).post(create_position),
        )
        .route(
            "/api/organizations/{id}/positions/{position_id}",
            axum::routing::delete(delete_position),
        )
        .route(
            "/api/organizations/{id}/members",
            get(list_members).post(add_member),
        )
        .route(
            "/api/organizations/{id}/members/{member_id}",
            axum::routing::patch(update_member).delete(remove_member),
        )
}

async fn my_organization(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> AppResult<Json<MyOrganization>> {
    Ok(Json(org::get_my_organization(&state.pool, &user_id).await?))
}

async fn list_positions(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<OrgPositionListResponse>> {
    org::ensure_org_member(&state.pool, &id, &user_id).await?;
    Ok(Json(org::list_positions(&state.pool, &id).await?))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreatePositionInput {
    name: String,
}

async fn create_position(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<CreatePositionInput>,
) -> AppResult<Json<OrgPosition>> {
    org::ensure_org_admin(&state.pool, &id, &user_id).await?;
    Ok(Json(org::create_position(&state.pool, &id, &body.name).await?))
}

async fn delete_position(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path((id, position_id)): Path<(String, String)>,
) -> AppResult<axum::http::StatusCode> {
    org::ensure_org_admin(&state.pool, &id, &user_id).await?;
    org::delete_position(&state.pool, &id, &position_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn list_members(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<OrgMemberListResponse>> {
    org::ensure_org_member(&state.pool, &id, &user_id).await?;
    Ok(Json(org::list_members(&state.pool, &id).await?))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddMemberInput {
    user_id: String,
    position_id: String,
}

async fn add_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<AddMemberInput>,
) -> AppResult<Json<OrgMember>> {
    org::ensure_org_admin(&state.pool, &id, &user_id).await?;
    Ok(Json(
        org::add_member(&state.pool, &id, &body.user_id, &body.position_id).await?,
    ))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateMemberInput {
    position_id: String,
}

async fn update_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path((id, member_id)): Path<(String, String)>,
    Json(body): Json<UpdateMemberInput>,
) -> AppResult<Json<OrgMember>> {
    org::ensure_org_admin(&state.pool, &id, &user_id).await?;
    Ok(Json(
        org::update_member_position(&state.pool, &id, &member_id, &body.position_id).await?,
    ))
}

async fn remove_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path((id, member_id)): Path<(String, String)>,
) -> AppResult<axum::http::StatusCode> {
    org::ensure_org_admin(&state.pool, &id, &user_id).await?;
    org::remove_member(&state.pool, &id, &member_id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
