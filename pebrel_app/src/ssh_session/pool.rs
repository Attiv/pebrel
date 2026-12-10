//! Cache authenticated transports which are available for additional SSH channels.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use tokio::sync::Mutex;

use super::{AcquiredSession, RemoteForwardOwners, RemoteForwardRoutes, SharedSession};

pub(super) struct PooledSession {
    pub(super) session: SharedSession,
    pub(super) destination: String,
    pub(super) remote_forward_routes: RemoteForwardRoutes,
    pub(super) remote_forward_owners: RemoteForwardOwners,
    pub(super) id: u64,
}

impl PooledSession {
    pub(super) fn new(
        session: SharedSession,
        destination: String,
        remote_forward_routes: RemoteForwardRoutes,
        remote_forward_owners: RemoteForwardOwners,
    ) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            session,
            destination,
            remote_forward_routes,
            remote_forward_owners,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
        }
    }

    fn acquire(&self, key: &str) -> AcquiredSession {
        AcquiredSession {
            key: key.to_owned(),
            session: self.session.clone(),
            remote_forward_routes: self.remote_forward_routes.clone(),
            remote_forward_owners: self.remote_forward_owners.clone(),
            reused: true,
            jump_sessions: Vec::new(),
        }
    }
}

pub(super) fn connection_pool() -> &'static Mutex<HashMap<String, PooledSession>> {
    static POOL: OnceLock<Mutex<HashMap<String, PooledSession>>> = OnceLock::new();
    POOL.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) async fn cached(key: &str) -> Option<AcquiredSession> {
    let mut pool = connection_pool().lock().await;
    let entry = pool.get(key)?;
    if entry.session.is_closed() {
        pool.remove(key);
        return None;
    }
    log::info!("复用已认证 SSH 连接: {key}");
    Some(entry.acquire(key))
}

/// Return the live owner if another connection published the route first.
pub(super) async fn publish(fresh: &AcquiredSession, destination: &str) -> Option<AcquiredSession> {
    let mut pool = connection_pool().lock().await;
    if let Some(entry) = pool.get(&fresh.key).filter(|entry| !entry.session.is_closed()) {
        return Some(entry.acquire(&fresh.key));
    }
    pool.insert(
        fresh.key.clone(),
        PooledSession::new(
            fresh.session.clone(),
            destination.to_owned(),
            fresh.remote_forward_routes.clone(),
            fresh.remote_forward_owners.clone(),
        ),
    );
    None
}

pub(super) async fn evict_pooled_session(key: &str, session: &SharedSession) -> bool {
    let mut pool = connection_pool().lock().await;
    let matches = pool.get(key).is_some_and(|pooled| Arc::ptr_eq(&pooled.session, session));
    if matches {
        pool.remove(key);
    }
    matches
}
