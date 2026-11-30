mod auth;
mod date;
mod db;
mod error;
mod id;
mod json;
mod mcp;
mod models;
mod perms;
mod routes;
mod seed;
mod services;
mod state;
mod static_files;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use crate::mcp::McpServer;
use crate::state::AppState;
use rmcp::ServiceExt;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();

    let pool = db::connect_db().await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    // 首次运行填充演示数据，否则仅补齐用户
    let project_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
        .fetch_one(&pool)
        .await?;
    if project_count == 0 {
        seed::seed_database(&pool).await?;
    } else {
        db::seed_users(&pool).await?;
    }
    // 兼容旧库：确保默认组织/岗位存在并回填归属（幂等）
    seed::ensure_default_org(&pool).await?;

    // stdio MCP 子命令：`devhub-rust mcp`（可用 MCP_USER_ID 指定操作用户）
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        let user_id = std::env::var("MCP_USER_ID").unwrap_or_else(|_| "usr_1".to_string());
        let server = McpServer::new(pool, user_id);
        let (stdin, stdout) = rmcp::transport::io::stdio();
        server.serve((stdin, stdout)).await?.waiting().await?;
        return Ok(());
    }

    let state = AppState { pool: pool.clone() };

    // MCP Streamable HTTP 服务（挂载到 /mcp）
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpServer::new(pool.clone(), "usr_1".to_string())),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );

    let app = Router::new()
        .route("/api/health", get(|| async { "ok" }))
        .merge(routes::router())
        .nest_service("/uploads", ServeDir::new(routes::upload::uploads_dir()))
        .route("/mcp", axum::routing::any_service(mcp_service))
        .layer(CorsLayer::permissive())
        .fallback(static_files::static_handler)
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(20000);
    let host: String = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
