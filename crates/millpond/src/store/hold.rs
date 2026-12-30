//! A command reads and writes a drive's store through `millpond host`,
//! which leads it, and opens none ([`Led`]). Where none answers for the
//! drive, the command holds the store only while it reads or writes it: it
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
use weir_resident::ledger_head::HeadAt;
use weir_resident::store::{DriveId, OpenError, OpenStore, STORES};
use weir_resident::sync::Attached;
use weir_resident::tasks::Tasks;

use super::led::{Committed, Led};
use super::open::{self, store_id, Stores};
use super::read::{self, Read};
use super::synced::{self, Synced};
use super::write::{self, Formed};
use crate::events::Event;

/// How long an opening waits for another process to let the store go.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a read from the store's source waits for the host's copy to
/// catch up with its object, for its connection and its first pull.
pub const PULL_WAIT: Duration = Duration::from_secs(30);

/// How long an opening waits between its tries of a held store.
pub(super) const AGAIN: Duration = Duration::from_millis(250);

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
    hold_named(state, drive, attached, spoken, None, tasks, stop).await
}

/// Opens the drive's store as [`hold`] does, its sync telling the cloud the
/// host's `name` where one is given.
async fn hold_named(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    name: Option<&str>,
    tasks: &TaskTracker,
    stop: &CancellationToken,
) -> Result<OpenStore, String> {
    let until = Instant::now() + WAIT;
    loop {
        let opened = open::open_named(
            state,
            drive,
            attached.clone(),
            spoken,
            name,
            tasks,
            stop.child_token(),
        );
        match opened.await {
            Ok(store) => return Ok(store),
            Err(OpenError::Held(_)) if Instant::now() < until => {
                tokio::time::sleep(AGAIN).await;
            }
            Err(OpenError::Held(_)) => return Err(still_held(drive)),
            Err(error) => return Err(open::told(error.to_string(), &open::folder(state, drive))),
        }
    }
}

/// The refusal of a store that another process held for all of [`WAIT`].
fn still_held(drive: &DriveId) -> String {
    format!(
        "the store {} is held by another process, which still held it after {} seconds",
        store_id(drive),
        WAIT.as_secs()
    )
}

impl Stores {
    /// Opens `drive`'s store of this host as [`hold`] does, for `millpond
    /// host` to lead: its end runs on `tasks`, at their stop or its shut,
    /// and its sync tells the cloud the host's `name` where one is given. A
    /// command that opens the store alone gives none, since it is gone again
    /// at once.
    pub async fn lead(
        &self,
        drive: &DriveId,
        name: Option<&str>,
        tasks: &Tasks,
    ) -> Result<OpenStore, String> {
        hold_named(
            &self.state,
            drive,
            self.accounts.attached(drive),
            self.spoken(),
            name,
            tasks.tracker(),
            tasks.token(),
        )
        .await
    }

    /// Reaches `drive`'s store of this host, for the synchronous code of a
    /// command: through `millpond host` where it leads the store, and
    /// otherwise opened alone as [`hold`] opens it, asking the resident
    /// again at each try, since it may be the one that opens the store. The
    /// store is let go when the [`Held`] is shut or dropped.
    pub fn hold(&self, drive: &DriveId) -> Result<Held<'_>, String> {
        let by = self.block_on(self.reach(drive))?;
        Ok(Held { stores: self, by })
    }

    async fn reach(&self, drive: &DriveId) -> Result<By, String> {
        let until = Instant::now() + WAIT;
        loop {
            if let Some(led) = Led::reach(&self.state, &store_id(drive)).await? {
                return Ok(By::Host(led));
            }
            let opened = open::open(
                &self.state,
                drive,
                self.accounts.attached(drive),
                self.spoken(),
                self.tasks(),
                self.stop().child_token(),
            );
            match opened.await {
                Ok(store) => return Ok(By::Alone(store)),
                Err(OpenError::Held(_)) if Instant::now() < until => {
                    tokio::time::sleep(AGAIN).await;
                }
                Err(OpenError::Held(_)) => return Err(still_held(drive)),
                Err(error) => {
                    let folder = open::folder(&self.state, drive);
                    return Err(open::told(error.to_string(), &folder));
                }
            }
        }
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
        let read = held.caught_up(self.pull_wait()).and_then(|()| held.read());
        held.shut();
        read
    }
}

