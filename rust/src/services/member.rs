use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{MemberListResponse, ProjectMember};
use crate::perms::job_default_role;

#[derive(sqlx::FromRow)]
struct MemberRow {
    id: String,
    project_id: String,
    user_id: String,
    role: String,
    name: String,
    job_title: String,
    avatar_color: String,
}

fn to_dto(m: &MemberRow) -> ProjectMember {
    ProjectMember {
        id: m.id.clone(),
        project_id: m.project_id.clone(),
        user_id: m.user_id.clone(),
        role: m.role.clone(),
        name: m.name.clone(),
        job_title: m.job_title.clone(),
        avatar_color: m.avatar_color.clone(),
    }
}

pub async fn list_members(pool: &SqlitePool, project_id: &str) -> AppResult<MemberListResponse> {
    let rows: Vec<MemberRow> = sqlx::query_as(
        "SELECT m.id, m.project_id, m.user_id, m.role, u.name, u.job_title, u.avatar_color FROM project_members m JOIN users u ON u.id = m.user_id WHERE m.project_id = ? ORDER BY m.role ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(MemberListResponse {
        items: rows.iter().map(to_dto).collect(),
    })
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberInput {
    pub user_id: String,
    pub role: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberInput {
    pub role: String,
}

pub async fn add_member(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateMemberInput,
) -> AppResult<ProjectMember> {
    let job: Option<String> = sqlx::query_scalar("SELECT job_title FROM users WHERE id = ?")
        .bind(&data.user_id)
        .fetch_optional(pool)
        .await?;
    let job = job.ok_or_else(|| AppError::not_found("用户不存在"))?;

    // 仅允许添加同组织成员
    let project_org: Option<String> =
        sqlx::query_scalar("SELECT organization_id FROM projects WHERE id = ?")
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
    let project_org = project_org.ok_or_else(|| AppError::not_found("项目不存在"))?;
    let in_org: Option<String> = sqlx::query_scalar(
        "SELECT id FROM org_members WHERE organization_id = ? AND user_id = ?",
    )
    .bind(&project_org)
    .bind(&data.user_id)
    .fetch_optional(pool)
    .await?;
    if in_org.is_none() {
        return Err(AppError::bad_request("只能添加本组织成员"));
    }

    let exists: Option<String> = sqlx::query_scalar(
        "SELECT id FROM project_members WHERE project_id = ? AND user_id = ?",
    )
    .bind(project_id)
    .bind(&data.user_id)
    .fetch_optional(pool)
    .await?;
    if exists.is_some() {
        return Err(AppError::conflict("该用户已是项目成员"));
    }

    let role = data
        .role
        .clone()
        .unwrap_or_else(|| job_default_role(&job).to_string());

    let id = gen_id("pmb");
    sqlx::query(
        "INSERT INTO project_members (id, project_id, user_id, role) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.user_id)
    .bind(&role)
    .execute(pool)
    .await?;

    fetch_member(pool, &id).await
}

async fn fetch_member(pool: &SqlitePool, id: &str) -> AppResult<ProjectMember> {
    let row: Option<MemberRow> = sqlx::query_as(
        "SELECT m.id, m.project_id, m.user_id, m.role, u.name, u.job_title, u.avatar_color FROM project_members m JOIN users u ON u.id = m.user_id WHERE m.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| to_dto(&r))
        .ok_or_else(|| AppError::not_found("成员不存在"))
}

pub async fn update_member(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateMemberInput,
) -> AppResult<ProjectMember> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM project_members WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("成员不存在"));
    }
    sqlx::query("UPDATE project_members SET role = ? WHERE id = ?")
        .bind(&data.role)
        .bind(id)
        .execute(pool)
        .await?;
    fetch_member(pool, id).await
}

pub async fn remove_member(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let existing: Option<(String, String)> =
        sqlx::query_as("SELECT project_id, user_id FROM project_members WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let existing = existing.ok_or_else(|| AppError::not_found("成员不存在"))?;

    let owner: Option<String> = sqlx::query_scalar("SELECT owner_id FROM projects WHERE id = ?")
        .bind(&existing.0)
        .fetch_optional(pool)
        .await?;
    if owner.as_deref() == Some(existing.1.as_str()) {
        return Err(AppError::bad_request("不能移除项目创建者"));
    }

    sqlx::query("DELETE FROM project_members WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
