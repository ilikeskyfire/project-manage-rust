use axum::{
    extract::Multipart,
    http::StatusCode,
    response::IntoResponse,
    Json, Router,
};
use serde::Serialize;

use crate::error::AppError;
use crate::state::AppState;

pub fn uploads_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("uploads")
}

pub fn router() -> Router<AppState> {
    Router::new().route("/api/uploads", axum::routing::post(upload))
}

#[derive(Serialize)]
struct UploadResponse {
    url: String,
}

fn ext_for(content_type: &str) -> Option<&'static str> {
    match content_type {
        "image/png" => Some(".png"),
        "image/jpeg" => Some(".jpg"),
        "image/webp" => Some(".webp"),
        "image/gif" => Some(".gif"),
        _ => None,
    }
}

async fn upload(mut multipart: Multipart) -> Result<impl IntoResponse, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request("上传失败"))?
    {
        if field.name() != Some("file") {
            continue;
        }

        let content_type = field
            .content_type()
            .map(|s| s.to_string())
            .unwrap_or_default();
        let ext = ext_for(&content_type)
            .ok_or_else(|| AppError::bad_request("仅支持 png/jpg/webp/gif 图片"))?;

        let bytes = field
            .bytes()
            .await
            .map_err(|_| AppError::bad_request("上传失败"))?;

        if bytes.len() > 5 * 1024 * 1024 {
            return Err(AppError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "PAYLOAD_TOO_LARGE",
                "文件超过 5MB 限制",
            ));
        }

        let dir = uploads_dir();
        std::fs::create_dir_all(&dir)?;
        let name = format!("{}{}", random_hex(8), ext);
        std::fs::write(dir.join(&name), &bytes)?;

        return Ok((StatusCode::CREATED, Json(UploadResponse { url: format!("/uploads/{name}") })));
    }

    Err(AppError::bad_request("未上传文件"))
}

fn random_hex(bytes_len: usize) -> String {
    use rand::RngCore;
    let mut buf = vec![0u8; bytes_len];
    rand::thread_rng().fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}