/// How a command reaches a drive's store.
enum By {
    /// It opened the store alone.
    Alone(OpenStore),
    /// `millpond host` leads it.
    Host(Led),
}

/// A drive's store as a command's read or write reaches it, each call of
/// it blocking on the stores' runtime. It lets the store go when it is shut
/// or dropped, so the store is held no longer than the command's act.
pub struct Held<'a> {
    stores: &'a Stores,
    by: By,
}

impl Held<'_> {
    /// The store's id, `millpond_<drive>`.
    pub fn id(&self) -> &str {
        match &self.by {
            By::Alone(store) => store.id(),
            By::Host(led) => led.id(),
        }
    }

    /// Each event of the host's copy, in the store's order: its sequence,
    /// its name and its arguments.
    pub fn acts(&self) -> Result<Vec<(u64, String, serde_json::Value)>, String> {
        match &self.by {
            By::Alone(store) => open::acts(store),
            By::Host(led) => Ok(self.stores.block_on(led.rows())?.acts),
        }
    }

    /// The store's head: the number of the events that its source holds, and
    /// the root of its hash tree over them.
    pub fn head(&self) -> Result<HeadAt, String> {
        match &self.by {
            By::Alone(store) => store.head().map_err(|why| why.to_string()),
            By::Host(led) => self.stores.block_on(led.head()),
        }
    }

    /// The events under the store's head, in its order, as the store's hash
    /// tree reads them. No event that waits on the host's copy is among them.
    pub fn history(&self) -> Result<Vec<weir_tree::Event>, String> {
        match &self.by {
            By::Alone(store) => store.history().map_err(|why| why.to_string()),
            By::Host(led) => self.stores.block_on(led.history()),
        }
    }

    /// The inbox and the settings at the head of the host's copy.
    pub fn read(&self) -> Result<Read, String> {
        match &self.by {
            By::Alone(store) => read::read(store),
            By::Host(led) => {
                let rows = self.stores.block_on(led.rows())?;
                let mut read = read::lay(&rows.acts)?;
                read.offers = rows.offers;
                read.last = rows.last;
                Ok(read)
            }
        }
    }

    /// Writes one act, as [`write::write`] forms, checks, commits and
    /// waits on it. Through `millpond host` the event is committed only
    /// where the store's last event is still the one read, so `form` runs
    /// again on the new head where another write came first, for up to
    /// [`WAIT`].
    pub fn write<T>(
        &self,
        host: &str,
        at: &str,
        mut form: impl FnMut(&Read) -> Result<(Option<Formed>, T), String>,
    ) -> Result<T, String> {
        let led = match &self.by {
            By::Alone(store) => {
                return self.stores.block_on(write::write(store, host, at, form));
            }
            By::Host(led) => led,
        };
        let until = std::time::Instant::now() + WAIT;
        loop {
            let head = self.read()?;
            let (event, answer) = write::formed(&head, host, at, &mut form)?;
            let Some(event) = event else {
                return Ok(answer);
            };
            write::lands(&event, || self.acts())?;
            let events = write::inputs(&[event])?;
            let committed = self.stores.block_on(led.commit(events, Some(head.last)))?;
            if committed == Committed::Written {
                self.settle();
                return Ok(answer);
            }
            if std::time::Instant::now() >= until {
                return Err(format!(
                    "the store {} took another write before each try of this one, for {} seconds",
                    led.id(),
                    WAIT.as_secs()
                ));
            }
        }
    }

    /// Commits `event` alone, all or none, whatever came before it, and
    /// waits on it as a write does.
    pub fn commit(&self, event: Event) -> Result<(), String> {
        self.commits(vec![event], None).map(|_| ())
    }

    /// Commits `events` in one commit, all or none, as
    /// [`write::commit_all`] does, and waits on them as a write does.
    /// Through `millpond host` they are committed only where the store's
    /// last event is still that of `head`, from which they were formed.
    pub fn commit_all(&self, events: Vec<Event>, head: u64) -> Result<Committed, String> {
        self.commits(events, Some(head))
    }

    fn commits(&self, events: Vec<Event>, last: Option<u64>) -> Result<Committed, String> {
        let committed = match &self.by {
            By::Alone(store) => self
                .stores
                .block_on(write::commit_all(store, events))
                .map(|()| Committed::Written),
            By::Host(led) => self
                .stores
                .block_on(led.commit(write::inputs(&events)?, last)),
        }?;
        if committed == Committed::Written {
            self.settle();
        }
        Ok(committed)
    }

    /// Waits as [`write::settle`] waits, for every event of the host's
    /// copy. A resident that ends meanwhile keeps the events and pushes them
    /// when it starts again, so the wait then ends and fails nothing.
    pub fn settle(&self) {
        match &self.by {
            By::Alone(store) => self.stores.block_on(write::settle(store)),
            By::Host(led) => {
                let _ = self.stores.block_on(led.settle());
            }
        }
    }

    /// Waits at most `within` for the host's copy to catch up with its
    /// object, or says in weir's words why it has not.
    pub fn caught_up(&self, within: Duration) -> Result<(), String> {
        match &self.by {
            By::Alone(store) => self
                .stores
                .block_on(store.caught_up(within))
                .map(|_| ())
                .map_err(|behind| open::told(behind.to_string(), store.folder())),
            By::Host(led) => self
                .stores
                .block_on(led.caught_up(within))
                .map_err(|behind| {
                    let stores = self.stores.state.join(STORES);
                    open::told(behind, &stores.join(led.id()))
                }),
        }
    }

    /// The store's sync now, read with no call to the network.
    pub fn sync(&self) -> Result<Synced, String> {
        match &self.by {
            By::Alone(store) => Ok(Synced::of(store)),
            By::Host(led) => self.stores.block_on(led.sync()),
        }
    }

    /// The name of each host that the cloud shows connected to the store, as
    /// [`synced::connected_hosts`] asks it for at most `within`.
    pub fn connected_hosts(&self, within: Duration) -> Result<Vec<String>, String> {
        match &self.by {
            By::Alone(store) => self.stores.block_on(synced::connected_hosts(store, within)),
            By::Host(led) => self.stores.block_on(led.connected_hosts(within)),
        }
    }

    /// Lets the store go, so the next opening finds it free.
    pub fn shut(self) {
        drop(self);
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        if let By::Alone(store) = &self.by {
            // The shut lets the store's own lock go even where LiveStore's
            // is still held, so the next opening is free whatever it
            // answers.
            let _ = self.stores.block_on(store.shut());
        }
    }
}

