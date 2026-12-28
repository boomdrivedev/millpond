//! `millpond host`: millpond's one resident on a host, which the service
//! manager keeps running (millpond-has-a-resident-millpond-host,
//! the-service-manager-ticks-millpond). It leads millpond's store of each
//! drive that the host's `host.toml` files list, serves them on its socket
//! to millpond's own commands, looks at each as something comes and each
//! minute, and runs `millpond tick --drive <drive>` as its child where
//! something is due. A second one ends at once and says which process runs.
//! At a signal it lets each tick that runs end, for a while, and then stops
//! within the time that a service manager gives it. What it did stands in
//! the stores and the adapters' own files, so the next start goes on from
//! there.

mod asks;
mod drive;
mod log;
mod told;

use std::collections::BTreeMap;
use std::fs::{DirBuilder, File, OpenOptions, TryLockError};
use std::io::{Read as _, Seek, SeekFrom, Write as _};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::signal::unix::{signal, Signal, SignalKind};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use weir_resident::children::Children;
use weir_resident::run::{Run, Why};
use weir_resident::serve::{About, Serving};
use weir_resident::store::DriveId;
use weir_resident::tasks::{Clock, Tasks};

use crate::boom;
use crate::host::HostConfig;
use crate::store::led::{socket, PROTOCOL};
use crate::store::open::{configuration_folder, state_folder, Accounts, Stores};
use asks::Leads;
use drive::{Hosting, EVERY};
use log::Log;

/// The resident's name in its log.
const NAME: &str = "millpond host";

/// The most threads of the resident's blocking pool, and the most children
/// at one time: each drive's tick holds one of each while it runs.
pub const BLOCKING: usize = 512;

/// How long a stop waits for the ticks that run to end by themselves. With
/// [`STOP_WITHIN`] and weir's end of the runtime it stays under the 20
/// seconds that launchd gives a service to end
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
const TICKS_END_WITHIN: Duration = Duration::from_secs(8);

/// How long the stop of the resident's tasks may take: weir ends a child
/// within 7 seconds.
const STOP_WITHIN: Duration = Duration::from_secs(9);

/// Runs the resident of this host in the foreground until a signal, or says
/// why it cannot run.
pub async fn host() -> Result<(), String> {
    let state = state_folder();
    let mut signals = Signals::new()?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&state)
        .map_err(|error| format!("{}: {error}", state.display()))?;
    let _lock = lock(&state)?;
    let clock = Clock::system();
    // millpond installs no file of its version yet, so a run gives none.
    let run = Run::start(&state, NAME, "", clock, Box::new(std::io::stderr()))
        .map_err(|error| error.to_string())?;
    let tasks = Tasks::new();
    let started = start(&state, &configuration_folder(), &tasks, clock).await;
    let (why, failed) = match started {
        Err(why) => (Why::Error(why.clone()), Some(why)),
        Ok(hosting) => {
            hosting
                .log
                .line(&format!("starts, pid {}", std::process::id()));
            let quit = CancellationToken::new();
            let mut keeps = tasks.spawn(|_| hosting.keep_each(quit.clone()));
            tokio::select! {
                number = signals.next() => {
                    quit.cancel();
                    // A second signal waits for no tick.
                    tokio::select! {
                        _ = &mut keeps => {}
                        _ = signals.next() => {}
                        () = tokio::time::sleep(TICKS_END_WITHIN) => {}
                    }
                    (Why::Signal(number), None)
                }
                ended = &mut keeps => {
                    let why = match ended {
                        Ok(()) => "the drives' task ended".to_string(),
                        Err(error) => format!("the drives' task failed: {error}"),
                    };
                    (Why::Error(why.clone()), Some(why))
                }
            }
        }
    };
    let stop = run.stop(why, &tasks, STOP_WITHIN).await;
    if let Err(error) = stop.line {
        eprintln!("{NAME}: {error}");
    }
    if let Err(running) = stop.tasks {
        eprintln!("{NAME}: {running}");
    }
    failed.map_or(Ok(()), Err)
}

