use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{Doc, DocListResponse};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocInput {
    pub title: String,
    #[serde(default)]
    pub content: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDocInput {
    pub title: Option<String>,
    pub content: Option<String>,
}

pub async fn list_docs(pool: &SqlitePool, project_id: &str, q: Option<&str>) -> AppResult<DocListResponse> {
    let items = if let Some(q) = q {
        let like = format!("%{q}%");
        sqlx::query_as(
            "SELECT id, project_id, title, content, created_at, updated_at FROM docs WHERE project_id = ? AND title LIKE ? ORDER BY updated_at DESC",
        )
        .bind(project_id)
        .bind(&like)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, project_id, title, content, created_at, updated_at FROM docs WHERE project_id = ? ORDER BY updated_at DESC",
        )
        .bind(project_id)
        .fetch_all(pool)
        .await?
    };
    Ok(DocListResponse { items })
}

async fn fetch_doc(pool: &SqlitePool, id: &str) -> AppResult<Doc> {
    let row: Option<Doc> = sqlx::query_as(
        "SELECT id, project_id, title, content, created_at, updated_at FROM docs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.ok_or_else(|| AppError::not_found("文档不存在"))
}

pub async fn get_doc(pool: &SqlitePool, id: &str) -> AppResult<Doc> {
    fetch_doc(pool, id).await
}

pub async fn create_doc(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateDocInput,
) -> AppResult<Doc> {
    let id = gen_id("doc");
    let now = now_iso();
    sqlx::query(
        "INSERT INTO docs (id, project_id, title, content, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.title)
    .bind(&data.content)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;
    fetch_doc(pool, &id).await
}

pub async fn update_doc(pool: &SqlitePool, id: &str, data: &UpdateDocInput) -> AppResult<Doc> {
    let existing = fetch_doc(pool, id).await?;
    sqlx::query("UPDATE docs SET title = ?, content = ?, updated_at = ? WHERE id = ?")
        .bind(data.title.as_deref().unwrap_or(&existing.title))
        .bind(data.content.as_deref().unwrap_or(&existing.content))
        .bind(&now_iso())
        .bind(id)
        .execute(pool)
        .await?;
    fetch_doc(pool, id).await
}

pub async fn delete_doc(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM docs WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("文档不存在"));
    }
    sqlx::query("DELETE FROM docs WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
