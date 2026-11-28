use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use sqlx::SqlitePool;
use std::convert::Infallible;

use crate::error::{AppError, AppResult};
use crate::perms::has_permission;
use crate::state::AppState;

/// 从请求头解析当前模拟用户；缺省回落到第一个演示用户（管理员）
#[derive(Clone, Debug)]
pub struct CurrentUser(pub String);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &AppState) -> Result<Self, Infallible> {
        let id = parts
            .headers
            .get("x-user-id")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "usr_1".to_string());
        Ok(CurrentUser(id))
    }
}

/// 校验当前用户在指定项目内的操作权限（先同组织，再角色），无权限返回 403
pub async fn check_permission(
    pool: &SqlitePool,
    user_id: &str,
    project_id: &str,
    permission: &str,
) -> AppResult<()> {
    // 组织隔离：项目必须属于当前用户所在组织
    let in_org: Option<String> = sqlx::query_scalar(
        "SELECT p.id FROM projects p JOIN org_members m ON m.organization_id = p.organization_id WHERE p.id = ? AND m.user_id = ?",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    if in_org.is_none() {
        return Err(AppError::forbidden("无权访问该项目"));
    }

    let role: Option<String> = sqlx::query_scalar(
        "SELECT role FROM project_members WHERE project_id = ? AND user_id = ?",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    if !has_permission(role.as_deref(), permission) {
        return Err(AppError::forbidden("没有权限执行该操作"));
    }
    Ok(())
}

/// 依据实体 id 反查所属 project_id（对应 TS 版 resolveProject）
macro_rules! project_by {
    ($name:ident, $table:literal) => {
        pub async fn $name(pool: &SqlitePool, id: &str) -> AppResult<String> {
            let sql = format!("SELECT project_id FROM {} WHERE id = ?", $table);
            let pid: Option<String> = sqlx::query_scalar(&sql)
                .bind(id)
                .fetch_optional(pool)
                .await?;
            Ok(pid.unwrap_or_default())
        }
    };
}

project_by!(project_by_phase, "phases");
project_by!(project_by_milestone, "milestones");
project_by!(project_by_task, "tasks");
project_by!(project_by_status, "task_statuses");
project_by!(project_by_bug, "bugs");
project_by!(project_by_doc, "docs");
project_by!(project_by_time_entry, "time_entries");
project_by!(project_by_devlog, "devlogs");
project_by!(project_by_version, "versions");