#[cfg(test)]
mod tests {
    use livestore_schema::Schema;
    use serde::{Deserialize, Serialize};
    use weir_capture::Key;
    use weir_instance::{Checker, Refused, Version};
    use weir_resident::kit::{self, Setup};
    use weir_resident::store::{Build, Opening};

    use super::*;
    use crate::store::drive::local;
    use crate::store::fixture;

    /// A take as an earlier millpond wrote it, under a name that no event has
    /// now.
    #[derive(livestore_schema::Event, Deserialize, Serialize, Clone, Debug)]
    #[event(name = "v5.CaptureTaken")]
    struct OlderTake {
        key: String,
    }

    /// A landing as an earlier millpond wrote it, under a name that stands,
    /// with the item in place of the window.
    #[derive(livestore_schema::Event, Deserialize, Serialize, Clone, Debug)]
    #[event(name = "v1.SendLanded")]
    struct OlderLanding {
        item: String,
    }

    fn takes_any(name: &str) -> Result<Checker, Refused> {
        const ANY: &str = r#"{"type": "object"}"#;
        let versions = [
            Version {
                number: 1,
                shared: None,
                files: &[("SendLanded", ANY)],
            },
            Version {
                number: 5,
                shared: None,
                files: &[("CaptureTaken", ANY)],
            },
        ];
        weir_instance::checker(&versions, name)
    }

