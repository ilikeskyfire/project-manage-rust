use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::id::gen_id;
use crate::models::{
    MyOrganization, OrgMember, OrgMemberListResponse, OrgPosition, OrgPositionListResponse,
    Organization,
};
use crate::perms::position_can_manage_org;

/// 校验当前用户是否为组织管理员（owner 或「项目经理」岗位）
pub async fn ensure_org_admin(pool: &SqlitePool, org_id: &str, user_id: &str) -> AppResult<()> {
    let owner: Option<String> =
        sqlx::query_scalar("SELECT owner_id FROM organizations WHERE id = ?")
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    let owner = owner.ok_or_else(|| AppError::not_found("组织不存在"))?;
    if owner == user_id {
        return Ok(());
    }

    let position_name: Option<String> = sqlx::query_scalar(
        "SELECT p.name FROM org_members m JOIN org_positions p ON p.id = m.position_id WHERE m.organization_id = ? AND m.user_id = ?",
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    if position_name.as_deref().map(position_can_manage_org).unwrap_or(false) {
        return Ok(());
    }
    Err(AppError::forbidden("没有组织管理权限"))
}

/// 校验当前用户属于指定组织
pub async fn ensure_org_member(pool: &SqlitePool, org_id: &str, user_id: &str) -> AppResult<()> {
    let m: Option<String> = sqlx::query_scalar(
        "SELECT id FROM org_members WHERE organization_id = ? AND user_id = ?",
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    if m.is_none() {
        return Err(AppError::forbidden("无权访问该组织"));
    }
    Ok(())
}

/// 当前用户所属组织与岗位
pub async fn get_my_organization(
    pool: &SqlitePool,
    user_id: &str,
) -> AppResult<MyOrganization> {
    let row: Option<(String, String, String, String, String, String, i64)> = sqlx::query_as(
        "SELECT o.id, o.name, o.owner_id, p.id, p.organization_id, p.name, p.\"order\" \
         FROM org_members m \
         JOIN organizations o ON o.id = m.organization_id \
         JOIN org_positions p ON p.id = m.position_id \
         WHERE m.user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let (oid, oname, owner_id, pid, p_org_id, pname, porder) =
        row.ok_or_else(|| AppError::not_found("当前用户尚未加入任何组织"))?;

    Ok(MyOrganization {
        organization: Organization {
            id: oid,
            name: oname,
            owner_id,
        },
        position: OrgPosition {
            id: pid,
            organization_id: p_org_id,
            name: pname,
            order: porder,
        },
    })
}

pub async fn list_positions(pool: &SqlitePool, org_id: &str) -> AppResult<OrgPositionListResponse> {
    let items: Vec<OrgPosition> = sqlx::query_as(
        "SELECT id, organization_id, name, \"order\" FROM org_positions WHERE organization_id = ? ORDER BY \"order\" ASC",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await?;
    Ok(OrgPositionListResponse { items })
}

pub async fn create_position(
    pool: &SqlitePool,
    org_id: &str,
    name: &str,
) -> AppResult<OrgPosition> {
    let exists: Option<String> = sqlx::query_scalar(
        "SELECT id FROM org_positions WHERE organization_id = ? AND name = ?",
    )
    .bind(org_id)
    .bind(name)
    .fetch_optional(pool)
    .await?;
    if exists.is_some() {
        return Err(AppError::conflict("该岗位已存在"));
    }

    let order: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(\"order\"), 0) + 1 FROM org_positions WHERE organization_id = ?",
    )
    .bind(org_id)
    .fetch_one(pool)
    .await?;

    let id = gen_id("pos");
    sqlx::query(
        "INSERT INTO org_positions (id, organization_id, name, \"order\") VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(org_id)
    .bind(name)
    .bind(order)
    .execute(pool)
    .await?;

    Ok(OrgPosition {
        id,
        organization_id: org_id.to_string(),
        name: name.to_string(),
        order,
    })
}

pub async fn delete_position(
    pool: &SqlitePool,
    org_id: &str,
    position_id: &str,
) -> AppResult<()> {
    let in_use: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM org_members WHERE organization_id = ? AND position_id = ?",
    )
    .bind(org_id)
    .bind(position_id)
    .fetch_one(pool)
    .await?;
    if in_use > 0 {
        return Err(AppError::bad_request("该岗位下仍有成员，无法删除"));
    }

    sqlx::query("DELETE FROM org_positions WHERE id = ? AND organization_id = ?")
        .bind(position_id)
        .bind(org_id)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct OrgMemberRow {
    id: String,
    user_id: String,
    position_id: String,
    position_name: String,
    name: String,
    job_title: String,
    email: String,
    avatar_color: String,
}

fn to_member_dto(m: &OrgMemberRow) -> OrgMember {
    OrgMember {
        id: m.id.clone(),
        user_id: m.user_id.clone(),
        position_id: m.position_id.clone(),
        position_name: m.position_name.clone(),
        name: m.name.clone(),
        job_title: m.job_title.clone(),
        email: m.email.clone(),
        avatar_color: m.avatar_color.clone(),
    }
}

pub async fn list_members(pool: &SqlitePool, org_id: &str) -> AppResult<OrgMemberListResponse> {
    let rows: Vec<OrgMemberRow> = sqlx::query_as(
        "SELECT m.id, m.user_id, m.position_id, p.name AS position_name, u.name, u.job_title, u.email, u.avatar_color \
         FROM org_members m \
         JOIN users u ON u.id = m.user_id \
         JOIN org_positions p ON p.id = m.position_id \
         WHERE m.organization_id = ? \
         ORDER BY p.\"order\" ASC, u.name ASC",
    )
    .bind(org_id)
    .fetch_all(pool)
    .await?;
    Ok(OrgMemberListResponse {
        items: rows.iter().map(to_member_dto).collect(),
    })
}

pub async fn add_member(
    pool: &SqlitePool,
    org_id: &str,
    user_id: &str,
    position_id: &str,
) -> AppResult<OrgMember> {
    let user_exists: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    if user_exists.is_none() {
        return Err(AppError::not_found("用户不存在"));
    }

    let position_exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM org_positions WHERE id = ? AND organization_id = ?")
            .bind(position_id)
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    if position_exists.is_none() {
        return Err(AppError::not_found("岗位不存在"));
    }

    let already: Option<String> = sqlx::query_scalar(
        "SELECT id FROM org_members WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    if already.is_some() {
        return Err(AppError::conflict("该用户已加入某个组织"));
    }

    let id = gen_id("om");
    sqlx::query(
        "INSERT INTO org_members (id, organization_id, user_id, position_id) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(org_id)
    .bind(user_id)
    .bind(position_id)
    .execute(pool)
    .await?;

    fetch_member(pool, &id).await
}

pub async fn update_member_position(
    pool: &SqlitePool,
    org_id: &str,
    member_id: &str,
    position_id: &str,
) -> AppResult<OrgMember> {
    let position_exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM org_positions WHERE id = ? AND organization_id = ?")
            .bind(position_id)
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    if position_exists.is_none() {
        return Err(AppError::not_found("岗位不存在"));
    }

    let owner: Option<String> =
        sqlx::query_scalar("SELECT owner_id FROM organizations WHERE id = ?")
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    if let Some(owner_id) = owner {
        let member_user: Option<String> =
            sqlx::query_scalar("SELECT user_id FROM org_members WHERE id = ?")
                .bind(member_id)
                .fetch_optional(pool)
                .await?;
        if member_user.as_deref() == Some(owner_id.as_str()) {
            return Err(AppError::bad_request("不能调整组织创建者的岗位"));
        }
    }

    sqlx::query("UPDATE org_members SET position_id = ? WHERE id = ? AND organization_id = ?")
        .bind(position_id)
        .bind(member_id)
        .bind(org_id)
        .execute(pool)
        .await?;

    fetch_member(pool, member_id).await
}

pub async fn remove_member(pool: &SqlitePool, org_id: &str, member_id: &str) -> AppResult<()> {
    let owner: Option<String> =
        sqlx::query_scalar("SELECT owner_id FROM organizations WHERE id = ?")
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    let member_user: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM org_members WHERE id = ? AND organization_id = ?")
            .bind(member_id)
            .bind(org_id)
            .fetch_optional(pool)
            .await?;
    let member_user = member_user.ok_or_else(|| AppError::not_found("成员不存在"))?;
    if owner.as_deref() == Some(member_user.as_str()) {
        return Err(AppError::bad_request("不能移除组织创建者"));
    }

    sqlx::query("DELETE FROM org_members WHERE id = ? AND organization_id = ?")
        .bind(member_id)
        .bind(org_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn fetch_member(pool: &SqlitePool, id: &str) -> AppResult<OrgMember> {
    let row: Option<OrgMemberRow> = sqlx::query_as(
        "SELECT m.id, m.user_id, m.position_id, p.name AS position_name, u.name, u.job_title, u.email, u.avatar_color \
         FROM org_members m \
         JOIN users u ON u.id = m.user_id \
         JOIN org_positions p ON p.id = m.position_id \
         WHERE m.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| to_member_dto(&r))
        .ok_or_else(|| AppError::not_found("成员不存在"))
}
