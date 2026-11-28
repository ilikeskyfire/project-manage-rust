use axum::{
    body::Body,
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    Json,
};
use rust_embed::RustEmbed;

/// 前端构建产物（`npm run build -w frontend` 生成的 dist），编译进二进制
#[derive(RustEmbed)]
#[folder = "../frontend/dist"]
struct Assets;

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "map" => "application/json",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn file_response(content: rust_embed::EmbeddedFile, ct: &'static str) -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, ct)
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(content.data.into_owned()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// 静态资源 + SPA fallback：命中文件直接返回，否则回退到 index.html
pub async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');

    // 未匹配的 API 路由返回 404 JSON（与 TS 版 notFound 一致）
    if path.starts_with("api/") {
        let body = serde_json::json!({ "error": { "code": "NOT_FOUND", "message": "接口不存在" } });
        return (StatusCode::NOT_FOUND, Json(body)).into_response();
    }

    let path = if path.is_empty() { "index.html" } else { path };

    if let Some(content) = Assets::get(path) {
        return file_response(content, content_type(path));
    }

    // SPA 路由回退
    if let Some(index) = Assets::get("index.html") {
        return file_response(index, "text/html; charset=utf-8");
    }

    (StatusCode::NOT_FOUND, "Not Found").into_response()
}