    /// Writes the store of `drive` that an earlier millpond leaves in `state`,
    /// with `event` alone.
    async fn left_by_an_earlier_millpond<E>(state: &Path, drive: &DriveId, tasks: &Tasks, event: E)
    where
        E: livestore_schema::Event,
    {
        let opening = Opening::new(
            &open::folders(state),
            open::STORE,
            drive.as_str(),
            Schema::builder().materialize::<E, _>(|_, _| Ok(Vec::new())),
            Spoken {
                names: &["v1.SendLanded", "v5.CaptureTaken"],
                checker: takes_any,
                makers: &[],
            },
            Build::new("0123456789ab", "an earlier build"),
        );
        let store =
            weir_resident::store::open(opening, tasks.tracker(), tasks.token().child_token())
                .await
                .unwrap();
        store.commit(vec![event.into()]).await.unwrap();
        store.shut().await.unwrap();
    }

    /// The store that an earlier millpond left with `older`, the event `name`,
    /// is refused in one sentence that says what to do, keeps its log, and
    /// starts over empty once its folder is moved.
    fn an_older_store_says_how_to_start_over<E>(older: E, name: &'static str)
    where
        E: livestore_schema::Event,
    {
        kit::run(Setup::default(), |kit| async move {
            let (state, drive) = (kit.state(), local());
            left_by_an_earlier_millpond(state, &drive, kit.tasks(), older).await;
            let folder = open::folder(state, &drive);
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let opened = || hold(state, &drive, None, open::spoken(), tasks, stop);

            for _ in 0..2 {
                let Err(why) = opened().await else {
                    panic!("a store with an older {name} opened");
                };
                assert_eq!(
                    why,
                    format!(
                        "the store at {} holds `{name}` in a form that this millpond does not \
                         read: where an earlier millpond wrote it, start over with an empty inbox \
                         by moving that folder to another place, which keeps it as your copy, or, \
                         where the cloud keeps the drive, by making a new drive; where a newer one \
                         wrote it, update millpond",
                        folder.display()
                    )
                );
            }

            std::fs::rename(&folder, state.join("kept")).unwrap();
            let store = opened().await.unwrap();
            assert!(open::acts(&store).unwrap().is_empty());
        });
    }

    /// An event of no name that this build knows never reads as an empty
    /// inbox (drive-store, "A store that an earlier millpond left").
    #[test]
    fn a_store_with_an_event_of_an_older_name_says_how_to_start_over() {
        let key = fixture::KEY.to_string();
        an_older_store_says_how_to_start_over(OlderTake { key }, "v5.CaptureTaken");
    }

    /// An event of a name that stands, in an older form (drive-store, "An
    /// older form under a name that stands").
    #[test]
    fn a_store_with_an_event_of_an_older_form_says_how_to_start_over() {
        let item = fixture::ITEM.to_string();
        an_older_store_says_how_to_start_over(OlderLanding { item }, "v1.SendLanded");
    }

    /// A store that fails for another reason keeps that reason's words.
    #[test]
    fn a_store_that_fails_otherwise_is_told_as_it_was() {
        let folder = Path::new("/state/stores/millpond_local");
        for why in [
            "another leader holds the store",
            "the head of its session's tables could not be read",
        ] {
            assert_eq!(open::told(why.into(), folder), why);
        }
    }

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
                async {
                    let second =
                        hold(kit.state(), &drive, None, open::spoken(), tasks, stop).await?;
                    let taken = fixture::taken("boom", "0.40.0", None);
                    fixture::take(&second, "vega", &taken).await;
                    let taken_at = Instant::now();
                    second.shut().await.unwrap();
                    Ok::<_, String>(taken_at)
                },
            );
            shut.unwrap();
            let taken_at = second.unwrap();
            let waited = taken_at - began;
            assert!(waited >= Duration::from_secs(5), "{waited:?}");
            assert!(waited < WAIT, "{waited:?}");
            let store = hold(kit.state(), &drive, None, open::spoken(), tasks, stop)
                .await
                .unwrap();
            let read = read::read(&store).unwrap();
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
}
