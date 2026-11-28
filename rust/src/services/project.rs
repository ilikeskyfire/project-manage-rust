use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::json::{decode_array, encode_array};
use crate::models::{Project, ProjectListResponse, ProjectSummary};

const DEFAULT_STATUSES: [(&str, &str, bool); 4] = [
    ("待办", "#C9C2B8", false),
    ("进行中", "#5B8DEF", false),
    ("待测试", "#E8A33D", false),
    ("已完成", "#4FAE7C", true),
];

#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: String,
    name: String,
    tagline: String,
    description: String,
    logo: Option<String>,
    cover: String,
    types: String,
    stacks: String,
    platforms: String,
    created_at: String,
    updated_at: String,
}

fn to_dto(p: &ProjectRow) -> Project {
    Project {
        id: p.id.clone(),
        name: p.name.clone(),
        tagline: p.tagline.clone(),
        description: p.description.clone(),
        logo: p.logo.clone(),
        cover: p.cover.clone(),
        types: decode_array(&p.types),
        stacks: decode_array(&p.stacks),
        platforms: decode_array(&p.platforms),
        open_task_count: None,
        progress: None,
        created_at: p.created_at.clone(),
        updated_at: p.updated_at.clone(),
    }
}

pub async fn list_projects(pool: &SqlitePool, user_id: &str) -> AppResult<ProjectListResponse> {
    let org_id: Option<String> = sqlx::query_scalar(
        "SELECT organization_id FROM org_members WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let empty = ProjectListResponse {
        items: vec![],
        summary: ProjectSummary {
            project_count: 0,
            open_task_count: 0,
            doc_count: 0,
        },
    };
    let Some(org_id) = org_id else {
        return Ok(empty);
    };

    let rows: Vec<ProjectRow> = sqlx::query_as(
        "SELECT id, name, tagline, description, logo, cover, types, stacks, platforms, created_at, updated_at FROM projects WHERE organization_id = ? ORDER BY updated_at DESC",
    )
    .bind(&org_id)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for p in &rows {
        // 统计每个项目的完成/待办任务数
        let done: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tasks t JOIN task_statuses s ON t.status_id = s.id WHERE t.project_id = ? AND s.is_done = 1",
        )
        .bind(&p.id)
        .fetch_one(pool)
        .await?;
        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE project_id = ?")
                .bind(&p.id)
                .fetch_one(pool)
                .await?;
        let mut dto = to_dto(p);
        dto.open_task_count = Some(total - done);
        dto.progress = Some(if total == 0 {
            0
        } else {
            (done * 100 / total) as i64
        });
        items.push(dto);
    }

    let open_task_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tasks t JOIN task_statuses s ON t.status_id = s.id JOIN projects p ON p.id = t.project_id WHERE s.is_done = 0 AND p.organization_id = ?",
    )
    .bind(&org_id)
    .fetch_one(pool)
    .await?;
    let doc_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM docs d JOIN projects p ON p.id = d.project_id WHERE p.organization_id = ?",
    )
    .bind(&org_id)
    .fetch_one(pool)
    .await?;

    Ok(ProjectListResponse {
        summary: ProjectSummary {
            project_count: items.len() as i64,
            open_task_count,
            doc_count,
        },
        items,
    })
}

pub async fn get_project(pool: &SqlitePool, id: &str) -> AppResult<Project> {
    let row = fetch_row(pool, id).await?;
    Ok(to_dto(&row))
}

async fn fetch_row(pool: &SqlitePool, id: &str) -> AppResult<ProjectRow> {
    let row: Option<ProjectRow> = sqlx::query_as(
        "SELECT id, name, tagline, description, logo, cover, types, stacks, platforms, created_at, updated_at FROM projects WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.ok_or_else(|| AppError::not_found("项目不存在"))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub tagline: String,
    #[serde(default)]
    pub description: String,
    pub logo: Option<String>,
    pub cover: String,
    pub types: Vec<String>,
    pub stacks: Vec<String>,
    pub platforms: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub name: Option<String>,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub logo: Option<Option<String>>,
    pub cover: Option<String>,
    pub types: Option<Vec<String>>,
    pub stacks: Option<Vec<String>>,
    pub platforms: Option<Vec<String>>,
}

pub async fn create_project(
    pool: &SqlitePool,
    data: &CreateProjectInput,
    owner_id: &str,
) -> AppResult<Project> {
    let org_id: Option<String> = sqlx::query_scalar(
        "SELECT organization_id FROM org_members WHERE user_id = ?",
    )
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;
    let org_id = org_id.ok_or_else(|| AppError::bad_request("当前用户尚未加入组织"))?;

    let id = gen_id("prj");
    let now = crate::date::now_iso();

    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT INTO projects (id, name, tagline, description, logo, cover, types, stacks, platforms, owner_id, organization_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&data.name)
    .bind(&data.tagline)
    .bind(&data.description)
    .bind(&data.logo)
    .bind(&data.cover)
    .bind(encode_array(&data.types))
    .bind(encode_array(&data.stacks))
    .bind(encode_array(&data.platforms))
    .bind(owner_id)
    .bind(&org_id)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    for (i, s) in DEFAULT_STATUSES.iter().enumerate() {
        sqlx::query(
            "INSERT INTO task_statuses (id, project_id, name, color, \"order\", is_done) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(gen_id("sts"))
        .bind(&id)
        .bind(s.0)
        .bind(s.1)
        .bind(i as i64)
        .bind(s.2 as i64)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query(
        "INSERT INTO project_members (id, project_id, user_id, role) VALUES (?, ?, ?, 'admin')",
    )
    .bind(gen_id("pmb"))
    .bind(&id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    get_project(pool, &id).await
}

pub async fn update_project(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateProjectInput,
) -> AppResult<Project> {
    let existing = fetch_row(pool, id).await?;
    let now = crate::date::now_iso();

    sqlx::query(
        "UPDATE projects SET name = ?, tagline = ?, description = ?, logo = ?, cover = ?, types = ?, stacks = ?, platforms = ?, updated_at = ? WHERE id = ?",
    )
    .bind(data.name.as_deref().unwrap_or(&existing.name))
    .bind(data.tagline.as_deref().unwrap_or(&existing.tagline))
    .bind(data.description.as_deref().unwrap_or(&existing.description))
    .bind(match &data.logo {
        Some(v) => v.clone(),
        None => existing.logo.clone(),
    })
    .bind(data.cover.as_deref().unwrap_or(&existing.cover))
    .bind(data.types.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&decode_array(&existing.types))))
    .bind(data.stacks.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&decode_array(&existing.stacks))))
    .bind(data.platforms.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&decode_array(&existing.platforms))))
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    get_project(pool, id).await
}

pub async fn delete_project(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM projects WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("项目不存在"));
    }
    sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
