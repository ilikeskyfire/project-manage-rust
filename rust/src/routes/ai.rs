use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
    Json, Router,
};
use futures_util::{stream, Stream, StreamExt};
use std::convert::Infallible;

use crate::services::ai::{self, ChatMessage};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/ai/chat", axum::routing::post(chat))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatBody {
    messages: Vec<ChatMessage>,
}

async fn chat(
    State(_state): State<AppState>,
    Json(body): Json<ChatBody>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let s = ai::stream_chat(body.messages)
        .map(|item| match item {
            Ok(delta) => Ok(Event::default().data(serde_json::json!({ "delta": delta }).to_string())),
            Err(e) => Ok(Event::default().data(serde_json::json!({ "error": e.message }).to_string())),
        })
        .chain(stream::once(async {
            Ok(Event::default().data("[DONE]"))
        }));

    Sse::new(s).keep_alive(KeepAlive::default())
}