/// Owns the resident's children, and serves on its socket. It leads no
/// store yet.
async fn start(
    state: &Path,
    configuration: &Path,
    tasks: &Tasks,
    clock: Clock,
) -> Result<Hosting, String> {
    let program = std::env::current_exe()
        .map_err(|error| format!("the program of this process does not read: {error}"))?;
    let children = Children::own(state, tasks, BLOCKING)
        .await
        .map_err(|error| error.to_string())?;
    let machine = HostConfig::load()?.machine()?;
    let accounts = Accounts::of_resident(configuration, state, children.clone());
    let leads = Leads::default();
    let serving = Serving::new(about(), tasks).asks(leads.clone());
    serving
        .listen(&socket(state))
        .await
        .map_err(|error| error.to_string())?;
    Ok(Hosting {
        stores: Stores::at(state, accounts, Handle::current()),
        machine,
        boom: boom::program,
        serving,
        leads,
        runs: Arc::new(children),
        program,
        tasks: tasks.clone(),
        log: Arc::new(Log::new(Box::new(std::io::stderr()), clock)),
    })
}

/// What the resident says of its build in its hello.
fn about() -> About {
    About {
        version: String::new(),
        revision: env!("MILLPOND_REVISION").into(),
        build: env!("MILLPOND_BUILD").into(),
        protocol: PROTOCOL,
    }
}

/// The lock that the one resident of the state folder `state` holds while
/// it runs, with its process id in it, or the refusal that names the
/// process that holds it.
fn lock(state: &Path) -> Result<File, String> {
    let path = state.join("host.lock");
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(&path)
        .map_err(failed)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            let mut pid = String::new();
            let _ = file.read_to_string(&mut pid);
            let who = match pid.trim() {
                "" => String::new(),
                pid => format!(", pid {pid}"),
            };
            return Err(format!(
                "millpond host runs on this computer already{who}, and it keeps every drive here"
            ));
        }
        Err(TryLockError::Error(error)) => return Err(failed(error)),
    }
    file.set_len(0).map_err(failed)?;
    file.seek(SeekFrom::Start(0)).map_err(failed)?;
    write!(file, "{}", std::process::id()).map_err(failed)?;
    Ok(file)
}

/// The signals that end the resident.
struct Signals([(SignalKind, Signal); 3]);

impl Signals {
    fn new() -> Result<Signals, String> {
        let of = |kind: SignalKind| match signal(kind) {
            Ok(signal) => Ok((kind, signal)),
            Err(error) => Err(format!("a signal cannot be waited for: {error}")),
        };
        Ok(Signals([
            of(SignalKind::terminate())?,
            of(SignalKind::interrupt())?,
            of(SignalKind::hangup())?,
        ]))
    }

    /// The number of the next signal.
    async fn next(&mut self) -> i32 {
        let [(term, terms), (int, ints), (hup, hups)] = &mut self.0;
        tokio::select! {
            _ = terms.recv() => term.as_raw_value(),
            _ = ints.recv() => int.as_raw_value(),
            _ = hups.recv() => hup.as_raw_value(),
        }
    }
}

/// A drive that is kept: what ends it, and its task.
struct Keeping {
    quit: CancellationToken,
    task: JoinHandle<()>,
}

