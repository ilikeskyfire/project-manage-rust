mod auth;
mod date;
mod db;
mod error;
mod id;
mod json;
mod models;
mod perms;
mod routes;
mod seed;
mod services;
mod state;
mod static_files;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use crate::state::AppState;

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

    let state = AppState { pool };

    let app = Router::new()
        .route("/api/health", get(|| async { "ok" }))
        .merge(routes::router())
        .nest_service("/uploads", ServeDir::new(routes::upload::uploads_dir()))
        .layer(CorsLayer::permissive())
        .fallback(static_files::static_handler)
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(20000);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://localhost:{}", addr.port());
    axum::serve(listener, app).await?;

    Ok(())
}
