use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::json::{decode_array, encode_array};
use crate::models::{DevLog, DevLogListResponse};

#[derive(sqlx::FromRow)]
struct DevlogRow {
    id: String,
    project_id: String,
    title: String,
    date: String,
    link: String,
    cover: Option<String>,
    content: String,
    related_ids: String,
    created_at: String,
    updated_at: String,
}

fn to_dto(d: &DevlogRow) -> DevLog {
    DevLog {
        id: d.id.clone(),
        project_id: d.project_id.clone(),
        title: d.title.clone(),
        date: d.date.clone(),
        link: d.link.clone(),
        cover: d.cover.clone(),
        content: d.content.clone(),
        related_ids: decode_array(&d.related_ids),
        created_at: d.created_at.clone(),
        updated_at: d.updated_at.clone(),
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDevlogInput {
    pub title: String,
    pub date: String,
    #[serde(default)]
    pub link: String,
    pub cover: Option<String>,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub related_ids: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDevlogInput {
    pub title: Option<String>,
    pub date: Option<String>,
    pub link: Option<String>,
    pub cover: Option<Option<String>>,
    pub content: Option<String>,
    pub related_ids: Option<Vec<String>>,
}

pub async fn list_devlogs(
    pool: &SqlitePool,
    project_id: &str,
    q: Option<&str>,
) -> AppResult<DevLogListResponse> {
    let rows: Vec<DevlogRow> = if let Some(q) = q {
        let like = format!("%{q}%");
        sqlx::query_as(
            "SELECT id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at FROM devlogs WHERE project_id = ? AND title LIKE ? ORDER BY date DESC",
        )
        .bind(project_id)
        .bind(&like)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at FROM devlogs WHERE project_id = ? ORDER BY date DESC",
        )
        .bind(project_id)
        .fetch_all(pool)
        .await?
    };
    Ok(DevLogListResponse {
        items: rows.iter().map(to_dto).collect(),
    })
}

async fn fetch_devlog(pool: &SqlitePool, id: &str) -> AppResult<DevLog> {
    let row: Option<DevlogRow> = sqlx::query_as(
        "SELECT id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at FROM devlogs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| to_dto(&r))
        .ok_or_else(|| AppError::not_found("日志不存在"))
}

pub async fn get_devlog(pool: &SqlitePool, id: &str) -> AppResult<DevLog> {
    fetch_devlog(pool, id).await
}

pub async fn create_devlog(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateDevlogInput,
) -> AppResult<DevLog> {
    let id = gen_id("log");
    let now = now_iso();
    sqlx::query(
        "INSERT INTO devlogs (id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.title)
    .bind(&data.date)
    .bind(&data.link)
    .bind(&data.cover)
    .bind(&data.content)
    .bind(encode_array(&data.related_ids))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;
    fetch_devlog(pool, &id).await
}

pub async fn update_devlog(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateDevlogInput,
) -> AppResult<DevLog> {
    let existing = fetch_devlog(pool, id).await?;
    sqlx::query(
        "UPDATE devlogs SET title = ?, date = ?, link = ?, cover = ?, content = ?, related_ids = ?, updated_at = ? WHERE id = ?",
    )
    .bind(data.title.as_deref().unwrap_or(&existing.title))
    .bind(data.date.as_deref().unwrap_or(&existing.date))
    .bind(data.link.as_deref().unwrap_or(&existing.link))
    .bind(match &data.cover {
        Some(v) => v.clone(),
        None => existing.cover.clone(),
    })
    .bind(data.content.as_deref().unwrap_or(&existing.content))
    .bind(data.related_ids.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&existing.related_ids)))
    .bind(&now_iso())
    .bind(id)
    .execute(pool)
    .await?;
    fetch_devlog(pool, id).await
}

pub async fn delete_devlog(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM devlogs WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("日志不存在"));
    }
    sqlx::query("DELETE FROM devlogs WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
