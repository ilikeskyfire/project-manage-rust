use axum::Router;

use crate::state::AppState;

mod ai;
mod bug;
mod dev;
mod devlog;
mod doc;
mod me;
mod member;
mod notification;
mod org;
mod projects;
mod roadmap;
mod tasks;
mod time;
pub mod upload;
mod version;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(me::router())
        .merge(projects::router())
        .merge(tasks::router())
        .merge(roadmap::router())
        .merge(doc::router())
        .merge(time::router())
        .merge(bug::router())
        .merge(member::router())
        .merge(org::router())
        .merge(notification::router())
        .merge(devlog::router())
        .merge(version::router())
        .merge(ai::router())
        .merge(upload::router())
        .merge(dev::router())
}
