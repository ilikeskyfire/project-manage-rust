use sqlx::SqlitePool;

use crate::error::AppResult;
use crate::models::{SearchGroup, SearchItem, SearchResponse};

pub async fn search_project(pool: &SqlitePool, project_id: &str, q: &str) -> AppResult<SearchResponse> {
    let like = format!("%{q}%");

    async fn query(
        pool: &SqlitePool,
        project_id: &str,
        like: &str,
        table: &str,
    ) -> AppResult<Vec<SearchItem>> {
        let sql = format!("SELECT id, title FROM {table} WHERE project_id = ? AND title LIKE ? LIMIT 5");
        let rows: Vec<(String, String)> = sqlx::query_as(&sql)
            .bind(project_id)
            .bind(like)
            .fetch_all(pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|(id, title)| SearchItem { id, title })
            .collect())
    }

    let tasks = query(pool, project_id, &like, "tasks").await?;
    let docs = query(pool, project_id, &like, "docs").await?;
    let bugs = query(pool, project_id, &like, "bugs").await?;
    let devlogs = query(pool, project_id, &like, "devlogs").await?;

    let mut groups = Vec::new();
    for (t, label, path, items) in [
        ("task", "任务", "tasks", tasks),
        ("doc", "文档", "docs", docs),
        ("bug", "Bug", "bugs", bugs),
        ("devlog", "日志", "devlogs", devlogs),
    ] {
        if !items.is_empty() {
            groups.push(SearchGroup {
                group_type: t.to_string(),
                label: label.to_string(),
                path: path.to_string(),
                items,
            });
        }
    }

    Ok(SearchResponse { groups })
}
