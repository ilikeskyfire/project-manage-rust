use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::json::{decode_array, encode_array};
use crate::models::{SubTask, Task, TaskListResponse, TaskStatus, StatusListResponse};
use crate::services::notification::create_notification;

#[derive(sqlx::FromRow)]
struct TaskRow {
    id: String,
    project_id: String,
    status_id: String,
    title: String,
    description: String,
    priority: String,
    labels: String,
    due_date: Option<String>,
    assignee_id: Option<String>,
    completed_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(sqlx::FromRow)]
struct SubtaskRow {
    id: String,
    title: String,
    done: bool,
    order: i64,
}

async fn subtasks_of(pool: &SqlitePool, task_id: &str) -> AppResult<Vec<SubTask>> {
    let rows: Vec<SubtaskRow> = sqlx::query_as(
        "SELECT id, title, done, \"order\" FROM subtasks WHERE task_id = ? ORDER BY \"order\" ASC",
    )
    .bind(task_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| SubTask {
            id: r.id,
            title: r.title,
            done: r.done,
            order: r.order,
        })
        .collect())
}

fn to_dto(t: &TaskRow, subtasks: Vec<SubTask>) -> Task {
    Task {
        id: t.id.clone(),
        project_id: t.project_id.clone(),
        status_id: t.status_id.clone(),
        title: t.title.clone(),
        description: t.description.clone(),
        priority: t.priority.clone(),
        labels: decode_array(&t.labels),
        due_date: t.due_date.clone(),
        assignee_id: t.assignee_id.clone(),
        completed_at: t.completed_at.clone(),
        created_at: t.created_at.clone(),
        updated_at: t.updated_at.clone(),
        subtasks,
    }
}

