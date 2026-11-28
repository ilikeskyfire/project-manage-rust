use serde::Deserialize;
use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::id::gen_id;
use crate::json::encode_array;

// ============ 夹具结构（与 test/fixtures/*.json 对齐） ============

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FUser {
    id: String,
    name: String,
    job_title: String,
    email: String,
    avatar_color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FProject {
    id: String,
    name: String,
    tagline: String,
    description: String,
    logo: Option<String>,
    cover: String,
    types: Vec<String>,
    stacks: Vec<String>,
    platforms: Vec<String>,
    owner_id: String,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FMember {
    id: String,
    project_id: String,
    user_id: String,
    role: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FStatus {
    id: String,
    project_id: String,
    name: String,
    color: String,
    order: i64,
    is_done: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FSubtask {
    id: String,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FTask {
    id: String,
    project_id: String,
    status_id: String,
    title: String,
    description: String,
    priority: String,
    labels: Vec<String>,
    due_date: Option<String>,
    completed_at: Option<String>,
    created_at: String,
    updated_at: String,
    #[serde(default)]
    subtasks: Vec<FSubtask>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FPhaseItem {
    id: String,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FPhase {
    id: String,
    project_id: String,
    name: String,
    goal_question: String,
    start_date: String,
    end_date: String,
    order: i64,
    #[serde(default)]
    items: Vec<FPhaseItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FMilestone {
    id: String,
    project_id: String,
    title: String,
    date: String,
    done_at: Option<String>,
    #[serde(default)]
    phases: Vec<String>,
    order: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FDoc {
    id: String,
    project_id: String,
    title: String,
    content: String,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FDevlog {
    id: String,
    project_id: String,
    title: String,
    date: String,
    link: String,
    cover: Option<String>,
    content: String,
    #[serde(default)]
    related_ids: Vec<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FBug {
    id: String,
    project_id: String,
    title: String,
    description: String,
    version: String,
    severity: String,
    status: String,
    created_at: String,
    resolved_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FTimeEntry {
    id: String,
    project_id: String,
    task_id: Option<String>,
    date: String,
    hours: f64,
    note: String,
    created_at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FActivity {
    id: String,
    project_id: String,
    #[serde(rename = "type")]
    activity_type: String,
    title: String,
    at: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FVersion {
    id: String,
    project_id: String,
    name: String,
    release_date: Option<String>,
    status: String,
}

fn load<T: for<'de> Deserialize<'de>>(path: &str) -> Vec<T> {
    serde_json::from_str(path).expect("fixture parse failed")
}

/// 清空全部业务表（按外键依赖顺序）
async fn clear(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let tables = [
        "notifications",
        "subtasks",
        "phase_items",
        "time_entries",
        "activities",
        "bugs",
        "devlogs",
        "docs",
        "milestones",
        "phases",
        "tasks",
        "project_members",
        "task_statuses",
        "versions",
        "projects",
        "org_members",
        "org_positions",
        "organizations",
        "users",
    ];
    for t in tables {
        sqlx::query(&format!("DELETE FROM {t}")).execute(pool).await?;
    }
    Ok(())
}

/// 用黄金测试数据重建数据库
pub async fn seed_database(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    clear(pool).await?;

    let users: Vec<FUser> = load(include_str!("../../test/fixtures/user.json"));
    let projects: Vec<FProject> = load(include_str!("../../test/fixtures/projects.json"));
    let members: Vec<FMember> = load(include_str!("../../test/fixtures/project-members.json"));
    let statuses: Vec<FStatus> = load(include_str!("../../test/fixtures/task-statuses.json"));
    let tasks: Vec<FTask> = load(include_str!("../../test/fixtures/tasks.json"));
    let phases: Vec<FPhase> = load(include_str!("../../test/fixtures/phases.json"));
    let milestones: Vec<FMilestone> = load(include_str!("../../test/fixtures/milestones.json"));
    let docs: Vec<FDoc> = load(include_str!("../../test/fixtures/docs.json"));
    let devlogs: Vec<FDevlog> = load(include_str!("../../test/fixtures/devlogs.json"));
    let bugs: Vec<FBug> = load(include_str!("../../test/fixtures/bugs.json"));
    let time_entries: Vec<FTimeEntry> = load(include_str!("../../test/fixtures/time-entries.json"));
    let activities: Vec<FActivity> = load(include_str!("../../test/fixtures/activities.json"));
    let versions: Vec<FVersion> = load(include_str!("../../test/fixtures/versions.json"));

    let mut tx = pool.begin().await?;

    for u in &users {
        sqlx::query(
            "INSERT INTO users (id, name, job_title, email, avatar_color, created_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&u.id)
        .bind(&u.name)
        .bind(&u.job_title)
        .bind(&u.email)
        .bind(&u.avatar_color)
        .bind(now_iso())
        .execute(&mut *tx)
        .await?;
    }

    for p in &projects {
        sqlx::query(
            "INSERT INTO projects (id, name, tagline, description, logo, cover, types, stacks, platforms, owner_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&p.id)
        .bind(&p.name)
        .bind(&p.tagline)
        .bind(&p.description)
        .bind(&p.logo)
        .bind(&p.cover)
        .bind(encode_array(&p.types))
        .bind(encode_array(&p.stacks))
        .bind(encode_array(&p.platforms))
        .bind(&p.owner_id)
        .bind(&p.created_at)
        .bind(&p.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for m in &members {
        sqlx::query(
            "INSERT INTO project_members (id, project_id, user_id, role) VALUES (?, ?, ?, ?)",
        )
        .bind(&m.id)
        .bind(&m.project_id)
        .bind(&m.user_id)
        .bind(&m.role)
        .execute(&mut *tx)
        .await?;
    }

    for s in &statuses {
        sqlx::query(
            "INSERT INTO task_statuses (id, project_id, name, color, \"order\", is_done) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&s.id)
        .bind(&s.project_id)
        .bind(&s.name)
        .bind(&s.color)
        .bind(s.order)
        .bind(s.is_done as i64)
        .execute(&mut *tx)
        .await?;
    }

    for t in &tasks {
        sqlx::query(
            "INSERT INTO tasks (id, project_id, status_id, title, description, priority, labels, due_date, assignee_id, completed_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?, ?)",
        )
        .bind(&t.id)
        .bind(&t.project_id)
        .bind(&t.status_id)
        .bind(&t.title)
        .bind(&t.description)
        .bind(&t.priority)
        .bind(encode_array(&t.labels))
        .bind(&t.due_date)
        .bind(&t.completed_at)
        .bind(&t.created_at)
        .bind(&t.updated_at)
        .execute(&mut *tx)
        .await?;

        for (i, st) in t.subtasks.iter().enumerate() {
            sqlx::query(
                "INSERT INTO subtasks (id, task_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&st.id)
            .bind(&t.id)
            .bind(&st.title)
            .bind(st.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
    }

    for p in &phases {
        sqlx::query(
            "INSERT INTO phases (id, project_id, name, goal_question, start_date, end_date, \"order\") VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&p.id)
        .bind(&p.project_id)
        .bind(&p.name)
        .bind(&p.goal_question)
        .bind(&p.start_date)
        .bind(&p.end_date)
        .bind(p.order)
        .execute(&mut *tx)
        .await?;

        for (i, it) in p.items.iter().enumerate() {
            sqlx::query(
                "INSERT INTO phase_items (id, phase_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&it.id)
            .bind(&p.id)
            .bind(&it.title)
            .bind(it.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
    }

    // 里程碑进度由关联阶段计算（与 seed.ts 一致）
    for m in &milestones {
        let (done_count, total_count, latest_end) =
            milestone_progress(&mut tx, &m.phases).await?;
        let date = latest_end.unwrap_or_else(|| m.date.clone());

        sqlx::query(
            "INSERT INTO milestones (id, project_id, title, date, done_at, done_count, total_count, \"order\", phase_ids) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&m.id)
        .bind(&m.project_id)
        .bind(&m.title)
        .bind(&date)
        .bind(&m.done_at)
        .bind(done_count)
        .bind(total_count)
        .bind(m.order)
        .bind(encode_array(&m.phases))
        .execute(&mut *tx)
        .await?;
    }

    for d in &docs {
        sqlx::query(
            "INSERT INTO docs (id, project_id, title, content, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&d.id)
        .bind(&d.project_id)
        .bind(&d.title)
        .bind(&d.content)
        .bind(&d.created_at)
        .bind(&d.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for l in &devlogs {
        sqlx::query(
            "INSERT INTO devlogs (id, project_id, title, date, link, cover, content, related_ids, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&l.id)
        .bind(&l.project_id)
        .bind(&l.title)
        .bind(&l.date)
        .bind(&l.link)
        .bind(&l.cover)
        .bind(&l.content)
        .bind(encode_array(&l.related_ids))
        .bind(&l.created_at)
        .bind(&l.updated_at)
        .execute(&mut *tx)
        .await?;
    }

    for b in &bugs {
        sqlx::query(
            "INSERT INTO bugs (id, project_id, title, description, version, severity, status, created_at, resolved_at, task_id, assignee_id, reporter_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, NULL, NULL)",
        )
        .bind(&b.id)
        .bind(&b.project_id)
        .bind(&b.title)
        .bind(&b.description)
        .bind(&b.version)
        .bind(&b.severity)
        .bind(&b.status)
        .bind(&b.created_at)
        .bind(&b.resolved_at)
        .execute(&mut *tx)
        .await?;
    }

    for t in &time_entries {
        sqlx::query(
            "INSERT INTO time_entries (id, project_id, task_id, date, hours, note, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&t.id)
        .bind(&t.project_id)
        .bind(&t.task_id)
        .bind(&t.date)
        .bind(t.hours)
        .bind(&t.note)
        .bind(&t.created_at)
        .execute(&mut *tx)
        .await?;
    }

    for a in &activities {
        sqlx::query(
            "INSERT INTO activities (id, project_id, type, title, at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&a.id)
        .bind(&a.project_id)
        .bind(&a.activity_type)
        .bind(&a.title)
        .bind(&a.at)
        .execute(&mut *tx)
        .await?;
    }

    for v in &versions {
        sqlx::query(
            "INSERT INTO versions (id, project_id, name, release_date, status, created_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&v.id)
        .bind(&v.project_id)
        .bind(&v.name)
        .bind(&v.release_date)
        .bind(&v.status)
        .bind(now_iso())
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    // 建立默认组织、岗位与成员，并把项目归入组织
    ensure_default_org(pool).await?;

    Ok(())
}

/// 建立默认组织 + 岗位，把现有用户按岗位归入组织、项目归入组织（幂等）
pub async fn ensure_default_org(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    let org_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM organizations")
        .fetch_one(pool)
        .await?;
    if org_count > 0 {
        return Ok(());
    }

    let org_id = "org_1";
    sqlx::query("INSERT INTO organizations (id, name, owner_id) VALUES (?, '示例科技', ?)")
        .bind(org_id)
        .bind("usr_1")
        .execute(pool)
        .await?;

    for (i, name) in crate::perms::DEFAULT_POSITIONS.iter().enumerate() {
        sqlx::query(
            "INSERT INTO org_positions (id, organization_id, name, \"order\") VALUES (?, ?, ?, ?)",
        )
        .bind(gen_id("pos"))
        .bind(org_id)
        .bind(name)
        .bind(i as i64)
        .execute(pool)
        .await?;
    }

    // 现有用户按 job_title 归入组织（找不到对应岗位则归入「开发人员」）
    let users: Vec<(String, String)> = sqlx::query_as("SELECT id, job_title FROM users")
        .fetch_all(pool)
        .await?;
    for (uid, job_title) in users {
        let mut pos_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM org_positions WHERE organization_id = ? AND name = ?",
        )
        .bind(org_id)
        .bind(&job_title)
        .fetch_optional(pool)
        .await?;
        if pos_id.is_none() {
            pos_id = sqlx::query_scalar(
                "SELECT id FROM org_positions WHERE organization_id = ? AND name = '开发人员'",
            )
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
        }
        if let Some(pid) = pos_id {
            sqlx::query(
                "INSERT INTO org_members (id, organization_id, user_id, position_id) VALUES (?, ?, ?, ?)",
            )
            .bind(gen_id("om"))
            .bind(org_id)
            .bind(&uid)
            .bind(&pid)
            .execute(pool)
            .await?;
        }
    }

    sqlx::query("UPDATE projects SET organization_id = ? WHERE organization_id IS NULL")
        .bind(org_id)
        .execute(pool)
        .await?;

    Ok(())
}

async fn milestone_progress(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    phase_ids: &[String],
) -> Result<(i64, i64, Option<String>), sqlx::Error> {
    if phase_ids.is_empty() {
        return Ok((0, 0, None));
    }

    let mut done = 0i64;
    let mut total = 0i64;
    let mut latest_end: Option<String> = None;

    for pid in phase_ids {
        let end_date: Option<String> =
            sqlx::query_scalar("SELECT end_date FROM phases WHERE id = ?")
                .bind(pid)
                .fetch_optional(&mut **tx)
                .await?;
        if let Some(e) = end_date {
            match &latest_end {
                Some(cur) if cur >= &e => {}
                _ => latest_end = Some(e),
            }
        }
        let item_done: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM phase_items WHERE phase_id = ? AND done = 1",
        )
        .bind(pid)
        .fetch_one(&mut **tx)
        .await?;
        let item_total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM phase_items WHERE phase_id = ?")
                .bind(pid)
                .fetch_one(&mut **tx)
                .await?;
        done += item_done;
        total += item_total;
    }

    Ok((done, total, latest_end))
}
