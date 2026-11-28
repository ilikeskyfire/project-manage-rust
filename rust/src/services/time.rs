use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{TimeEntry, TimeEntryListResponse};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTimeEntryInput {
    pub date: String,
    pub hours: f64,
    #[serde(default)]
    pub note: String,
    pub task_id: Option<String>,
}

pub async fn list_time_entries(pool: &SqlitePool, project_id: &str) -> AppResult<TimeEntryListResponse> {
    let items: Vec<TimeEntry> = sqlx::query_as(
        "SELECT id, project_id, task_id, date, hours, note, created_at FROM time_entries WHERE project_id = ? ORDER BY date DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(TimeEntryListResponse { items })
}

pub async fn create_time_entry(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateTimeEntryInput,
) -> AppResult<TimeEntry> {
    let id = gen_id("tme");
    let now = now_iso();
    sqlx::query(
        "INSERT INTO time_entries (id, project_id, task_id, date, hours, note, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.task_id)
    .bind(&data.date)
    .bind(data.hours)
    .bind(&data.note)
    .bind(&now)
    .execute(pool)
    .await?;

    let e: TimeEntry = sqlx::query_as(
        "SELECT id, project_id, task_id, date, hours, note, created_at FROM time_entries WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;
    Ok(e)
}

pub async fn delete_time_entry(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM time_entries WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("工时记录不存在"));
    }
    sqlx::query("DELETE FROM time_entries WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
