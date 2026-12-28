//! How a drive's store syncs now, as plain data: read of an open store, or
//! sent by `millpond host`, which leads the store, to a command that asks.
//! Its JSON is what `millpond status` gives as `sync`.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_resident::health::SyncHealth;
use weir_resident::hosts::HostsError;
use weir_resident::store::OpenStore;
use weir_resident::sync::Backend;

/// A store's sync: no backend alone, or its backend with the sync's state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Synced {
    /// The cloud's origin, none where the store has no backend.
    pub backend: Option<String>,
    #[serde(flatten)]
    pub cloud: Option<Cloud>,
}

/// The state of a sync with the cloud.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cloud {
    /// The host or the principal that the store syncs as.
    #[serde(rename = "as")]
    pub principal: Option<String>,
    pub connected: bool,
    /// How many events of the host's copy the cloud has not taken yet.
    pub waiting: usize,
    pub last_error: Option<Failure>,
    pub token_refusal: Option<String>,
    pub push_refusal: Option<PushRefused>,
}

/// The sync's last failure and its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub words: String,
    pub at: String,
}

/// The cloud's refusal of a push: the event, why, and since when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushRefused {
    pub event: String,
    pub reason: String,
    pub since: String,
}

impl Synced {
    /// The sync of a store with no backend.
    pub const NO_BACKEND: Synced = Synced {
        backend: None,
        cloud: None,
    };

    /// The sync of `store` now, read with no call to the network.
    pub fn of(store: &OpenStore) -> Synced {
        Synced::new(store.backend(), &store.health())
    }

    /// The sync that `backend` and `health` say.
    pub fn new(backend: &Backend, health: &SyncHealth) -> Synced {
        let SyncHealth::Cloud(sync) = health else {
            return Synced::NO_BACKEND;
        };
        let (origin, principal) = match backend {
            Backend::Cloud { origin, host } => (Some(origin.to_string()), Some(host.clone())),
            Backend::Given { origin, principal } => {
                (Some(origin.to_string()), Some(principal.clone()))
            }
            Backend::None => (None, None),
        };
        let time = |at: &OffsetDateTime| at.format(&Rfc3339).unwrap_or_default();
        Synced {
            backend: origin,
            cloud: Some(Cloud {
                principal,
                connected: sync.connected,
                waiting: sync.waiting,
                last_error: sync.last_error.as_ref().map(|failure| Failure {
                    words: failure.words.clone(),
                    at: time(&failure.at),
                }),
                token_refusal: sync.token_refusal.clone(),
                push_refusal: sync.push_refusal.as_ref().map(|refusal| PushRefused {
                    event: refusal.event.clone(),
                    reason: refusal.reason.clone(),
                    since: time(&refusal.since),
                }),
            }),
        }
    }

    /// How many events of the host's copy the cloud has not taken yet.
    pub fn waiting(&self) -> usize {
        self.cloud.as_ref().map_or(0, |cloud| cloud.waiting)
    }

    /// The cloud's refusal of the copy's push, where one stands.
    pub fn push_refusal(&self) -> Option<&PushRefused> {
        self.cloud.as_ref()?.push_refusal.as_ref()
    }
}

/// The name of each host that the cloud shows connected to `store`, asked of
/// the cloud for at most `within`, or why the cloud did not say. No cloud
/// shows a host connected to a store that has none.
pub async fn connected_hosts(store: &OpenStore, within: Duration) -> Result<Vec<String>, String> {
    match store.connected_hosts(within).await {
        Ok(connected) => Ok(connected
            .hosts
            .into_iter()
            .map(|at| at.facts.host)
            .collect()),
        Err(HostsError::NoBackend { .. }) => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}
