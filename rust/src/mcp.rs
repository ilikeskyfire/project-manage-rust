//! MCP 服务器：把核心项目管理能力暴露为 AI Agent 可调用的工具。
//! 同时支持 stdio（`devhub-rust mcp`）与 Streamable HTTP（挂载到 `/mcp`）两种传输。

use serde::Deserialize;
use sqlx::SqlitePool;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::service::RequestContext;
use rmcp::{tool, tool_handler, tool_router, RoleServer, ServerHandler};
use schemars::JsonSchema;

use crate::services::{member, org, overview, project, search, task};

#[derive(Clone)]
pub struct McpServer {
    pool: SqlitePool,
    default_user_id: String,
}

impl McpServer {
    pub fn new(pool: SqlitePool, default_user_id: String) -> Self {
        Self {
            pool,
            default_user_id,
        }
    }

    /// 解析当前操作用户：优先取 HTTP 请求头 `x-user-id`，否则回落到默认用户（stdio 模式）。
    fn resolve_user(&self, ctx: &RequestContext<RoleServer>) -> String {
        if let Some(parts) = ctx.extensions.get::<axum::http::request::Parts>() {
            if let Some(uid) = parts
                .headers
                .get("x-user-id")
                .and_then(|v| v.to_str().ok())
            {
                let uid = uid.trim();
                if !uid.is_empty() {
                    return uid.to_string();
                }
            }
        }
        self.default_user_id.clone()
    }

    async fn org_id(&self, user_id: &str) -> String {
        sqlx::query_scalar("SELECT organization_id FROM org_members WHERE user_id = ?")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten()
            .unwrap_or_default()
    }
}

fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

fn err(e: impl std::fmt::Display) -> String {
    format!("{{\"error\":\"{e}\"}}")
}

// ============ 工具入参 ============

#[derive(Deserialize, JsonSchema)]
struct ProjectIdReq {
    project_id: String,
}

#[derive(Deserialize, JsonSchema)]
struct SearchReq {
    project_id: String,
    query: String,
}

#[derive(Deserialize, JsonSchema)]
struct CreateProjectReq {
    name: String,
    #[serde(default)]
    tagline: String,
    #[serde(default)]
    description: String,
    #[serde(default = "default_cover")]
    cover: String,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    stacks: Vec<String>,
    #[serde(default)]
    platforms: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
struct CreateTaskReq {
    project_id: String,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default = "default_priority")]
    priority: String,
}

fn default_cover() -> String {
    "gradient-1".to_string()
}

fn default_priority() -> String {
    "medium".to_string()
}

// ============ 工具实现 ============

#[tool_router]
impl McpServer {
    /// 列出当前用户所在组织的全部项目
    #[tool(description = "列出当前组织下的所有项目（含任务进度统计）")]
    async fn list_projects(&self, ctx: RequestContext<RoleServer>) -> String {
        let user_id = self.resolve_user(&ctx);
        match project::list_projects(&self.pool, &user_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 获取单个项目详情
    #[tool(description = "根据项目 id 获取项目详情")]
    async fn get_project(
        &self,
        Parameters(req): Parameters<ProjectIdReq>,
    ) -> String {
        match project::get_project(&self.pool, &req.project_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 创建项目
    #[tool(description = "在当前组织下创建一个新项目")]
    async fn create_project(
        &self,
        ctx: RequestContext<RoleServer>,
        Parameters(req): Parameters<CreateProjectReq>,
    ) -> String {
        let user_id = self.resolve_user(&ctx);
        let input = project::CreateProjectInput {
            name: req.name,
            tagline: req.tagline,
            description: req.description,
            logo: None,
            cover: req.cover,
            types: req.types,
            stacks: req.stacks,
            platforms: req.platforms,
        };
        match project::create_project(&self.pool, &input, &user_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 列出项目任务
    #[tool(description = "列出指定项目下的所有任务")]
    async fn list_tasks(&self, Parameters(req): Parameters<ProjectIdReq>) -> String {
        match task::list_tasks(&self.pool, &req.project_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 创建任务
    #[tool(description = "在指定项目下创建一个新任务")]
    async fn create_task(&self, Parameters(req): Parameters<CreateTaskReq>) -> String {
        let input = task::CreateTaskInput {
            title: req.title,
            description: req.description,
            status_id: None,
            priority: req.priority,
            labels: Vec::new(),
            due_date: None,
            assignee_id: None,
            subtasks: Vec::new(),
        };
        match task::create_task(&self.pool, &req.project_id, &input).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 列出项目成员
    #[tool(description = "列出指定项目的成员及其角色")]
    async fn list_members(&self, Parameters(req): Parameters<ProjectIdReq>) -> String {
        match member::list_members(&self.pool, &req.project_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 项目概览
    #[tool(description = "获取项目的概览统计（任务/缺陷/阶段/最近动态等）")]
    async fn project_overview(&self, Parameters(req): Parameters<ProjectIdReq>) -> String {
        match overview::get_overview(&self.pool, &req.project_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 项目内搜索
    #[tool(description = "在指定项目内按关键词搜索（任务/文档/缺陷/里程碑等）")]
    async fn search(&self, Parameters(req): Parameters<SearchReq>) -> String {
        match search::search_project(&self.pool, &req.project_id, &req.query).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 列出组织成员
    #[tool(description = "列出当前组织下的成员及其岗位")]
    async fn list_org_members(&self, ctx: RequestContext<RoleServer>) -> String {
        let user_id = self.resolve_user(&ctx);
        let org_id = self.org_id(&user_id).await;
        match org::list_members(&self.pool, &org_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }

    /// 列出组织岗位
    #[tool(description = "列出当前组织下的所有岗位")]
    async fn list_org_positions(&self, ctx: RequestContext<RoleServer>) -> String {
        let user_id = self.resolve_user(&ctx);
        let org_id = self.org_id(&user_id).await;
        match org::list_positions(&self.pool, &org_id).await {
            Ok(resp) => json(&resp),
            Err(e) => err(e),
        }
    }
}

#[tool_handler(
    name = "devhub",
    version = "0.2.0",
    instructions = "DevHub 研发项目管理 MCP：可用 AI Agent 进行项目管理（查询/创建项目与任务、查看成员、概览与搜索）。"
)]
impl ServerHandler for McpServer {}
