use async_stream::stream;
use futures_util::Stream;
use futures_util::StreamExt;
use serde::Serialize;

use crate::error::AppError;

#[derive(serde::Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
}

fn base_url() -> String {
    std::env::var("DEEPSEEK_BASE_URL").unwrap_or_else(|_| "https://api.deepseek.com".to_string())
}

fn model() -> String {
    std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-chat".to_string())
}

fn api_key() -> Option<String> {
    std::env::var("DEEPSEEK_API_KEY").ok().filter(|s| !s.is_empty())
}

/// 流式调用，逐段产出 delta 文本
pub fn stream_chat(messages: Vec<ChatMessage>) -> impl Stream<Item = Result<String, AppError>> {
    stream! {
        let key = match api_key() {
            Some(k) => k,
            None => {
                yield Err(AppError::internal("未配置 DEEPSEEK_API_KEY，请在环境变量中填写"));
                return;
            }
        };

        let body = ChatRequest {
            model: &model(),
            messages: &messages,
            stream: true,
        };

        let client = reqwest::Client::new();
        let res = match client
            .post(format!("{}/chat/completions", base_url()))
            .header("Authorization", format!("Bearer {key}"))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => {
                yield Err(AppError::internal("无法连接 AI 服务"));
                return;
            }
        };

        if !res.status().is_success() {
            yield Err(AppError::internal(format!("AI 调用失败（{}）", res.status().as_u16())));
            return;
        }

        let mut byte_stream = res.bytes_stream();
        let mut buffer = String::new();

        while let Some(chunk) = byte_stream.next().await {
            let chunk = match chunk {
                Ok(c) => c,
                Err(_) => {
                    yield Err(AppError::internal("AI 调用失败"));
                    return;
                }
            };
            buffer.push_str(&String::from_utf8_lossy(&chunk));

            let mut lines: Vec<String> = buffer.split('\n').map(String::from).collect();
            buffer = lines.pop().unwrap_or_default();

            for line in lines {
                let t = line.trim();
                if !t.starts_with("data:") {
                    continue;
                }
                let payload = t[5..].trim();
                if payload.is_empty() || payload == "[DONE]" {
                    continue;
                }
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(payload) {
                    if let Some(delta) = json["choices"][0]["delta"]["content"].as_str() {
                        if !delta.is_empty() {
                            yield Ok(delta.to_string());
                        }
                    }
                }
            }
        }
    }
}
