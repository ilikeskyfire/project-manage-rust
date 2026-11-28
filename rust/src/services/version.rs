use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{Version, VersionListResponse};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVersionInput {
    pub name: String,
    pub release_date: Option<String>,
    #[serde(default = "default_status")]
    pub status: String,
}

fn default_status() -> String {
    "active".to_string()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateVersionInput {
    pub name: Option<String>,
    pub release_date: Option<Option<String>>,
    pub status: Option<String>,
}

pub async fn list_versions(pool: &SqlitePool, project_id: &str) -> AppResult<VersionListResponse> {
    let items: Vec<Version> = sqlx::query_as(
        "SELECT id, project_id, name, release_date, status, created_at FROM versions WHERE project_id = ? ORDER BY created_at ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(VersionListResponse { items })
}

async fn fetch_version(pool: &SqlitePool, id: &str) -> AppResult<Version> {
    let row: Option<Version> = sqlx::query_as(
        "SELECT id, project_id, name, release_date, status, created_at FROM versions WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.ok_or_else(|| AppError::not_found("版本不存在"))
}

pub async fn create_version(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateVersionInput,
) -> AppResult<Version> {
    let exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM versions WHERE project_id = ? AND name = ?")
            .bind(project_id)
            .bind(&data.name)
            .fetch_optional(pool)
            .await?;
    if exists.is_some() {
        return Err(AppError::conflict("版本名已存在"));
    }

    let id = gen_id("ver");
    sqlx::query(
        "INSERT INTO versions (id, project_id, name, release_date, status, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.name)
    .bind(&data.release_date)
    .bind(&data.status)
    .bind(&now_iso())
    .execute(pool)
    .await?;
    fetch_version(pool, &id).await
}

pub async fn update_version(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateVersionInput,
) -> AppResult<Version> {
    let existing = fetch_version(pool, id).await?;

    if let Some(name) = &data.name {
        if name != &existing.name {
            let dup: Option<String> =
                sqlx::query_scalar("SELECT id FROM versions WHERE project_id = ? AND name = ?")
                    .bind(&existing.project_id)
                    .bind(name)
                    .fetch_optional(pool)
                    .await?;
            if dup.is_some() {
                return Err(AppError::conflict("版本名已存在"));
            }
        }
    }

    sqlx::query("UPDATE versions SET name = ?, release_date = ?, status = ? WHERE id = ?")
        .bind(data.name.as_deref().unwrap_or(&existing.name))
        .bind(match &data.release_date {
            Some(v) => v.clone(),
            None => existing.release_date.clone(),
        })
        .bind(data.status.as_deref().unwrap_or(&existing.status))
        .bind(id)
        .execute(pool)
        .await?;
    fetch_version(pool, id).await
}

pub async fn delete_version(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM versions WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("版本不存在"));
    }
    sqlx::query("DELETE FROM versions WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
