use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{Bug, BugListResponse};
use crate::perms::{has_permission, perm};
use crate::services::notification::create_notification;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBugInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    #[serde(default = "default_status")]
    pub status: String,
    pub assignee_id: Option<String>,
}

fn default_severity() -> String {
    "normal".to_string()
}
fn default_status() -> String {
    "open".to_string()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBugInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub version: Option<String>,
    pub severity: Option<String>,
    pub status: Option<String>,
    pub assignee_id: Option<Option<String>>,
}

pub async fn list_bugs(
    pool: &SqlitePool,
    project_id: &str,
    severity: Option<&str>,
    status: Option<&str>,
    q: Option<&str>,
) -> AppResult<BugListResponse> {
    let mut query = String::from(
        "SELECT id, project_id, title, description, version, severity, status, created_at, resolved_at, task_id, assignee_id, reporter_id FROM bugs WHERE project_id = ?",
    );
    let mut binds: Vec<String> = vec![project_id.to_string()];

    if let Some(s) = severity {
        query.push_str(" AND severity = ?");
        binds.push(s.to_string());
    }
    if let Some(s) = status {
        query.push_str(" AND status = ?");
        binds.push(s.to_string());
    }
    if let Some(q) = q {
        query.push_str(" AND title LIKE ?");
        binds.push(format!("%{q}%"));
    }
    query.push_str(" ORDER BY created_at DESC");

    let mut q = sqlx::query_as::<_, Bug>(&query);
    for b in &binds {
        q = q.bind(b);
    }
    let items = q.fetch_all(pool).await?;

    Ok(BugListResponse { items })
}

