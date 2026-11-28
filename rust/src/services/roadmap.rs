use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::json::{decode_array, encode_array};
use crate::models::{Milestone, MilestoneListResponse, Phase, PhaseItem, PhaseListResponse};

#[derive(sqlx::FromRow)]
struct PhaseRow {
    id: String,
    project_id: String,
    name: String,
    goal_question: String,
    start_date: String,
    end_date: String,
    order: i64,
}

#[derive(sqlx::FromRow)]
struct PhaseItemRow {
    id: String,
    title: String,
    done: bool,
    order: i64,
}

#[derive(sqlx::FromRow)]
struct MilestoneRow {
    id: String,
    project_id: String,
    phase_ids: String,
    title: String,
    date: String,
    done_at: Option<String>,
    done_count: Option<i64>,
    total_count: Option<i64>,
    order: i64,
}

async fn items_of(pool: &SqlitePool, phase_id: &str) -> AppResult<Vec<PhaseItem>> {
    let rows: Vec<PhaseItemRow> = sqlx::query_as(
        "SELECT id, title, done, \"order\" FROM phase_items WHERE phase_id = ? ORDER BY \"order\" ASC",
    )
    .bind(phase_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| PhaseItem {
            id: r.id,
            title: r.title,
            done: r.done,
            order: r.order,
        })
        .collect())
}

fn phase_dto(p: &PhaseRow, items: Vec<PhaseItem>) -> Phase {
    Phase {
        id: p.id.clone(),
        project_id: p.project_id.clone(),
        name: p.name.clone(),
        goal_question: p.goal_question.clone(),
        start_date: p.start_date.clone(),
        end_date: p.end_date.clone(),
        order: p.order,
        items,
    }
}

fn milestone_dto(m: &MilestoneRow) -> Milestone {
    Milestone {
        id: m.id.clone(),
        project_id: m.project_id.clone(),
        phase_ids: decode_array(&m.phase_ids),
        title: m.title.clone(),
        date: m.date.clone(),
        done_at: m.done_at.clone(),
        done_count: m.done_count,
        total_count: m.total_count,
        order: m.order,
    }
}

