use sqlx::SqlitePool;

use crate::date::now_iso;
use crate::error::AppResult;
use crate::id::gen_id;
use crate::models::{Notification, NotificationListResponse};

pub async fn create_notification(
    pool: &SqlitePool,
    user_id: &str,
    actor_id: Option<&str>,
    r#type: &str,
    title: &str,
    content: &str,
    link: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO notifications (id, user_id, actor_id, type, title, content, link, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(gen_id("ntf"))
    .bind(user_id)
    .bind(actor_id)
    .bind(r#type)
    .bind(title)
    .bind(content)
    .bind(link)
    .bind(now_iso())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_notifications(
    pool: &SqlitePool,
    user_id: &str,
) -> AppResult<NotificationListResponse> {
    let items: Vec<Notification> = sqlx::query_as(
        "SELECT id, user_id, actor_id, type, title, content, link, read_at, created_at FROM notifications WHERE user_id = ? ORDER BY created_at DESC LIMIT 50",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let unread: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND read_at IS NULL")
            .bind(user_id)
            .fetch_one(pool)
            .await?;

    Ok(NotificationListResponse {
        items,
        unread_count: unread,
    })
}

pub async fn mark_read(pool: &SqlitePool, id: &str, user_id: &str) -> AppResult<()> {
    sqlx::query("UPDATE notifications SET read_at = ? WHERE id = ? AND user_id = ?")
        .bind(now_iso())
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn mark_all_read(pool: &SqlitePool, user_id: &str) -> AppResult<()> {
    sqlx::query("UPDATE notifications SET read_at = ? WHERE user_id = ? AND read_at IS NULL")
        .bind(now_iso())
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
