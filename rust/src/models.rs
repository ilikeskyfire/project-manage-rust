use serde::Serialize;

// ============ 用户 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub name: String,
    pub job_title: String,
    pub email: String,
    pub avatar_color: String,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UserSummary {
    pub id: String,
    pub name: String,
    pub job_title: String,
    pub avatar_color: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListResponse {
    pub items: Vec<UserSummary>,
}

// ============ 组织 / 岗位 / 组织成员 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub owner_id: String,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrgPosition {
    pub id: String,
    pub organization_id: String,
    pub name: String,
    pub order: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgMember {
    pub id: String,
    pub user_id: String,
    pub position_id: String,
    pub position_name: String,
    pub name: String,
    pub job_title: String,
    pub email: String,
    pub avatar_color: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgPositionListResponse {
    pub items: Vec<OrgPosition>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrgMemberListResponse {
    pub items: Vec<OrgMember>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyOrganization {
    pub organization: Organization,
    pub position: OrgPosition,
}

// ============ 项目 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub logo: Option<String>,
    pub cover: String,
    pub types: Vec<String>,
    pub stacks: Vec<String>,
    pub platforms: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_task_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub project_count: i64,
    pub open_task_count: i64,
    pub doc_count: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListResponse {
    pub items: Vec<Project>,
    pub summary: ProjectSummary,
}

// ============ 任务状态 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TaskStatus {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub color: String,
    pub order: i64,
    pub is_done: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusListResponse {
    pub items: Vec<TaskStatus>,
}

// ============ 任务 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubTask {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub order: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub project_id: String,
    pub status_id: String,
    pub title: String,
    pub description: String,
    pub priority: String,
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub assignee_id: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub subtasks: Vec<SubTask>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskListResponse {
    pub items: Vec<Task>,
}

// ============ 成员 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMember {
    pub id: String,
    pub project_id: String,
    pub user_id: String,
    pub role: String,
    pub name: String,
    pub job_title: String,
    pub avatar_color: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberListResponse {
    pub items: Vec<ProjectMember>,
}

// ============ 概览 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewProject {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub types: Vec<String>,
    pub stacks: Vec<String>,
    pub platforms: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewCurrentPhase {
    pub id: String,
    pub name: String,
    pub goal_question: String,
    pub start_date: String,
    pub end_date: String,
    pub days_left: i64,
    pub items_done: i64,
    pub items_total: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewStats {
    pub open_tasks: i64,
    pub week_done: i64,
    pub open_bugs: i64,
    pub week_hours: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningTask {
    pub id: String,
    pub title: String,
    pub due_date: Option<String>,
    pub labels: Vec<String>,
    pub status_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingBug {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub version: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentActivity {
    pub id: String,
    #[serde(rename = "type")]
    pub activity_type: String,
    pub title: String,
    pub at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueSoonTask {
    pub id: String,
    pub title: String,
    pub due_date: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LatestDevlog {
    pub id: String,
    pub title: String,
    pub date: String,
    pub excerpt: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub project: OverviewProject,
    pub current_phase: Option<OverviewCurrentPhase>,
    pub stats: OverviewStats,
    pub running_tasks: Vec<RunningTask>,
    pub pending_bugs: Vec<PendingBug>,
    pub recent_activities: Vec<RecentActivity>,
    pub due_soon: Vec<DueSoonTask>,
    pub latest_devlog: Option<LatestDevlog>,
}

// ============ 阶段 / 里程碑 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseItem {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub order: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Phase {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub goal_question: String,
    pub start_date: String,
    pub end_date: String,
    pub order: i64,
    pub items: Vec<PhaseItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseListResponse {
    pub items: Vec<Phase>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub id: String,
    pub project_id: String,
    pub phase_ids: Vec<String>,
    pub title: String,
    pub date: String,
    pub done_at: Option<String>,
    pub done_count: Option<i64>,
    pub total_count: Option<i64>,
    pub order: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MilestoneListResponse {
    pub items: Vec<Milestone>,
}

// ============ 文档 / 工时 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocListResponse {
    pub items: Vec<Doc>,
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntry {
    pub id: String,
    pub project_id: String,
    pub task_id: Option<String>,
    pub date: String,
    pub hours: f64,
    pub note: String,
    pub created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntryListResponse {
    pub items: Vec<TimeEntry>,
}

// ============ Bug ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Bug {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub version: String,
    pub severity: String,
    pub status: String,
    pub created_at: String,
    pub resolved_at: Option<String>,
    pub task_id: Option<String>,
    pub assignee_id: Option<String>,
    pub reporter_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BugListResponse {
    pub items: Vec<Bug>,
}

// ============ 开发日志 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevLog {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub date: String,
    pub link: String,
    pub cover: Option<String>,
    pub content: String,
    pub related_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevLogListResponse {
    pub items: Vec<DevLog>,
}

// ============ 版本 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub release_date: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionListResponse {
    pub items: Vec<Version>,
}

// ============ 通知 ============

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: String,
    pub user_id: String,
    pub actor_id: Option<String>,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub notification_type: String,
    pub title: String,
    pub content: String,
    pub link: String,
    pub read_at: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationListResponse {
    pub items: Vec<Notification>,
    pub unread_count: i64,
}

// ============ 搜索 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchItem {
    pub id: String,
    pub title: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchGroup {
    #[serde(rename = "type")]
    pub group_type: String,
    pub label: String,
    pub path: String,
    pub items: Vec<SearchItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub groups: Vec<SearchGroup>,
}
