/// 权限点（操作级），与 TS 版 lib/permissions.ts 保持一致
pub mod perm {
    pub const PROJECT_VIEW: &str = "project.view";
    pub const PROJECT_MANAGE: &str = "project.manage";
    pub const MEMBER_MANAGE: &str = "member.manage";
    pub const PHASE_MANAGE: &str = "phase.manage";
    pub const MILESTONE_MANAGE: &str = "milestone.manage";
    pub const TASK_MANAGE: &str = "task.manage";
    pub const BUG_CREATE: &str = "bug.create";
    pub const BUG_VERIFY: &str = "bug.verify";
    pub const DOC_MANAGE: &str = "doc.manage";
    pub const DEVLOG_MANAGE: &str = "devlog.manage";
    pub const TIME_MANAGE: &str = "time.manage";
    pub const VERSION_MANAGE: &str = "version.manage";
}

const ALL: [&str; 12] = [
    perm::PROJECT_VIEW,
    perm::PROJECT_MANAGE,
    perm::MEMBER_MANAGE,
    perm::PHASE_MANAGE,
    perm::MILESTONE_MANAGE,
    perm::TASK_MANAGE,
    perm::BUG_CREATE,
    perm::BUG_VERIFY,
    perm::DOC_MANAGE,
    perm::DEVLOG_MANAGE,
    perm::TIME_MANAGE,
    perm::VERSION_MANAGE,
];

fn role_permissions(role: &str) -> &'static [&'static str] {
    match role {
        "admin" => &ALL,
        "developer" => &[
            perm::PROJECT_VIEW,
            perm::TASK_MANAGE,
            perm::BUG_CREATE,
            perm::DOC_MANAGE,
            perm::DEVLOG_MANAGE,
            perm::TIME_MANAGE,
        ],
        "tester" => &[
            perm::PROJECT_VIEW,
            perm::TASK_MANAGE,
            perm::BUG_CREATE,
            perm::BUG_VERIFY,
            perm::DOC_MANAGE,
            perm::DEVLOG_MANAGE,
            perm::TIME_MANAGE,
        ],
        "product" => &[
            perm::PROJECT_VIEW,
            perm::PHASE_MANAGE,
            perm::MILESTONE_MANAGE,
            perm::TASK_MANAGE,
            perm::BUG_CREATE,
            perm::DOC_MANAGE,
            perm::DEVLOG_MANAGE,
            perm::TIME_MANAGE,
        ],
        _ => &[],
    }
}

pub fn has_permission(role: Option<&str>, permission: &str) -> bool {
    match role {
        Some(r) => role_permissions(r).contains(&permission),
        None => false,
    }
}

/// 岗位 → 加入项目时的默认角色
pub fn job_default_role(job_title: &str) -> &'static str {
    match job_title {
        "项目经理" => "admin",
        "开发人员" => "developer",
        "测试人员" => "tester",
        "产品经理" => "product",
        _ => "developer",
    }
}

/// 默认岗位集合（与演示数据一致）
pub const DEFAULT_POSITIONS: [&str; 4] = ["项目经理", "开发人员", "测试人员", "产品经理"];

/// 该岗位是否具备组织管理权限（岗位维度；组织 owner 另行判定）
pub fn position_can_manage_org(position_name: &str) -> bool {
    position_name == "项目经理"
}
