use axum::{
    extract::{Path, Query, State},
    http::header,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use std::collections::HashMap;

use crate::auth::{check_permission, CurrentUser};
use crate::error::AppResult;
use crate::models::{
    BugListResponse, DevLogListResponse, DocListResponse, MemberListResponse, MilestoneListResponse,
    Overview, PhaseListResponse, Project, ProjectListResponse, SearchResponse, StatusListResponse,
    TaskListResponse, TimeEntryListResponse, VersionListResponse,
};
use crate::perms::perm;
use crate::services::{
    backup, bug, devlog, doc, member, overview, project, roadmap, search, task, time, version,
};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(list_projects).post(create_project))
        .route("/api/projects/import", axum::routing::post(import_project))
        .route("/api/projects/{id}/overview", get(overview_route))
        .route("/api/projects/{id}/search", get(search_route))
        .route("/api/projects/{id}/tasks", get(list_tasks).post(create_task))
        .route(
            "/api/projects/{id}/task-statuses",
            get(list_statuses).post(create_status),
        )
        .route("/api/projects/{id}/members", get(list_members).post(add_member))
        .route("/api/projects/{id}/phases", get(list_phases).post(create_phase))
        .route(
            "/api/projects/{id}/milestones",
            get(list_milestones).post(create_milestone),
        )
        .route("/api/projects/{id}/docs", get(list_docs).post(create_doc))
        .route(
            "/api/projects/{id}/time-entries",
            get(list_time_entries).post(create_time_entry),
        )
        .route("/api/projects/{id}/bugs", get(list_bugs).post(create_bug))
        .route("/api/projects/{id}/bugs/export.csv", get(export_bugs_csv))
        .route("/api/projects/{id}/bugs/export.xlsx", get(export_bugs_xlsx))
        .route("/api/projects/{id}/devlogs", get(list_devlogs).post(create_devlog))
        .route(
            "/api/projects/{id}/versions",
            get(list_versions).post(create_version),
        )
        .route("/api/projects/{id}/export", get(export_project))
        .route(
            "/api/projects/{id}",
            get(get_project).patch(update_project).delete(delete_project),
        )
}

