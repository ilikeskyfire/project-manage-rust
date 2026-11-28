use sqlx::SqlitePool;

use crate::date::{days_until, end_of_week, parse_date, start_of_week, today};
use crate::error::{AppError, AppResult};
use crate::json::decode_array;
use crate::models::{
    DueSoonTask, LatestDevlog, Overview, OverviewCurrentPhase, OverviewProject, OverviewStats,
    PendingBug, RecentActivity, RunningTask,
};

#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: String,
    name: String,
    tagline: String,
    types: String,
    stacks: String,
    platforms: String,
}

#[derive(sqlx::FromRow)]
struct PhaseRow {
    id: String,
    name: String,
    goal_question: String,
    start_date: String,
    end_date: String,
}

#[derive(sqlx::FromRow)]
struct StatusRow {
    id: String,
    name: String,
    is_done: bool,
}

#[derive(sqlx::FromRow)]
struct TaskRow {
    id: String,
    title: String,
    status_id: String,
    labels: String,
    due_date: Option<String>,
    completed_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct BugRow {
    id: String,
    title: String,
    severity: String,
    version: String,
    status: String,
}

#[derive(sqlx::FromRow)]
struct ActivityRow {
    id: String,
    activity_type: String,
    title: String,
    at: String,
}

#[derive(sqlx::FromRow)]
struct DevlogRow {
    id: String,
    title: String,
    date: String,
    content: String,
}

#[derive(sqlx::FromRow)]
struct TimeRow {
    date: String,
    hours: f64,
}

pub async fn get_overview(pool: &SqlitePool, project_id: &str) -> AppResult<Overview> {
    let project: Option<ProjectRow> = sqlx::query_as(
        "SELECT id, name, tagline, types, stacks, platforms FROM projects WHERE id = ?",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    let project = project.ok_or_else(|| AppError::not_found("项目不存在"))?;

    let phases: Vec<PhaseRow> = sqlx::query_as(
        "SELECT id, name, goal_question, start_date, end_date FROM phases WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let statuses: Vec<StatusRow> = sqlx::query_as(
        "SELECT id, name, is_done FROM task_statuses WHERE project_id = ? ORDER BY \"order\" ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let tasks: Vec<TaskRow> = sqlx::query_as(
        "SELECT id, title, status_id, labels, due_date, completed_at FROM tasks WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let bugs: Vec<BugRow> = sqlx::query_as(
        "SELECT id, title, severity, version, status FROM bugs WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let activities: Vec<ActivityRow> = sqlx::query_as(
        "SELECT id, type AS activity_type, title, at FROM activities WHERE project_id = ? ORDER BY at DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let devlogs: Vec<DevlogRow> = sqlx::query_as(
        "SELECT id, title, date, content FROM devlogs WHERE project_id = ? ORDER BY date DESC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let time_entries: Vec<TimeRow> = sqlx::query_as(
        "SELECT date, hours FROM time_entries WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let now = today();
    let today_str = now.format("%Y-%m-%d").to_string();
    let week_start = start_of_week(now);
    let week_end = end_of_week(now);
    let week_start_str = week_start.format("%Y-%m-%d").to_string();
    let week_end_str = week_end.format("%Y-%m-%d").to_string();

    // 当前阶段：今天落在区间内，否则下一个未开始，否则最后一个
    let current_phase = phases
        .iter()
        .find(|p| p.start_date <= today_str && today_str <= p.end_date)
        .or_else(|| phases.iter().find(|p| p.start_date > today_str))
        .or_else(|| phases.last());

    let is_done = |status_id: &str| -> bool {
        statuses
            .iter()
            .find(|s| s.id == status_id)
            .map(|s| s.is_done)
            .unwrap_or(false)
    };

    let open_tasks = tasks.iter().filter(|t| !is_done(&t.status_id)).count() as i64;
    let week_done = tasks
        .iter()
        .filter(|t| {
            if let Some(c) = &t.completed_at {
                let d = &c[..c.len().min(10)];
                d >= week_start_str.as_str() && d < week_end_str.as_str()
            } else {
                false
            }
        })
        .count() as i64;
    let open_bugs = bugs.iter().filter(|b| b.status == "open").count() as i64;
    let week_hours = time_entries
        .iter()
        .filter(|t| t.date >= week_start_str && t.date < week_end_str)
        .map(|t| t.hours)
        .sum::<f64>();

    let running_status = statuses.iter().find(|s| s.name == "进行中");
    let mut running_tasks: Vec<&TaskRow> = tasks
        .iter()
        .filter(|t| running_status.map(|s| s.id == t.status_id).unwrap_or(false))
        .collect();
    running_tasks.sort_by_key(|t| t.due_date.clone().unwrap_or_default());
    let running_tasks: Vec<RunningTask> = running_tasks
        .into_iter()
        .take(3)
        .map(|t| RunningTask {
            id: t.id.clone(),
            title: t.title.clone(),
            due_date: t.due_date.clone(),
            labels: decode_array(&t.labels),
            status_name: statuses
                .iter()
                .find(|s| s.id == t.status_id)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
        })
        .collect();

    let pending_bugs: Vec<PendingBug> = bugs
        .iter()
        .filter(|b| b.status == "open")
        .map(|b| PendingBug {
            id: b.id.clone(),
            title: b.title.clone(),
            severity: b.severity.clone(),
            version: b.version.clone(),
        })
        .collect();

    let recent_activities: Vec<RecentActivity> = activities
        .iter()
        .take(5)
        .map(|a| RecentActivity {
            id: a.id.clone(),
            activity_type: a.activity_type.clone(),
            title: a.title.clone(),
            at: a.at.clone(),
        })
        .collect();

    let mut due_soon: Vec<&TaskRow> = tasks
        .iter()
        .filter(|t| {
            if let Some(due) = &t.due_date {
                let d = parse_date(due);
                let days = days_until(d, now);
                !is_done(&t.status_id) && days >= 0 && days <= 7
            } else {
                false
            }
        })
        .collect();
    due_soon.sort_by_key(|t| t.due_date.clone().unwrap_or_default());
    let due_soon: Vec<DueSoonTask> = due_soon
        .into_iter()
        .take(2)
        .map(|t| DueSoonTask {
            id: t.id.clone(),
            title: t.title.clone(),
            due_date: t.due_date.clone(),
        })
        .collect();

    let latest_devlog = devlogs.first().map(|d| LatestDevlog {
        id: d.id.clone(),
        title: d.title.clone(),
        date: d.date.clone(),
        excerpt: d.content.chars().take(80).collect(),
    });

    let current_phase = match current_phase {
        Some(p) => {
            let done: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM phase_items WHERE phase_id = ? AND done = 1",
            )
            .bind(&p.id)
            .fetch_one(pool)
            .await?;
            let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM phase_items WHERE phase_id = ?")
                .bind(&p.id)
                .fetch_one(pool)
                .await?;
            Some(OverviewCurrentPhase {
                id: p.id.clone(),
                name: p.name.clone(),
                goal_question: p.goal_question.clone(),
                start_date: p.start_date.clone(),
                end_date: p.end_date.clone(),
                days_left: days_until(parse_date(&p.end_date), now),
                items_done: done,
                items_total: total,
            })
        }
        None => None,
    };

    Ok(Overview {
        project: OverviewProject {
            id: project.id,
            name: project.name,
            tagline: project.tagline,
            types: decode_array(&project.types),
            stacks: decode_array(&project.stacks),
            platforms: decode_array(&project.platforms),
        },
        current_phase,
        stats: OverviewStats {
            open_tasks,
            week_done,
            open_bugs,
            week_hours,
        },
        running_tasks,
        pending_bugs,
        recent_activities,
        due_soon,
        latest_devlog,
    })
}