impl Hosting {
    /// Keeps each drive that the host's `host.toml` files list until `quit`,
    /// and reads the files again each minute: a drive that comes into them
    /// is kept from then on, and one that goes is let go. While one of the
    /// files does not read, no drive is let go, since it may be the one that
    /// lists it.
    pub async fn keep_each(self, quit: CancellationToken) {
        let mut kept: BTreeMap<String, Keeping> = BTreeMap::new();
        loop {
            let accounts = self.stores.accounts.clone();
            let read = self.tasks.core_caught(move |_| accounts.drives()).await;
            let mut failures = Vec::new();
            match read {
                Ok(Ok(host)) => {
                    failures.extend(host.unread.iter().map(ToString::to_string));
                    let listed: Vec<String> =
                        host.drives.into_iter().map(|drive| drive.id).collect();
                    if failures.is_empty() {
                        for (id, keeping) in &kept {
                            if !listed.contains(id) {
                                keeping.quit.cancel();
                            }
                        }
                    }
                    // One that still ends is kept again at a later minute.
                    kept.retain(|_, keeping| !keeping.task.is_finished());
                    for id in listed {
                        if kept.contains_key(&id) {
                            continue;
                        }
                        match DriveId::new(&id) {
                            Ok(drive) => {
                                let quit = quit.child_token();
                                let task =
                                    self.tasks.spawn(|_| self.clone().keep(drive, quit.clone()));
                                kept.insert(id, Keeping { quit, task });
                            }
                            Err(error) => failures.push(error.to_string()),
                        }
                    }
                }
                Ok(Err(error)) => failures.push(error.to_string()),
                Err(panicked) => failures.push(panicked.to_string()),
            }
            self.log.fails("the host.toml files", &failures);
            tokio::select! {
                biased;
                () = quit.cancelled() => break,
                () = tokio::time::sleep(EVERY) => {}
            }
        }
        for keeping in kept.into_values() {
            let _ = keeping.task.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::Value;
    use time::OffsetDateTime;
    use weir_attach::{ConnectedHost, HostFacts};
    use weir_resident::children::Run as Runs;
    use weir_resident::kit::{self, Cloud, Kit, Setup};
    use weir_resident::serve::wire::Code;
    use weir_resident::serve::{Answering, Asks, Caller, Writer};

    use super::log::tests::Kept;
    use super::*;
    use crate::events::Event;
    use crate::store::drive::local;
    use crate::store::fixture::{self, palette_offer, KEY, PALETTE};
    use crate::store::led::{refusal, Committed, Led, Line};
    use crate::store::open::tests::attach_at;
    use crate::store::open::STORE;
    use crate::store::{read, write, Scratch};
    use crate::tick::{self, PolicysHost};

    /// The resident's parts in the kit's state folder, with the host.toml
    /// files of its folder `config`, `runs` in place of its children, and
    /// `kept` as its log.
    pub(crate) fn hosting(kit: &Kit, runs: Arc<dyn Runs>, kept: Kept) -> Hosting {
        let accounts = Accounts::at(&kit.state().join("config"), kit.state());
        let leads = Leads::default();
        Hosting {
            stores: Stores::at(kit.state(), accounts, Handle::current()),
            machine: "altair".into(),
            boom: || Some(PathBuf::from("boom")),
            serving: Serving::new(about(), kit.tasks()).asks(leads.clone()),
            leads,
            runs,
            program: PathBuf::from("millpond"),
            tasks: kit.tasks().clone(),
            log: Arc::new(Log::new(Box::new(kept), kit.clock())),
        }
    }

    #[test]
    fn a_second_resident_names_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let first = lock(dir.path()).unwrap();
        let why = lock(dir.path()).expect_err("a second resident was let in");
        let pid = format!("pid {}", std::process::id());
        assert!(why.contains(&pid), "{why}");
        // Its end lets the next one in.
        drop(first);
        lock(dir.path()).unwrap();
    }

    /// A command reads and commits through the socket, and a commit whose
    /// head has moved writes nothing.
    #[test]
    fn a_command_reads_and_commits_through_the_resident() {
        kit::run(Setup::default(), |kit| async move {
            let hosting = hosting(&kit, Arc::new(kit.scripted()), Kept::default());
            hosting.serving.listen(&socket(kit.state())).await.unwrap();
            let id = "millpond_local";
            assert!(Led::reach(kit.state(), id).await.unwrap().is_none());

            let store = hosting
                .stores
                .lead(&local(), None, kit.tasks())
                .await
                .unwrap();
            let store = Arc::new(store);
            hosting.serving.store(&store);
            hosting.leads.lead(&store);
            let led = Led::reach(kit.state(), id).await.unwrap().unwrap();
            let (name, args) = palette_offer();
            let offer = Event::read(&name, args).unwrap();
            let events = write::inputs(&[offer]).unwrap();
            assert_eq!(
                led.commit(events.clone(), Some(0)).await,
                Ok(Committed::Written)
            );
            assert_eq!(led.commit(events, Some(0)).await, Ok(Committed::Moved));

            fixture::take(&store, "altair", &fixture::taken("sluice", "0.97.0", None)).await;
            let rows = led.rows().await.unwrap();
            assert_eq!(rows.last, 2);
            assert_eq!(rows.offers.len(), 1);
            assert_eq!(rows.offers[0].key, PALETTE);
            let read = read::lay(&rows.acts).unwrap();
            assert!(read.inbox.holds(&weir_capture::Key::parse(KEY).unwrap()));

            assert_eq!(led.sync().await.unwrap().backend, None);
            led.caught_up(Duration::from_secs(1)).await.unwrap();
            led.settle().await.unwrap();
            store.shut().await.unwrap();
            assert!(led.sync().await.is_err(), "a shut store answered");
        });
    }

    /// The asks of a resident of a build before the ask who is
    /// connected, which refuses the line as it does any that
    /// it does not know.
    struct Older(Leads);

    impl Asks for Older {
        fn answer<'a>(
            &'a self,
            ask: &'a Value,
            caller: &'a Caller,
            mut lines: Writer<'a>,
        ) -> Answering<'a> {
            if ask["ask"] != "connected" {
                return self.0.answer(ask, caller, lines);
            }
            Box::pin(async move {
                let why = "the line is no ask that millpond host answers".to_string();
                let refused = refusal(Code::Unread, why, None);
                lines.write(&Line::Refused(refused)).await
            })
        }
    }

    /// A command asks the resident who is connected and opens no store, and a
    /// resident of an older build, which does not know the ask, is named in
    /// words and answers each other ask (millpond-host, "Who is connected",
    /// "A program that does not know the ask").
    #[test]
    fn a_command_asks_the_resident_who_is_connected() {
        for older in [false, true] {
            let mut scratch = Scratch::new();
            let cloud = scratch.stores.block_on(Cloud::serve());
            let folder = scratch.stores.accounts.folder().to_path_buf();
            attach_at(&cloud.origin, &folder, "acc-a", &[("d1", None)], &[STORE]);
            let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
            scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
            let facts = HostFacts {
                host: "vega".into(),
                signer: None,
                signer_key_fingerprint: None,
                platforms: Vec::new(),
                free_cpu_cores: 1.0,
                free_memory_bytes: 0,
                is_draining: false,
                unpushable_repositories: Vec::new(),
            };
            cloud.say_connected(vec![ConnectedHost {
                facts,
                last_seen_at: OffsetDateTime::UNIX_EPOCH,
            }]);

            let (drive, tasks) = (DriveId::new("d1").unwrap(), Tasks::new());
            let stores = &scratch.stores;
            let store = stores.block_on(async {
                let store = Arc::new(stores.lead(&drive, None, &tasks).await.unwrap());
                let leads = Leads::default();
                leads.lead(&store);
                let serving = Serving::new(about(), &tasks);
                let serving = match older {
                    true => serving.asks(Older(leads)),
                    false => serving.asks(leads),
                };
                serving.listen(&socket(&stores.state)).await.unwrap();
                serving.store(&store);
                store
            });

            let held = stores.hold(&drive).unwrap();
            let connected = held.connected_hosts(Duration::from_secs(10));
            assert!(held.read().is_ok(), "another ask went unanswered");
            held.shut();
            let mut errors = Vec::new();
            let left = vec!["the close of the item a".to_string()];
            tick::tell(stores, &drive, &PolicysHost::Is("vega"), left, &mut errors);
            if older {
                let why = connected.unwrap_err();
                assert!(why.contains("older build"), "{why}");
                assert_eq!(errors.len(), 1, "{errors:?}");
                for word in ["the computer vega", "older build", "restart it"] {
                    assert!(errors[0].contains(word), "{errors:?}");
                }
            } else {
                assert_eq!(connected, Ok(vec!["vega".to_string()]));
                assert_eq!(errors, Vec::<String>::new());
            }
            stores.block_on(store.shut()).unwrap();
        }
    }
}