async fn fetch_bug(pool: &SqlitePool, id: &str) -> AppResult<Bug> {
    let row: Option<Bug> = sqlx::query_as(
        "SELECT id, project_id, title, description, version, severity, status, created_at, resolved_at, task_id, assignee_id, reporter_id FROM bugs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.ok_or_else(|| AppError::not_found("Bug 不存在"))
}

pub async fn get_bug(pool: &SqlitePool, id: &str) -> AppResult<Bug> {
    fetch_bug(pool, id).await
}

pub async fn create_bug(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateBugInput,
    reporter_id: Option<&str>,
) -> AppResult<Bug> {
    let mut tx = pool.begin().await?;

    let first_todo: Option<String> = sqlx::query_scalar(
        "SELECT id FROM task_statuses WHERE project_id = ? AND is_done = 0 ORDER BY \"order\" ASC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let first_todo = first_todo.ok_or_else(|| AppError::bad_request("项目还没有状态列"))?;

    let assignee_id = match &data.assignee_id {
        Some(id) => Some(id.clone()),
        None => sqlx::query_scalar(
            "SELECT user_id FROM project_members WHERE project_id = ? AND role = 'developer' LIMIT 1",
        )
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?,
    };

    let task_id = gen_id("tsk");
    let now = now_iso();
    sqlx::query(
        "INSERT INTO tasks (id, project_id, status_id, title, description, priority, labels, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'medium', '[]', ?, ?)",
    )
    .bind(&task_id)
    .bind(project_id)
    .bind(&first_todo)
    .bind(&data.title)
    .bind(&data.description)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    let bug_id = gen_id("bug");
    sqlx::query(
        "INSERT INTO bugs (id, project_id, title, description, version, severity, status, created_at, task_id, assignee_id, reporter_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&bug_id)
    .bind(project_id)
    .bind(&data.title)
    .bind(&data.description)
    .bind(&data.version)
    .bind(&data.severity)
    .bind(&data.status)
    .bind(&now)
    .bind(&task_id)
    .bind(&assignee_id)
    .bind(reporter_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    if let Some(aid) = &assignee_id {
        if Some(aid.as_str()) != reporter_id {
            create_notification(
                pool,
                aid,
                reporter_id,
                "bug.assigned",
                "新 Bug 待修复",
                &data.title,
                &format!("/p/{project_id}/bugs"),
            )
            .await?;
        }
    }

    fetch_bug(pool, &bug_id).await
}

pub async fn update_bug(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateBugInput,
    actor_id: Option<&str>,
) -> AppResult<Bug> {
    let existing = fetch_bug(pool, id).await?;

    if (data.status.as_deref() == Some("resolved") || data.status.as_deref() == Some("in_progress"))
        && actor_id.is_some()
    {
        let role: Option<String> = sqlx::query_scalar(
            "SELECT role FROM project_members WHERE project_id = ? AND user_id = ?",
        )
        .bind(&existing.project_id)
        .bind(actor_id.unwrap())
        .fetch_optional(pool)
        .await?;
        if !has_permission(role.as_deref(), perm::BUG_VERIFY) {
            return Err(AppError::forbidden("没有权限验收 Bug"));
        }
    }

    let final_resolved_at: Option<String> = if data.status.is_some() {
        if data.status.as_deref() == Some("resolved") {
            Some(now_iso())
        } else {
            None
        }
    } else {
        existing.resolved_at.clone()
    };

    sqlx::query(
        "UPDATE bugs SET title = ?, description = ?, version = ?, severity = ?, status = ?, assignee_id = ?, resolved_at = ? WHERE id = ?",
    )
    .bind(data.title.as_deref().unwrap_or(&existing.title))
    .bind(data.description.as_deref().unwrap_or(&existing.description))
    .bind(data.version.as_deref().unwrap_or(&existing.version))
    .bind(data.severity.as_deref().unwrap_or(&existing.severity))
    .bind(data.status.as_deref().unwrap_or(&existing.status))
    .bind(match &data.assignee_id {
        Some(v) => v.clone(),
        None => existing.assignee_id.clone(),
    })
    .bind(final_resolved_at.as_deref())
    .bind(id)
    .execute(pool)
    .await?;

    if let Some(aid) = &existing.assignee_id {
        match data.status.as_deref() {
            Some("resolved") => {
                create_notification(
                    pool,
                    aid,
                    None,
                    "bug.resolved",
                    "Bug 已解决",
                    &existing.title,
                    &format!("/p/{}/bugs", existing.project_id),
                )
                .await?;
            }
            Some("in_progress") => {
                create_notification(
                    pool,
                    aid,
                    None,
                    "bug.rejected",
                    "Bug 验收不通过",
                    &existing.title,
                    &format!("/p/{}/bugs", existing.project_id),
                )
                .await?;
            }
            _ => {}
        }
    }

    fetch_bug(pool, id).await
}

pub async fn delete_bug(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM bugs WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Bug 不存在"));
    }
    sqlx::query("DELETE FROM bugs WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ============ 导出 ============

fn csv_escape(v: &str) -> String {
    if v.contains('"') || v.contains(',') || v.contains('\r') || v.contains('\n') {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

pub async fn export_bugs_csv(pool: &SqlitePool, project_id: &str) -> AppResult<String> {
    let bugs: Vec<Bug> = sqlx::query_as(
        "SELECT id, project_id, title, description, version, severity, status, created_at, resolved_at, task_id, assignee_id, reporter_id FROM bugs WHERE project_id = ? ORDER BY created_at ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let headers = ["title", "severity", "status", "version", "description"];
    let mut lines = vec![headers.join(",")];
    for b in &bugs {
        let row = [
            csv_escape(&b.title),
            csv_escape(&b.severity),
            csv_escape(&b.status),
            csv_escape(&b.version),
            csv_escape(&b.description),
        ];
        lines.push(row.join(","));
    }
    Ok(format!("\u{FEFF}{}", lines.join("\r\n")))
}

pub async fn export_bugs_excel(pool: &SqlitePool, project_id: &str) -> AppResult<Vec<u8>> {
    let bugs: Vec<Bug> = sqlx::query_as(
        "SELECT id, project_id, title, description, version, severity, status, created_at, resolved_at, task_id, assignee_id, reporter_id FROM bugs WHERE project_id = ? ORDER BY created_at ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();

    let bold = rust_xlsxwriter::Format::new().set_bold();
    let wrap = rust_xlsxwriter::Format::new().set_text_wrap();

    let headers = ["标题", "严重度", "状态", "版本", "描述"];
    for (i, h) in headers.iter().enumerate() {
        sheet.write_string_with_format(0, i as u16, *h, &bold)?;
    }
    sheet.set_column_width(0, 32)?;
    sheet.set_column_width(1, 10)?;
    sheet.set_column_width(2, 12)?;
    sheet.set_column_width(3, 12)?;
    sheet.set_column_width(4, 60)?;

    for (row_idx, b) in bugs.iter().enumerate() {
        let r = (row_idx + 1) as u32;
        sheet.write_string(r, 0, &b.title)?;
        sheet.write_string(r, 1, &b.severity)?;
        sheet.write_string(r, 2, &b.status)?;
        sheet.write_string(r, 3, &b.version)?;
        sheet.write_string_with_format(r, 4, &strip_images(&b.description), &wrap)?;
    }

    Ok(workbook.save_to_buffer()?)
}

fn strip_images(markdown: &str) -> String {
    // 将图片语法替换为占位符，避免导出原始 markdown 图片路径
    let mut out = String::with_capacity(markdown.len());
    let mut i = 0;
    while i < markdown.len() {
        if markdown.as_bytes()[i] == b'!' && i + 1 < markdown.len() && markdown.as_bytes()[i + 1] == b'[' {
            if let Some(rel) = markdown[i..].find("](") {
                let open = i + rel;
                if let Some(rel2) = markdown[open..].find(')') {
                    out.push_str("[图片]");
                    i = open + rel2 + 1;
                    continue;
                }
            }
        }
        let ch = markdown[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
