use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::str::FromStr;

/// 默认演示用户（与 TS 版 test/fixtures/user.json 一致）
const DEFAULT_USERS: [(&str, &str, &str, &str, &str); 4] = [
    ("usr_1", "林深", "项目经理", "linshen@devhub.local", "#E4552B"),
    ("usr_2", "陈默", "开发人员", "chenmo@devhub.local", "#5B8DEF"),
    ("usr_3", "苏晴", "测试人员", "suqing@devhub.local", "#4FAE7C"),
    ("usr_4", "周源", "产品经理", "zhouyuan@devhub.local", "#E8A33D"),
];

pub async fn connect_db() -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:devhub.db".to_string());

    // create_if_missing 默认关闭，必须显式打开，否则文件不存在时报 code 14
    let options = SqliteConnectOptions::from_str(&url)?.create_if_missing(true);

    // 文件数据库需确保父目录存在（内存库的 filename 无父目录，跳过）
    if let Some(parent) = options.get_filename().parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    // 外键约束
    sqlx::query("PRAGMA foreign_keys = ON").execute(&pool).await?;

    Ok(pool)
}

pub async fn seed_users(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if count == 0 {
        for (id, name, job_title, email, avatar_color) in DEFAULT_USERS {
            sqlx::query(
                "INSERT INTO users (id, name, job_title, email, avatar_color) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(id)
            .bind(name)
            .bind(job_title)
            .bind(email)
            .bind(avatar_color)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}