pub async fn list_phases(pool: &SqlitePool, project_id: &str) -> AppResult<PhaseListResponse> {
    let rows: Vec<PhaseRow> = sqlx::query_as(
        "SELECT id, project_id, name, goal_question, start_date, end_date, \"order\" FROM phases WHERE project_id = ? ORDER BY start_date ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;

    let mut items = Vec::with_capacity(rows.len());
    for r in &rows {
        let its = items_of(pool, &r.id).await?;
        items.push(phase_dto(r, its));
    }
    Ok(PhaseListResponse { items })
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseItemInput {
    pub title: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePhaseInput {
    pub name: String,
    #[serde(default)]
    pub goal_question: String,
    pub start_date: String,
    pub end_date: String,
    #[serde(default)]
    pub items: Vec<PhaseItemInput>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePhaseInput {
    pub name: Option<String>,
    pub goal_question: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub items: Option<Vec<PhaseItemInput>>,
}

async fn assert_no_overlap(
    pool: &SqlitePool,
    project_id: &str,
    start: &str,
    end: &str,
    exclude_id: Option<&str>,
) -> AppResult<()> {
    let rows: Vec<(String, String, String)> = if let Some(ex) = exclude_id {
        sqlx::query_as(
            "SELECT name, start_date, end_date FROM phases WHERE project_id = ? AND id != ?",
        )
        .bind(project_id)
        .bind(ex)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as("SELECT name, start_date, end_date FROM phases WHERE project_id = ?")
            .bind(project_id)
            .fetch_all(pool)
            .await?
    };

    for (name, p_start, p_end) in rows {
        if start < p_end.as_str() && end > p_start.as_str() {
            return Err(AppError::bad_request(format!("阶段时间与「{name}」重叠")));
        }
    }
    Ok(())
}

pub async fn create_phase(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreatePhaseInput,
) -> AppResult<Phase> {
    if data.start_date > data.end_date {
        return Err(AppError::bad_request("结束日期不能早于开始日期"));
    }
    assert_no_overlap(pool, project_id, &data.start_date, &data.end_date, None).await?;

    let max: Option<i64> = sqlx::query_scalar(
        "SELECT \"order\" FROM phases WHERE project_id = ? ORDER BY \"order\" DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;

    let id = gen_id("pha");
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO phases (id, project_id, name, goal_question, start_date, end_date, \"order\") VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(&data.name)
    .bind(&data.goal_question)
    .bind(&data.start_date)
    .bind(&data.end_date)
    .bind(max.unwrap_or(-1) + 1)
    .execute(&mut *tx)
    .await?;

    for (i, it) in data.items.iter().enumerate() {
        sqlx::query(
            "INSERT INTO phase_items (id, phase_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
        )
        .bind(gen_id("phi"))
        .bind(&id)
        .bind(&it.title)
        .bind(it.done as i64)
        .bind(i as i64)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    fetch_phase(pool, &id).await
}

async fn fetch_phase(pool: &SqlitePool, id: &str) -> AppResult<Phase> {
    let row: Option<PhaseRow> = sqlx::query_as(
        "SELECT id, project_id, name, goal_question, start_date, end_date, \"order\" FROM phases WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("阶段不存在"))?;
    let items = items_of(pool, id).await?;
    Ok(phase_dto(&row, items))
}

pub async fn update_phase(
    pool: &SqlitePool,
    id: &str,
    data: &UpdatePhaseInput,
) -> AppResult<Phase> {
    let existing: Option<(String, String, String, String)> = sqlx::query_as(
        "SELECT project_id, name, start_date, end_date FROM phases WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let (project_id, _, old_start, old_end) =
        existing.ok_or_else(|| AppError::not_found("阶段不存在"))?;

    let new_start = data.start_date.clone().unwrap_or(old_start);
    let new_end = data.end_date.clone().unwrap_or(old_end);
    if new_start > new_end {
        return Err(AppError::bad_request("结束日期不能早于开始日期"));
    }
    assert_no_overlap(pool, &project_id, &new_start, &new_end, Some(id)).await?;

    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE phases SET name = COALESCE(?, name), goal_question = COALESCE(?, goal_question), start_date = ?, end_date = ? WHERE id = ?",
    )
    .bind(&data.name)
    .bind(&data.goal_question)
    .bind(&new_start)
    .bind(&new_end)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    if let Some(items) = &data.items {
        sqlx::query("DELETE FROM phase_items WHERE phase_id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for (i, it) in items.iter().enumerate() {
            sqlx::query(
                "INSERT INTO phase_items (id, phase_id, title, done, \"order\") VALUES (?, ?, ?, ?, ?)",
            )
            .bind(gen_id("phi"))
            .bind(id)
            .bind(&it.title)
            .bind(it.done as i64)
            .bind(i as i64)
            .execute(&mut *tx)
            .await?;
        }
        // 重新计算关联里程碑的进度
        let linked: Vec<(String, String)> =
            sqlx::query_as("SELECT id, phase_ids FROM milestones WHERE project_id = ?")
                .bind(&project_id)
                .fetch_all(&mut *tx)
                .await?;
        for (mid, phase_ids) in linked {
            let ids = decode_array(&phase_ids);
            if !ids.iter().any(|x| x == id) {
                continue;
            }
            let (done, total) = calc_progress(&mut tx, &ids).await?;
            sqlx::query("UPDATE milestones SET done_count = ?, total_count = ? WHERE id = ?")
                .bind(done)
                .bind(total)
                .bind(&mid)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;

    fetch_phase(pool, id).await
}

pub async fn delete_phase(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM phases WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("阶段不存在"));
    }
    sqlx::query("DELETE FROM phases WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ============ 里程碑 ============

async fn calc_progress(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    phase_ids: &[String],
) -> AppResult<(i64, i64)> {
    let mut done = 0i64;
    let mut total = 0i64;
    for pid in phase_ids {
        let d: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM phase_items WHERE phase_id = ? AND done = 1",
        )
        .bind(pid)
        .fetch_one(&mut **tx)
        .await?;
        let t: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM phase_items WHERE phase_id = ?")
                .bind(pid)
                .fetch_one(&mut **tx)
                .await?;
        done += d;
        total += t;
    }
    Ok((done, total))
}

async fn latest_phase_end(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    phase_ids: &[String],
) -> AppResult<Option<String>> {
    let mut latest: Option<String> = None;
    for pid in phase_ids {
        let end: Option<String> = sqlx::query_scalar("SELECT end_date FROM phases WHERE id = ?")
            .bind(pid)
            .fetch_optional(&mut **tx)
            .await?;
        if let Some(e) = end {
            match &latest {
                Some(cur) if cur >= &e => {}
                _ => latest = Some(e),
            }
        }
    }
    Ok(latest)
}

pub async fn list_milestones(pool: &SqlitePool, project_id: &str) -> AppResult<MilestoneListResponse> {
    let rows: Vec<MilestoneRow> = sqlx::query_as(
        "SELECT id, project_id, phase_ids, title, date, done_at, done_count, total_count, \"order\" FROM milestones WHERE project_id = ? ORDER BY date ASC",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(MilestoneListResponse {
        items: rows.iter().map(milestone_dto).collect(),
    })
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMilestoneInput {
    pub title: String,
    pub date: Option<String>,
    pub done_at: Option<String>,
    #[allow(dead_code)]
    pub done_count: Option<i64>,
    #[allow(dead_code)]
    pub total_count: Option<i64>,
    pub phase_ids: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMilestoneInput {
    pub title: Option<String>,
    pub date: Option<String>,
    pub done_at: Option<Option<String>>,
    pub done_count: Option<i64>,
    pub total_count: Option<i64>,
    pub phase_ids: Option<Vec<String>>,
}

pub async fn create_milestone(
    pool: &SqlitePool,
    project_id: &str,
    data: &CreateMilestoneInput,
) -> AppResult<Milestone> {
    let max: Option<i64> = sqlx::query_scalar(
        "SELECT \"order\" FROM milestones WHERE project_id = ? ORDER BY \"order\" DESC LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;

    let mut tx = pool.begin().await?;
    let (done_count, total_count) = calc_progress(&mut tx, &data.phase_ids).await?;
    let latest_end = latest_phase_end(&mut tx, &data.phase_ids).await?;
    let date = latest_end
        .or_else(|| data.date.clone())
        .unwrap_or_else(|| crate::date::today().to_string());

    let id = gen_id("mls");
    sqlx::query(
        "INSERT INTO milestones (id, project_id, phase_ids, title, date, done_at, done_count, total_count, \"order\") VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(encode_array(&data.phase_ids))
    .bind(&data.title)
    .bind(&date)
    .bind(&data.done_at)
    .bind(done_count)
    .bind(total_count)
    .bind(max.unwrap_or(-1) + 1)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    fetch_milestone(pool, &id).await
}

async fn fetch_milestone(pool: &SqlitePool, id: &str) -> AppResult<Milestone> {
    let row: Option<MilestoneRow> = sqlx::query_as(
        "SELECT id, project_id, phase_ids, title, date, done_at, done_count, total_count, \"order\" FROM milestones WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| milestone_dto(&r))
        .ok_or_else(|| AppError::not_found("里程碑不存在"))
}

pub async fn update_milestone(
    pool: &SqlitePool,
    id: &str,
    data: &UpdateMilestoneInput,
) -> AppResult<Milestone> {
    let existing: Option<MilestoneRow> = sqlx::query_as(
        "SELECT id, project_id, phase_ids, title, date, done_at, done_count, total_count, \"order\" FROM milestones WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let existing = existing.ok_or_else(|| AppError::not_found("里程碑不存在"))?;

    let mut done_count = data.done_count;
    let mut total_count = data.total_count;
    let mut date = data.date.clone();

    if let Some(phase_ids) = &data.phase_ids {
        let mut tx = pool.begin().await?;
        let (dc, tc) = calc_progress(&mut tx, phase_ids).await?;
        let latest = latest_phase_end(&mut tx, phase_ids).await?;
        done_count = Some(dc);
        total_count = Some(tc);
        date = latest.or_else(|| data.date.clone().or(Some(existing.date.clone())));
        tx.commit().await?;
    }

    sqlx::query(
        "UPDATE milestones SET title = ?, date = ?, done_at = ?, phase_ids = ?, done_count = ?, total_count = ? WHERE id = ?",
    )
    .bind(data.title.as_deref().unwrap_or(&existing.title))
    .bind(date.unwrap_or(existing.date))
    .bind(match &data.done_at {
        Some(v) => v.clone(),
        None => existing.done_at.clone(),
    })
    .bind(data.phase_ids.as_ref().map(|v| encode_array(v)).unwrap_or_else(|| encode_array(&decode_array(&existing.phase_ids))))
    .bind(done_count.or(existing.done_count))
    .bind(total_count.or(existing.total_count))
    .bind(id)
    .execute(pool)
    .await?;

    fetch_milestone(pool, id).await
}

pub async fn delete_milestone(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM milestones WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("里程碑不存在"));
    }
    sqlx::query("DELETE FROM milestones WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
