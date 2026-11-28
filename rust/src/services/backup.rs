use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::json::{decode_array, encode_array};
use crate::models::Project;
use crate::services::project;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProject {
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub logo: Option<String>,
    pub cover: String,
    pub types: Vec<String>,
    pub stacks: Vec<String>,
    pub platforms: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatus {
    pub name: String,
    pub color: String,
    pub order: i64,
    pub is_done: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSubtask {
    pub title: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportTask {
    pub title: String,
    pub description: String,
    pub priority: String,
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub completed_at: Option<String>,
    pub status_name: String,
    #[serde(default)]
    pub subtasks: Vec<ExportSubtask>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPhaseItem {
    pub title: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPhase {
    pub name: String,
    pub goal_question: String,
    pub start_date: String,
    pub end_date: String,
    pub order: i64,
    #[serde(default)]
    pub items: Vec<ExportPhaseItem>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMilestone {
    pub title: String,
    pub date: String,
    pub done_at: Option<String>,
    pub done_count: Option<i64>,
    pub total_count: Option<i64>,
    pub order: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDoc {
    pub title: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDevlog {
    pub title: String,
    pub date: String,
    pub link: String,
    pub cover: Option<String>,
    pub content: String,
    #[serde(default)]
    pub related_ids: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportBug {
    pub title: String,
    pub description: String,
    pub version: String,
    pub severity: String,
    pub status: String,
    pub resolved_at: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportTimeEntry {
    pub date: String,
    pub hours: f64,
    pub note: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportData {
    pub version: i64,
    pub project: ExportProject,
    #[serde(default)]
    pub statuses: Vec<ExportStatus>,
    #[serde(default)]
    pub tasks: Vec<ExportTask>,
    #[serde(default)]
    pub phases: Vec<ExportPhase>,
    #[serde(default)]
    pub milestones: Vec<ExportMilestone>,
    #[serde(default)]
    pub docs: Vec<ExportDoc>,
    #[serde(default)]
    pub devlogs: Vec<ExportDevlog>,
    #[serde(default)]
    pub bugs: Vec<ExportBug>,
    #[serde(default)]
    pub time_entries: Vec<ExportTimeEntry>,
}

#[derive(sqlx::FromRow)]
struct ProjectRow {
    name: String,
    tagline: String,
    description: String,
    logo: Option<String>,
    cover: String,
    types: String,
    stacks: String,
    platforms: String,
}

pub async fn export_project(pool: &SqlitePool, project_id: &str) -> AppResult<ExportData> {
    let p: Option<ProjectRow> = sqlx::query_as(
        "SELECT name, tagline, description, logo, cover, types, stacks, platforms FROM projects WHERE id = ?",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    let p = p.ok_or_else(|| AppError::not_found("项目不存在"))?;

    let statuses: Vec<(String, String, String, i64, bool)> = sqlx::query_as(
        "SELECT id, name, color, \"order\", is_done FROM task_statuses WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let tasks: Vec<(String, String, String, String, String, Option<String>, Option<String>, String)> = sqlx::query_as(
        "SELECT id, title, description, priority, labels, due_date, completed_at, status_id FROM tasks WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let phases: Vec<(String, String, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, name, goal_question, start_date, end_date, \"order\" FROM phases WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let milestones: Vec<(String, String, Option<String>, Option<i64>, Option<i64>, i64)> = sqlx::query_as(
        "SELECT title, date, done_at, done_count, total_count, \"order\" FROM milestones WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let docs: Vec<(String, String)> = sqlx::query_as(
        "SELECT title, content FROM docs WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let devlogs: Vec<(String, String, String, Option<String>, String, String)> = sqlx::query_as(
        "SELECT title, date, link, cover, content, related_ids FROM devlogs WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let bugs: Vec<(String, String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT title, description, version, severity, status, resolved_at FROM bugs WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let time_entries: Vec<(String, f64, String)> = sqlx::query_as(
        "SELECT date, hours, note FROM time_entries WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let status_name = |status_id: &str| -> String {
        statuses
            .iter()
            .find(|s| s.0 == status_id)
            .map(|s| s.1.clone())
            .unwrap_or_default()
    };

    let mut export_tasks = Vec::new();
    for (id, title, description, priority, labels, due_date, completed_at, status_id) in &tasks {
        let subtasks: Vec<(String, bool)> = sqlx::query_as(
            "SELECT title, done FROM subtasks WHERE task_id = ? ORDER BY \"order\" ASC",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        export_tasks.push(ExportTask {
            title: title.clone(),
            description: description.clone(),
            priority: priority.clone(),
            labels: decode_array(labels),
            due_date: due_date.clone(),
            completed_at: completed_at.clone(),
            status_name: status_name(status_id),
            subtasks: subtasks
                .into_iter()
                .map(|(t, d)| ExportSubtask { title: t, done: d })
                .collect(),
        });
    }

    let mut export_phases = Vec::new();
    for (id, name, goal_question, start_date, end_date, order) in &phases {
        let items: Vec<(String, bool)> = sqlx::query_as(
            "SELECT title, done FROM phase_items WHERE phase_id = ? ORDER BY \"order\" ASC",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        export_phases.push(ExportPhase {
            name: name.clone(),
            goal_question: goal_question.clone(),
            start_date: start_date.clone(),
            end_date: end_date.clone(),
            order: *order,
            items: items
                .into_iter()
                .map(|(t, d)| ExportPhaseItem { title: t, done: d })
                .collect(),
        });
    }

    Ok(ExportData {
        version: 1,
        project: ExportProject {
            name: p.name,
            tagline: p.tagline,
            description: p.description,
            logo: p.logo,
            cover: p.cover,
            types: decode_array(&p.types),
            stacks: decode_array(&p.stacks),
            platforms: decode_array(&p.platforms),
        },
        statuses: statuses
            .into_iter()
            .map(|(_, name, color, order, is_done)| ExportStatus {
                name,
                color,
                order,
                is_done,
            })
            .collect(),
        tasks: export_tasks,
        phases: export_phases,
        milestones: milestones
            .into_iter()
            .map(|(title, date, done_at, done_count, total_count, order)| ExportMilestone {
                title,
                date,
                done_at,
                done_count,
                total_count,
                order,
            })
            .collect(),
        docs: docs
            .into_iter()
            .map(|(title, content)| ExportDoc { title, content })
            .collect(),
        devlogs: devlogs
            .into_iter()
            .map(|(title, date, link, cover, content, related_ids)| ExportDevlog {
                title,
                date,
                link,
                cover,
                content,
                related_ids: decode_array(&related_ids),
            })
            .collect(),
        bugs: bugs
            .into_iter()
            .map(|(title, description, version, severity, status, resolved_at)| ExportBug {
                title,
                description,
                version,
                severity,
                status,
                resolved_at,
            })
            .collect(),
        time_entries: time_entries
            .into_iter()
            .map(|(date, hours, note)| ExportTimeEntry { date, hours, note })
            .collect(),
    })
}

pub async fn import_project(
    pool: &SqlitePool,
    data: &ExportData,
    owner_id: &str,
) -> AppResult<Project> {
    let org_id: Option<String> = sqlx::query_scalar(
        "SELECT organization_id FROM org_members WHERE user_id = ?",
    )
    .bind(owner_id)
    .fetch_optional(pool)
    .await?;
    let org_id = org_id.ok_or_else(|| AppError::bad_request("当前用户尚未加入组织"))?;

    let new_id = gen_id("prj");
    let now = crate::date::now_iso();

    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT INTO projects (id, name, tagline, description, logo, cover, types, stacks, platforms, owner_id, organization_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&new_id)
    .bind(&data.project.name)
    .bind(&data.project.tagline)
    .bind(&data.project.description)
    .bind(&data.project.logo)
    .bind(&data.project.cover)
    .bind(encode_array(&data.project.types))
    .bind(encode_array(&data.project.stacks))
    .bind(encode_array(&data.project.platforms))
    .bind(owner_id)
    .bind(&org_id)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO project_members (id, project_id, user_id, role) VALUES (?, ?, ?, 'admin')",
    )
    .bind(gen_id("pmb"))
    .bind(&new_id)
    .bind(owner_id)
    .execute(&mut *tx)
    .await?;

    let mut status_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for (i, s) in data.statuses.iter().enumerate() {
        let sid = gen_id("sts");
        status_map.insert(s.name.clone(), sid.clone());
        sqlx::query(
            "INSERT INTO task_statuses (id, project_id, name, color, \"order\", is_done) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&sid)
        .bind(&new_id)
        .bind(&s.name)
        .bind(&s.color)
        .bind(if s.order == 0 && i > 0 { i as i64 } else { s.order })
        .bind(s.is_done as i64)
        .execute(&mut *tx)
        .await?;
    }
    let fallback_status = status_map.values().next().cloned();

    for t in &data.tasks {
        let task_id = gen_id("tsk");
        let status_id = status_map
            .get(&t.status_name)
            .cloned()
            .or_else(|| fallback_status.clone())
            .unwrap_or_default();
        sqlx::query(
            "INSERT INTO tasks (id, project_id, status_id, title, description, priority, labels, due_date, completed_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&task_id)
        .bind(&new_id)
        .bind(&status_id)
        .bind(&t.title)
        .bind(&t.description)
        .bind(&t.priority)
        .bind(encode_array(&t.labels))
        .bind(&t.due_date)
        .bind(&t.completed_at)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        for (i, st) in t.subtasks.iter().enumerate() {
            sqlx::query(
                "INSERT INTO subtasks (id, task_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(gen_id("sub"))
            .bind(&task_id)
            .bind(&st.title)
            .bind(st.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
    }

    for ph in &data.phases {
        let phase_id = gen_id("pha");
        sqlx::query(
            "INSERT INTO phases (id, project_id, name, goal_question, start_date, end_date, \"order\") VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&phase_id)
        .bind(&new_id)
        .bind(&ph.name)
        .bind(&ph.goal_question)
        .bind(&ph.start_date)
        .bind(&ph.end_date)
        .bind(ph.order)
        .execute(&mut *tx)
        .await?;
        for (i, it) in ph.items.iter().enumerate() {
            sqlx::query(
                "INSERT INTO phase_items (id, phase_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(gen_id("phi"))
            .bind(&phase_id)
            .bind(&it.title)
            .bind(it.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
    }

    for m in &data.milestones {
        sqlx::query(
            "INSERT INTO milestones (id, project_id, title, date, done_at, done_count, total_count, \"order\", phase_ids) VALUES (?, ?, ?, ?, ?, ?, ?, ?, '[]')",
        )
        .bind(gen_id("mls"))
        .bind(&new_id)
        .bind(&m.title)
        .bind(&m.date)
        .bind(&m.done_at)
        .bind(m.done_count)
        .bind(m.total_count)
        .bind(m.order)
        .execute(&mut *tx)
        .await?;
    }

    for d in &data.docs {
        sqlx::query(
            "INSERT INTO docs (id, project_id, title, content, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(gen_id("doc"))
        .bind(&new_id)
        .bind(&d.title)
        .bind(&d.content)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    for l in &data.devlogs {
        sqlx::query(
            "INSERT INTO devlogs (id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(gen_id("log"))
        .bind(&new_id)
        .bind(&l.title)
        .bind(&l.date)
        .bind(&l.link)
        .bind(&l.cover)
        .bind(&l.content)
        .bind(encode_array(&l.related_ids))
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    for b in &data.bugs {
        sqlx::query(
            "INSERT INTO bugs (id, project_id, title, description, version, severity, status, created_at, resolved_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(gen_id("bug"))
        .bind(&new_id)
        .bind(&b.title)
        .bind(&b.description)
        .bind(&b.version)
        .bind(&b.severity)
        .bind(&b.status)
        .bind(&now)
        .bind(&b.resolved_at)
        .execute(&mut *tx)
        .await?;
    }

    for t in &data.time_entries {
        sqlx::query(
            "INSERT INTO time_entries (id, project_id, task_id, date, hours, note, created_at) VALUES (?, ?, NULL, ?, ?, ?, ?)",
        )
        .bind(gen_id("tme"))
        .bind(&new_id)
        .bind(&t.date)
        .bind(t.hours)
        .bind(&t.note)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    project::get_project(pool, &new_id).await
}
