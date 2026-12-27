//! A command holds the drive's store only while it reads or writes it: it
//! opens the store for one read or one write and shuts it after, so no
//! adapter, flume or sluice runs while millpond holds it
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it). An
//! opening that finds the store held by another process tries again for
//! up to 30 seconds, weir's limit for a try
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). A
//! command that acts on what other hosts and the cloud wrote, a tick or a
//! run of an adapter, first waits in an opening for the copy to catch up
//! with its object
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).

use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::check::Spoken;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::sync::Attached;

use weir_resident::health::SyncHealth;
use weir_resident::sync::Backend;

use super::open::{self, store_id, Stores};
use super::read::{self, Read};
use super::write::{self, Formed};
use crate::events::Event;

/// How long an opening waits for another process to let the store go.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a read from the store's source waits for the host's copy to
/// catch up with its object, for its connection and its first pull.
pub const PULL_WAIT: Duration = Duration::from_secs(30);

/// How long an opening waits between its tries of a held store.
const AGAIN: Duration = Duration::from_millis(250);

/// Opens the drive's store as [`open::open`] does, trying again while
/// another process holds it, for up to [`WAIT`]; then refuses naming the
/// store and that another process holds it.
pub async fn hold(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    tasks: &TaskTracker,
    stop: &CancellationToken,
) -> Result<OpenStore, String> {
    let until = Instant::now() + WAIT;
    loop {
        let opened = open::open(
            state,
            drive,
            attached.clone(),
            spoken,
            tasks,
            stop.child_token(),
        );
        match opened.await {
            Ok(store) => return Ok(store),
            Err(OpenError::Held(_)) if Instant::now() < until => {
                tokio::time::sleep(AGAIN).await;
            }
            Err(OpenError::Held(_)) => {
                return Err(format!(
                    "the store {} is held by another process, which still held it after {} seconds",
                    store_id(drive),
                    WAIT.as_secs()
                ))
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Holds the drive's store for `act` alone: opens it as [`hold`] does,
/// gives it to `act`, and shuts it once `act` has answered, whatever its
/// answer, so the store is free again when this returns.
pub async fn holding<T>(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    tasks: &TaskTracker,
    stop: &CancellationToken,
    act: impl AsyncFnOnce(&OpenStore) -> Result<T, String>,
) -> Result<T, String> {
    let store = hold(state, drive, attached, spoken, tasks, stop).await?;
    let answer = act(&store).await;
    // The shut lets the store's own lock go even where LiveStore's is still
    // held, so the next opening is free whatever it answers.
    let _ = store.shut().await;
    answer
}

impl Stores {
    /// Holds `drive`'s store of this host for `act` alone ([`holding`]),
    /// attached where an account names the drive.
    pub async fn holding<T>(
        &self,
        drive: &DriveId,
        act: impl AsyncFnOnce(&OpenStore) -> Result<T, String>,
    ) -> Result<T, String> {
        holding(
            &self.state,
            drive,
            self.accounts.attached(drive),
            self.spoken(),
            self.tasks(),
            self.stop(),
            act,
        )
        .await
    }

    /// Holds `drive`'s store of this host, as [`hold`] opens it, for the
    /// synchronous code of a command: the store is shut when the [`Held`]
    /// is shut or dropped.
    pub fn hold(&self, drive: &DriveId) -> Result<Held<'_>, String> {
        let store = self.block_on(hold(
            &self.state,
            drive,
            self.accounts.attached(drive),
            self.spoken(),
            self.tasks(),
            self.stop(),
        ))?;
        Ok(Held {
            stores: self,
            store: Some(store),
        })
    }

    /// The inbox and the settings at the head of `drive`'s store, the
    /// store held for the read alone.
    pub fn read(&self, drive: &DriveId) -> Result<Read, String> {
        let held = self.hold(drive)?;
        let read = held.read();
        held.shut();
        read
    }

    /// The inbox and the settings of `drive` as [`Stores::read`] gives
    /// them, read from the store's source: only once the host's copy holds
    /// every event that its object held when the sync connected. Where it
    /// does not within [`PULL_WAIT`], the read is refused in weir's words,
    /// which name why, and never answered as if the object held nothing. A
    /// store with no backend is its own source, and waits for nothing
    /// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub fn read_from_source(&self, drive: &DriveId) -> Result<Read, String> {
        let held = self.hold(drive)?;
        let read = self
            .block_on(held.store().caught_up(self.pull_wait()))
            .map_err(|behind| behind.to_string())
            .and_then(|_| held.read());
        held.shut();
        read
    }
}

/// A drive's store held for a command's read or write, each call of it
/// blocking on the stores' runtime. It shuts the store when it is shut or
/// dropped, so the store is held no longer than the command's act.
pub struct Held<'a> {
    stores: &'a Stores,
    store: Option<OpenStore>,
}

impl Held<'_> {
    fn store(&self) -> &OpenStore {
        self.store
            .as_ref()
            .expect("a held store is open until it is shut")
    }

    /// The store's id, `millpond_<drive>`.
    pub fn id(&self) -> &str {
        self.store().id()
    }

    /// Each event of the host's copy, in the store's order: its sequence,
    /// its name and its arguments.
    pub fn acts(&self) -> Result<Vec<(u64, String, serde_json::Value)>, String> {
        open::acts(self.store())
    }

    /// The inbox and the settings at the head of the host's copy.
    pub fn read(&self) -> Result<Read, String> {
        read::read(self.store())
    }

    /// Writes one act, as [`write::write`] forms, checks, commits and
    /// waits on it.
    pub fn write<T>(
        &self,
        host: &str,
        at: &str,
        form: impl FnOnce(&Read) -> Result<(Option<Formed>, T), String>,
    ) -> Result<T, String> {
        self.stores
            .block_on(write::write(self.store(), host, at, form))
    }

    /// Commits `event` alone, all or none, and waits on it as a write
    /// does.
    pub fn commit(&self, event: Event) -> Result<(), String> {
        self.stores.block_on(async {
            write::commit(self.store(), event).await?;
            write::settle(self.store()).await;
            Ok(())
        })
    }

    /// Commits `events` in one commit, all or none, as
    /// [`write::commit_all`] does, and waits on them as a write does.
    pub fn commit_all(&self, events: Vec<Event>) -> Result<(), String> {
        self.stores.block_on(async {
            write::commit_all(self.store(), events).await?;
            write::settle(self.store()).await;
            Ok(())
        })
    }

    /// Waits as [`write::settle`] waits, for every event of the host's
    /// copy.
    pub fn settle(&self) {
        self.stores.block_on(write::settle(self.store()));
    }

    /// The store's backend, which does not change while it is open.
    pub fn backend(&self) -> &Backend {
        self.store().backend()
    }

    /// The store's sync now, read with no call to the network.
    pub fn health(&self) -> SyncHealth {
        self.store().health()
    }

    /// Shuts the store, so the next opening finds it free.
    pub fn shut(mut self) {
        self.end();
    }

    fn end(&mut self) {
        if let Some(store) = self.store.take() {
            // The shut lets the store's own lock go even where LiveStore's
            // is still held, so the next opening is free whatever it
            // answers.
            let _ = self.stores.block_on(store.shut());
        }
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use weir_capture::Key;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::store::drive::local;
    use crate::store::fixture;

    #[test]
    fn a_second_opening_waits_and_opens_once_the_first_shuts() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let first = hold(kit.state(), &local(), None, open::spoken(), tasks, stop)
                .await
                .unwrap();
            let began = Instant::now();
            let drive = local();
            let (shut, second) = tokio::join!(
                async {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    first.shut().await
                },
                hold(kit.state(), &drive, None, open::spoken(), tasks, stop),
            );
            shut.unwrap();
            let second = second.unwrap();
            let waited = began.elapsed();
            assert!(waited >= Duration::from_secs(5), "{waited:?}");
            assert!(waited < WAIT, "{waited:?}");
            assert_eq!(second.id(), "millpond_local");
        });
    }

    #[test]
    fn a_second_take_lands_once_the_first_shuts_and_the_inbox_holds_both() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let drive = local();
            let first = hold(kit.state(), &drive, None, open::spoken(), tasks, stop)
                .await
                .unwrap();
            fixture::take(&first, "deneb", &fixture::taken("sluice", "0.97.0", None)).await;
            let began = Instant::now();
            let (shut, second) = tokio::join!(
                async {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    first.shut().await
                },
                holding(
                    kit.state(),
                    &drive,
                    None,
                    open::spoken(),
                    tasks,
                    stop,
                    async |store| {
                        let taken = fixture::taken("boom", "0.40.0", None);
                        fixture::take(store, "vega", &taken).await;
                        Ok(Instant::now())
                    }
                ),
            );
            shut.unwrap();
            let taken_at = second.unwrap();
            let waited = taken_at - began;
            assert!(waited >= Duration::from_secs(5), "{waited:?}");
            assert!(waited < WAIT, "{waited:?}");
            let read = holding(
                kit.state(),
                &drive,
                None,
                open::spoken(),
                tasks,
                stop,
                async |store| read::read(store),
            )
            .await
            .unwrap();
            for key in [fixture::KEY, "release/github/boomdrivedev/boom/0.40.0"] {
                assert!(read.inbox.holds(&Key::parse(key).unwrap()), "{key}");
            }
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
        });
    }

    #[test]
    fn a_store_held_past_the_wait_is_refused_naming_it() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let _first = hold(kit.state(), &local(), None, open::spoken(), tasks, stop)
                .await
                .unwrap();
            let began = Instant::now();
            let refused = hold(kit.state(), &local(), None, open::spoken(), tasks, stop)
                .await
                .expect_err("the second opening was let in");
            assert!(began.elapsed() >= WAIT, "{:?}", began.elapsed());
            assert!(refused.contains("millpond_local"), "{refused}");
            assert!(refused.contains("another process"), "{refused}");
        });
    }

    #[test]
    fn holding_shuts_the_store_after_its_act() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let id = holding(
                kit.state(),
                &local(),
                None,
                open::spoken(),
                tasks,
                stop,
                async |store| Ok(store.id().to_string()),
            )
            .await
            .unwrap();
            assert_eq!(id, "millpond_local");
            let began = Instant::now();
            let again = hold(kit.state(), &local(), None, open::spoken(), tasks, stop)
                .await
                .unwrap();
            assert_eq!(began.elapsed(), Duration::ZERO, "the store was still held");
            again.shut().await.unwrap();
        });
    }
}
