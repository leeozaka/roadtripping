use axum::{
    body::Bytes,
    http::header,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use moka::sync::Cache;
use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum ViewKey {
    Demo(i64),
    Workspace { id: i64, person: i32, revision: i64 },
}

#[derive(Clone)]
struct CachedView {
    body: Bytes,
    next_stop: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct ViewCache(Cache<ViewKey, CachedView>);

impl ViewCache {
    pub fn new() -> Self {
        Self(
            Cache::builder()
                .max_capacity(8 * 1024 * 1024)
                .weigher(|_: &ViewKey, view: &CachedView| {
                    view.body.len().try_into().unwrap_or(u32::MAX)
                })
                .time_to_live(Duration::from_secs(15))
                .build(),
        )
    }

    pub fn get(&self, key: ViewKey, now: DateTime<Utc>) -> Option<Response> {
        let entry = self.0.get(&key)?;
        if entry.next_stop.is_some_and(|start| start < now) {
            self.0.invalidate(&key);
            return None;
        }
        Some(response(entry.body))
    }

    pub fn insert(&self, key: ViewKey, view: Value, next_stop: Option<DateTime<Utc>>) -> Response {
        let body = Bytes::from(view.to_string());
        self.0.insert(
            key,
            CachedView {
                body: body.clone(),
                next_stop,
            },
        );
        response(body)
    }
}

fn response(body: Bytes) -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;
    use serde_json::json;

    #[test]
    fn cached_views_are_scoped_to_member_revision_and_next_stop_time() {
        let cache = ViewCache::new();
        let now = Utc::now();
        let key = |person, revision| ViewKey::Workspace {
            id: 1,
            person,
            revision,
        };
        cache.insert(key(0, 1), json!({"move_default": "shift"}), Some(now));
        assert!(cache.get(key(0, 1), now).is_some());
        assert!(cache.get(key(1, 1), now).is_none());
        assert!(cache.get(key(0, 2), now).is_none());
        assert!(cache.get(ViewKey::Demo(1), now).is_none());
        assert!(
            cache
                .get(key(0, 1), now + TimeDelta::milliseconds(1))
                .is_none()
        );
    }
}