async fn list_projects(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> AppResult<Json<ProjectListResponse>> {
    Ok(Json(project::list_projects(&state.pool, &user_id).await?))
}

async fn create_project(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Json(body): Json<project::CreateProjectInput>,
) -> AppResult<Json<Project>> {
    Ok(Json(
        project::create_project(&state.pool, &body, &user_id).await?,
    ))
}

async fn import_project(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Json(body): Json<backup::ExportData>,
) -> AppResult<Json<Project>> {
    Ok(Json(backup::import_project(&state.pool, &body, &user_id).await?))
}

async fn overview_route(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Overview>> {
    Ok(Json(overview::get_overview(&state.pool, &id).await?))
}

async fn search_route(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> AppResult<Json<SearchResponse>> {
    check_permission(&state.pool, &user_id, &id, perm::PROJECT_VIEW).await?;
    let query = q.get("q").map(|s| s.as_str()).unwrap_or("").trim().to_string();
    Ok(Json(search::search_project(&state.pool, &id, &query).await?))
}

async fn list_tasks(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<TaskListResponse>> {
    Ok(Json(task::list_tasks(&state.pool, &id).await?))
}

async fn create_task(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<task::CreateTaskInput>,
) -> AppResult<Json<crate::models::Task>> {
    check_permission(&state.pool, &user_id, &id, perm::TASK_MANAGE).await?;
    Ok(Json(task::create_task(&state.pool, &id, &body).await?))
}

async fn list_statuses(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<StatusListResponse>> {
    Ok(Json(task::list_statuses(&state.pool, &id).await?))
}

async fn create_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<task::CreateStatusInput>,
) -> AppResult<Json<crate::models::TaskStatus>> {
    Ok(Json(task::create_status(&state.pool, &id, &body).await?))
}

async fn list_members(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<MemberListResponse>> {
    Ok(Json(member::list_members(&state.pool, &id).await?))
}

async fn add_member(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<member::CreateMemberInput>,
) -> AppResult<Json<crate::models::ProjectMember>> {
    check_permission(&state.pool, &user_id, &id, perm::MEMBER_MANAGE).await?;
    Ok(Json(member::add_member(&state.pool, &id, &body).await?))
}

async fn list_phases(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<PhaseListResponse>> {
    Ok(Json(roadmap::list_phases(&state.pool, &id).await?))
}

async fn create_phase(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<roadmap::CreatePhaseInput>,
) -> AppResult<Json<crate::models::Phase>> {
    check_permission(&state.pool, &user_id, &id, perm::PHASE_MANAGE).await?;
    Ok(Json(roadmap::create_phase(&state.pool, &id, &body).await?))
}

async fn list_milestones(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<MilestoneListResponse>> {
    Ok(Json(roadmap::list_milestones(&state.pool, &id).await?))
}

async fn create_milestone(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<roadmap::CreateMilestoneInput>,
) -> AppResult<Json<crate::models::Milestone>> {
    check_permission(&state.pool, &user_id, &id, perm::MILESTONE_MANAGE).await?;
    Ok(Json(roadmap::create_milestone(&state.pool, &id, &body).await?))
}

async fn list_docs(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> AppResult<Json<DocListResponse>> {
    let query = q.get("q").map(|s| s.as_str());
    Ok(Json(doc::list_docs(&state.pool, &id, query).await?))
}

async fn create_doc(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<doc::CreateDocInput>,
) -> AppResult<Json<crate::models::Doc>> {
    Ok(Json(doc::create_doc(&state.pool, &id, &body).await?))
}

async fn list_time_entries(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<TimeEntryListResponse>> {
    Ok(Json(time::list_time_entries(&state.pool, &id).await?))
}

async fn create_time_entry(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<time::CreateTimeEntryInput>,
) -> AppResult<Json<crate::models::TimeEntry>> {
    Ok(Json(time::create_time_entry(&state.pool, &id, &body).await?))
}

async fn list_bugs(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> AppResult<Json<BugListResponse>> {
    Ok(Json(
        bug::list_bugs(
            &state.pool,
            &id,
            q.get("severity").map(|s| s.as_str()),
            q.get("status").map(|s| s.as_str()),
            q.get("q").map(|s| s.as_str()),
        )
        .await?,
    ))
}

async fn create_bug(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<bug::CreateBugInput>,
) -> AppResult<Json<crate::models::Bug>> {
    check_permission(&state.pool, &user_id, &id, perm::BUG_CREATE).await?;
    Ok(Json(bug::create_bug(&state.pool, &id, &body, Some(&user_id)).await?))
}

async fn export_bugs_csv(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<axum::response::Response> {
    let csv = bug::export_bugs_csv(&state.pool, &id).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"bugs-{id}.csv\""),
            ),
        ],
        csv,
    )
        .into_response())
}

async fn export_bugs_xlsx(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<axum::response::Response> {
    let buf = bug::export_bugs_excel(&state.pool, &id).await?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string(),
            ),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"bugs-{id}.xlsx\""),
            ),
        ],
        buf,
    )
        .into_response())
}

async fn list_devlogs(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> AppResult<Json<DevLogListResponse>> {
    let query = q.get("q").map(|s| s.as_str());
    Ok(Json(devlog::list_devlogs(&state.pool, &id, query).await?))
}

async fn create_devlog(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<devlog::CreateDevlogInput>,
) -> AppResult<Json<crate::models::DevLog>> {
    Ok(Json(devlog::create_devlog(&state.pool, &id, &body).await?))
}

async fn list_versions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<VersionListResponse>> {
    Ok(Json(version::list_versions(&state.pool, &id).await?))
}

async fn create_version(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<version::CreateVersionInput>,
) -> AppResult<Json<crate::models::Version>> {
    Ok(Json(version::create_version(&state.pool, &id, &body).await?))
}

async fn export_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<backup::ExportData>> {
    Ok(Json(backup::export_project(&state.pool, &id).await?))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Project>> {
    Ok(Json(project::get_project(&state.pool, &id).await?))
}

async fn update_project(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
    Json(body): Json<project::UpdateProjectInput>,
) -> AppResult<Json<Project>> {
    check_permission(&state.pool, &user_id, &id, perm::PROJECT_MANAGE).await?;
    Ok(Json(project::update_project(&state.pool, &id, &body).await?))
}

async fn delete_project(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(id): Path<String>,
) -> AppResult<axum::http::StatusCode> {
    check_permission(&state.pool, &user_id, &id, perm::PROJECT_MANAGE).await?;
    project::delete_project(&state.pool, &id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