async fn fetch_task(pool: &SqlitePool, id: &str) -> AppResult<(TaskRow, Vec<SubTask>)> {
    let row: Option<TaskRow> = sqlx::query_as(
        "SELECT id, project_id, status_id, title, description, priority, labels, due_date, assignee_id, completed_at, created_at, updated_at FROM tasks WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("任务不存在"))?;
    let subtasks = subtasks_of(pool, id).await?;
    Ok((row, subtasks))
}

pub async fn list_tasks(pool: &SqlitePool, project_id: &str) -> AppResult<TaskListResponse> {
    let rows: Vec<TaskRow> = sqlx::query_as(
        "SELECT id, project_id, status_id, title, description, priority, labels, due_date, assignee_id, completed_at, created_at, updated_at FROM tasks WHERE project_id = ? ORDER BY created_at ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for r in &rows {
        let subtasks = subtasks_of(pool, &r.id).await?;
        items.push(to_dto(r, subtasks));
    }
    Ok(TaskListResponse { items })
}

pub async fn get_task(pool: &SqlitePool, id: &str) -> AppResult<Task> {
    let (row, subtasks) = fetch_task(pool, id).await?;
    Ok(to_dto(&row, subtasks))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubTaskInput {
    pub title: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status_id: Option<String>,
    #[serde(default = "default_priority")]
    pub priority: String,
    #[serde(default)]
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub assignee_id: Option<String>,
    #[serde(default)]
    pub subtasks: Vec<SubTaskInput>,
}

fn default_priority() -> String {
    "medium".to_string()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status_id: Option<String>,
    pub priority: Option<String>,
    pub labels: Option<Vec<String>>,
    pub due_date: Option<Option<String>>,
    pub assignee_id: Option<Option<String>>,
    pub subtasks: Option<Vec<SubTaskInput>>,
}

pub async fn create_task(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateTaskInput,
) -> AppResult<Task> {
    let status_id = match &data.status_id {
        Some(id) => id.clone(),
        None => {
            let first: Option<String> = sqlx::query_scalar(
                "SELECT id FROM task_statuses WHERE project_id = ? ORDER BY \"order\" ASC LIMIT 1",
            )
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
            first.ok_or_else(|| AppError::bad_request("项目还没有状态列"))?
        }
    };

    let id = gen_id("tsk");
    let now = now_iso();

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO tasks (id, project_id, status_id, title, description, priority, labels, due_date, assignee_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&status_id)
    .bind(&data.title)
    .bind(&data.description)
    .bind(&data.priority)
    .bind(encode_array(&data.labels))
    .bind(&data.due_date)
    .bind(&data.assignee_id)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    for (i, s) in data.subtasks.iter().enumerate() {
        sqlx::query(
            "INSERT INTO subtasks (id, task_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
        )
        .bind(gen_id("sub"))
        .bind(&id)
        .bind(&s.title)
        .bind(s.done as i64)
        .bind(i as i64)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    get_task(pool, &id).await
}

pub async fn update_task(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateTaskInput,
) -> AppResult<Task> {
    let (existing, _) = fetch_task(pool, id).await?;

    let mut notify_reporter_id: Option<String> = None;
    let mut bug_title = String::new();

    let mut tx = pool.begin().await?;

    let mut is_done = false;
    let mut new_completed_at: Option<String> = existing.completed_at.clone();

    if let Some(status_id) = &data.status_id {
        let s: Option<(bool,)> = sqlx::query_as("SELECT is_done FROM task_statuses WHERE id = ?")
            .bind(status_id)
            .fetch_optional(&mut *tx)
            .await?;
        let s = s.ok_or_else(|| AppError::not_found("状态列不存在"))?;
        is_done = s.0;
        new_completed_at = if is_done { Some(now_iso()) } else { None };
    }

    sqlx::query(
        "UPDATE tasks SET title = ?, description = ?, status_id = ?, priority = ?, labels = ?, due_date = ?, assignee_id = ?, completed_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(data.title.as_deref().unwrap_or(&existing.title))
    .bind(data.description.as_deref().unwrap_or(&existing.description))
    .bind(data.status_id.as_deref().unwrap_or(&existing.status_id))
    .bind(data.priority.as_deref().unwrap_or(&existing.priority))
    .bind(data.labels.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&decode_array(&existing.labels))))
    .bind(match &data.due_date {
        Some(v) => v.clone(),
        None => existing.due_date.clone(),
    })
    .bind(match &data.assignee_id {
        Some(v) => v.clone(),
        None => existing.assignee_id.clone(),
    })
    .bind(&new_completed_at)
    .bind(&now_iso())
    .bind(id)
    .execute(&mut *tx)
    .await?;

    // 任务被置为完成时，若关联 Bug，则 Bug 进入待验收并通知报告人
    if is_done {
        let linked: Option<(String, Option<String>)> =
            sqlx::query_as("SELECT id, reporter_id FROM bugs WHERE task_id = ?")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        if let Some((bug_id, reporter)) = linked {
            sqlx::query("UPDATE bugs SET status = 'pending_accept' WHERE id = ?")
                .bind(&bug_id)
                .execute(&mut *tx)
                .await?;
            notify_reporter_id = reporter;
            bug_title = sqlx::query_scalar("SELECT title FROM bugs WHERE id = ?")
                .bind(&bug_id)
                .fetch_one(&mut *tx)
                .await?;
        }
    }

    if let Some(subtasks) = &data.subtasks {
        sqlx::query("DELETE FROM subtasks WHERE task_id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for (i, s) in subtasks.iter().enumerate() {
            sqlx::query(
                "INSERT INTO subtasks (id, task_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(gen_id("sub"))
            .bind(id)
            .bind(&s.title)
            .bind(s.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    if let Some(reporter) = notify_reporter_id {
        create_notification(
            pool,
            &reporter,
            None,
            "bug.pending_accept",
            "Bug 待验收",
            &bug_title,
            &format!("/p/{}/bugs", existing.project_id),
        )
        .await?;
    }

    get_task(pool, id).await
}

pub async fn delete_task(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM tasks WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("任务不存在"));
    }
    sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ============ 状态列 ============

pub async fn list_statuses(pool: &SqlitePool, project_id: &str) -> AppResult<StatusListResponse> {
    let items: Vec<TaskStatus> = sqlx::query_as(
        "SELECT id, project_id, name, color, \"order\", is_done FROM task_statuses WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(StatusListResponse { items })
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateStatusInput {
    pub name: String,
    #[serde(default = "default_color")]
    pub color: String,
}

fn default_color() -> String {
    "#888888".to_string()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatusInput {
    pub name: Option<String>,
    pub color: Option<String>,
    pub order: Option<i64>,
}

pub async fn create_status(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateStatusInput,
) -> AppResult<TaskStatus> {
    let max: Option<i64> = sqlx::query_scalar(
        "SELECT \"order\" FROM task_statuses WHERE project_id = ? ORDER BY \"order\" DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;

    let id = gen_id("sts");
    sqlx::query(
        "INSERT INTO task_statuses (id, project_id, name, color, \"order\", is_done) VALUES (?, ?, ?, ?, ?, 0)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.name)
    .bind(&data.color)
    .bind(max.unwrap_or(-1) + 1)
    .execute(pool)
    .await?;

    let s: TaskStatus = sqlx::query_as(
        "SELECT id, project_id, name, color, \"order\", is_done FROM task_statuses WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;
    Ok(s)
}

pub async fn update_status(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateStatusInput,
) -> AppResult<TaskStatus> {
    let existing: Option<(String, String, i64)> =
        sqlx::query_as("SELECT name, color, \"order\" FROM task_statuses WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let existing =
        existing.ok_or_else(|| AppError::not_found("状态列不存在"))?;

    sqlx::query("UPDATE task_statuses SET name = ?, color = ?, \"order\" = ? WHERE id = ?")
        .bind(data.name.as_deref().unwrap_or(&existing.0))
        .bind(data.color.as_deref().unwrap_or(&existing.1))
        .bind(data.order.unwrap_or(existing.2))
        .bind(id)
        .execute(pool)
        .await?;

    let s: TaskStatus = sqlx::query_as(
        "SELECT id, project_id, name, color, \"order\", is_done FROM task_statuses WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(s)
}

pub async fn delete_status(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let existing: Option<(String,)> = sqlx::query_as("SELECT project_id FROM task_statuses WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let existing = existing.ok_or_else(|| AppError::not_found("状态列不存在"))?;

    let mut tx = pool.begin().await?;
    let target: Option<String> = sqlx::query_scalar(
        "SELECT id FROM task_statuses WHERE project_id = ? AND is_done = 0 AND id != ? ORDER BY \"order\" ASC LIMIT 1",
    )
    .bind(&existing.0)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let target = target.ok_or_else(|| AppError::bad_request("没有可迁移的目标状态列"))?;

    sqlx::query("UPDATE tasks SET status_id = ?, completed_at = NULL WHERE status_id = ?")
        .bind(&target)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM task_statuses WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
