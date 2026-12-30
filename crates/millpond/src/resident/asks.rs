//! The asks that `millpond host` answers for its own commands, beside the
//! three that weir answers on the same socket ([`crate::store::led`]).

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use serde_json::Value;
use weir_resident::serve::wire::Code;
use weir_resident::serve::{Answering, Asks, Caller, Writer};
use weir_resident::store::OpenStore;

use crate::store::led::{refusal, Ask, Line};
use crate::store::synced::{self, Synced};
use crate::store::{open, write};

/// The stores that the resident leads, by id. It keeps none open.
#[derive(Clone, Default)]
pub struct Leads(Arc<Mutex<HashMap<String, Weak<OpenStore>>>>);

impl Leads {
    fn stores(&self) -> MutexGuard<'_, HashMap<String, Weak<OpenStore>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Leads `store`, in the place of one of its id.
    pub fn lead(&self, store: &Arc<OpenStore>) {
        self.stores()
            .insert(store.id().to_string(), Arc::downgrade(store));
    }

    /// Leads the store `id` no more.
    pub fn leave(&self, id: &str) {
        self.stores().remove(id);
    }

    /// The store `id`, while the resident leads it.
    pub fn led(&self, id: &str) -> Option<Arc<OpenStore>> {
        self.stores()
            .get(id)
            .and_then(Weak::upgrade)
            // The tables go at the shut.
            .filter(|store| store.tables().is_some())
    }
}

impl Asks for Leads {
    fn answer<'a>(&'a self, ask: &'a Value, _: &'a Caller, mut lines: Writer<'a>) -> Answering<'a> {
        Box::pin(async move {
            let ask: Ask = match serde_json::from_value(ask.clone()) {
                Ok(ask) => ask,
                Err(_) => {
                    let why = "the line is no ask that millpond host answers".to_string();
                    let refused = refusal(Code::Unread, why, None);
                    return lines.write(&Line::Refused(refused)).await;
                }
            };
            let Some(store) = self.led(ask.store()) else {
                let why = format!("millpond host does not lead the store {}", ask.store());
                let refused = refusal(Code::Unserved, why, Some(ask.store()));
                return lines.write(&Line::Refused(refused)).await;
            };
            answered(&ask, &store, &mut lines).await
        })
    }
}

async fn answered(ask: &Ask, store: &Arc<OpenStore>, lines: &mut Writer<'_>) -> io::Result<()> {
    let line = match ask {
        Ask::Read { .. } => {
            let read = store.clone();
            let rows = tokio::task::spawn_blocking(move || {
                Ok::<_, String>((open::acts(&read)?, open::offers(&read)?))
            });
            match rows.await.map_err(io::Error::other)? {
                Ok((acts, offers)) => {
                    for (seq, name, args) in acts {
                        lines.write(&Line::Act(seq, name, args)).await?;
                    }
                    for offer in offers {
                        lines.write(&Line::Offer(offer)).await?;
                    }
                    Line::Read {}
                }
                Err(why) => Line::Refused(refusal(Code::Unreadable, why, Some(store.id()))),
            }
        }
        Ask::Sync { .. } => Line::Sync(Synced::of(store)),
        Ask::CaughtUp { within_ms, .. } => {
            match store.caught_up(Duration::from_millis(*within_ms)).await {
                Ok(_) => Line::CaughtUp {},
                Err(behind) => Line::Behind(behind.to_string()),
            }
        }
        Ask::Settle { .. } => {
            write::settle(store).await;
            Line::Settled {}
        }
        Ask::Head { .. } => {
            let read = store.clone();
            let head = tokio::task::spawn_blocking(move || read.head());
            match head.await.map_err(io::Error::other)? {
                Ok(head) => Line::Head(head.size, head.root),
                Err(why) => {
                    let why = why.to_string();
                    Line::Refused(refusal(Code::Unreadable, why, Some(store.id())))
                }
            }
        }
        Ask::Connected { within_ms, .. } => {
            match synced::connected_hosts(store, Duration::from_millis(*within_ms)).await {
                Ok(hosts) => Line::Connected(hosts),
                Err(why) => Line::Unsaid(why),
            }
        }
    };
    lines.write(&line).await
}
