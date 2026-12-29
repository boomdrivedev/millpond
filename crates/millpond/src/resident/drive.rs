//! One drive of `millpond host`: its store led and synced, and a look at
//! what is due there ([`crate::due`]) as something comes and once each
//! minute, which runs the tick where something is, one at a time
//! (millpond-has-a-resident-millpond-host). Each drive is a task of its
//! own, so what fails or hangs in one holds no other.

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use livestore::live_queries::Decoder;
use livestore::{query_db, DbQueryDef, QueryInput};
use livestore_schema::Event as _;
use serde_json::Value;
use tokio::time::{sleep_until, Instant};
use tokio_util::sync::CancellationToken;
use weir_resident::children::{Call, Ended, Run, Stopped};
use weir_resident::health::SyncHealth;
use weir_resident::serve::Serving;
use weir_resident::store::{DriveId, OpenStore};
use weir_resident::tasks::Tasks;
use weir_resident::wait::Watch;

use super::asks::Leads;
use super::log::Log;
use super::told::told;
use crate::clock;
use crate::due::{self, Answered, Here, Look};
use crate::events::v1;
use crate::state;
use crate::store::open::{self, Stores};
use crate::store::read;
use crate::store::synced::Synced;

/// How long after one look the next comes, where no event brings it sooner.
pub const EVERY: Duration = Duration::from_secs(60);

/// How long a tick may run before the resident ends it.
pub const TICK_WITHIN: Duration = Duration::from_secs(600);

/// How often the resident reads whether the cloud has ordered a batch, while
/// one waits. It reads its own memory alone.
const ORDERED: Duration = Duration::from_secs(1);

/// The events that bring a look at once: a trigger that the cloud writes, such as
/// that of a send of Boom's, a member's words, and a batch that stands. A
/// tick writes none of them, so no tick starts another
/// (millpond-has-a-resident-millpond-host).
const TRIGGERS: [&str; 3] = [
    v1::CaptureOffered::NAME,
    v1::TriggerReceived::NAME,
    v1::BatchPassed::NAME,
];

/// What every drive of the resident works with.
#[derive(Clone)]
pub struct Hosting {
    pub stores: Stores,
    /// This host's name, read once at the resident's start.
    pub machine: String,
    /// Finds the boom that this host runs, if any.
    pub boom: fn() -> Option<PathBuf>,
    pub serving: Serving,
    pub leads: Leads,
    /// What runs each tick, as a child of the resident.
    pub runs: Arc<dyn Run>,
    /// The program that each tick is run by: this one.
    pub program: PathBuf,
    pub tasks: Tasks,
    pub log: Arc<Log>,
}

/// A drive's store while the resident leads it, and the wait for its next
/// trigger.
struct Led {
    store: Arc<OpenStore>,
    triggers: Watch<DbQueryDef<i64>>,
}

/// How many triggers the store holds.
fn triggers() -> DbQueryDef<i64> {
    let decode: Decoder<i64> = Arc::new(|rows| {
        rows.first()
            .and_then(|row| row["triggers"].as_i64())
            .ok_or_else(|| "the count of the triggers does not read".to_string())
    });
    query_db(QueryInput::new(
        r#"select count(*) as "triggers" from "acts" where "name" in (?, ?, ?)"#,
        TRIGGERS.map(|name| name.to_string().into()).to_vec(),
        decode,
    ))
}

impl Hosting {
    /// Keeps `drive` until `quit`: leads its store and looks at it at once,
    /// for what came while no resident ran, and then as something comes and
    /// each minute, with a tick where something is due. A tick that runs at
    /// `quit` ends first.
    pub async fn keep(self, drive: DriveId, quit: CancellationToken) {
        let what = format!("the drive {}", drive.as_str());
        let inbox = format!("{what}: its inbox");
        let mut answered = Answered::default();
        let mut led: Option<Led> = None;
        // A store that LiveStore shut by itself stays shut until the resident
        // starts again. Each tick then opens it alone, as a command does.
        let mut closed = false;
        let mut named = true;
        loop {
            let next = Instant::now() + EVERY;
            if let Some(why) = led.as_ref().and_then(|led| name_refused(&led.store)) {
                // The cloud refuses the whole connect with the name, and a
                // drive that syncs unnamed is better than one that does not.
                self.log.line(&format!(
                    "{what}: the cloud refused this computer's name `{}`: {why}; the drive syncs \
                     without it, and other computers read this one as not connected",
                    self.machine
                ));
                named = false;
                if let Some(led) = led.take() {
                    self.leave(&led).await;
                }
            }
            if led.is_none() && !closed {
                let opened = tokio::select! {
                    biased;
                    () = quit.cancelled() => break,
                    opened = self.lead(&drive, named) => opened,
                };
                match opened {
                    Ok(opened) => led = Some(opened),
                    Err(why) => self.log.fails(&inbox, &[why]),
                }
            }
            let mut waits = None;
            if let Some(led) = &mut led {
                // What came before this look is this look's.
                led.triggers.seen();
                match self.look(&drive, &led.store, &answered).await {
                    Ok(look) => {
                        self.log.fails(&inbox, &[]);
                        waits = look.waits;
                        if !look.due.is_empty() {
                            if let Some(errors) = self.tick(&drive, &what).await {
                                answered.ticked(look, errors);
                            }
                        }
                    }
                    Err(why) => self.log.fails(&inbox, &[why]),
                }
            } else if closed {
                self.tick(&drive, &what).await;
            }
            tokio::select! {
                biased;
                () = quit.cancelled() => break,
                () = sleep_until(next) => continue,
                () = ordered(led.as_ref().map(|led| led.store.clone()), waits) => continue,
                came = triggered(&mut led, self.tasks.token()) => if came {
                    continue;
                }
            }
            // The store ended.
            if self.tasks.token().is_cancelled() {
                break;
            }
            if let Some(led) = led.take() {
                closed = led.store.closed().is_some();
                self.leave(&led).await;
            }
            tokio::select! {
                biased;
                () = quit.cancelled() => break,
                () = sleep_until(next) => {}
            }
        }
        if let Some(led) = led {
            self.leave(&led).await;
        }
    }

    /// Opens the drive's store, syncs it, and serves it on the socket. Where
    /// `named`, its sync tells the cloud which host is connected.
    async fn lead(&self, drive: &DriveId, named: bool) -> Result<Led, String> {
        let name = named.then_some(self.machine.as_str());
        let store = Arc::new(self.stores.lead(drive, name, &self.tasks).await?);
        let triggers = store.watch(triggers()).map_err(|ended| ended.to_string())?;
        self.serving.store(&store);
        self.leads.lead(&store);
        Ok(Led { store, triggers })
    }

    async fn leave(&self, led: &Led) {
        self.leads.leave(led.store.id());
        // The shut lets the store go whatever it answers.
        let _ = led.store.shut().await;
    }

    /// The folder of the files of `drive`'s adapters.
    fn adapters(&self, drive: &DriveId) -> PathBuf {
        self.stores.adapters(drive)
    }

    /// Looks at what is due in `drive`, whose store is `store`. The events
    /// are read before the sync, as a tick reads them.
    async fn look(
        &self,
        drive: &DriveId,
        store: &Arc<OpenStore>,
        answered: &Answered,
    ) -> Result<Look, String> {
        let (store, answered) = (store.clone(), answered.clone());
        let (machine, adapters) = (self.machine.clone(), self.adapters(drive));
        let boom = self.boom;
        let looked = self.tasks.core_caught(move |_| {
            // From here on, what comes is news to the drive's rules.
            state::begin(&adapters, clock::now())?;
            let acts = open::acts(&store)?;
            let mut read = read::lay(&acts)?;
            read.offers = open::offers(&store)?;
            let here = Here {
                machine: &machine,
                adapters: &adapters,
                boom: boom().is_some(),
                now: &clock::zoned(),
            };
            due::look(&acts, &read, &Synced::of(&store), &here, &answered)
        });
        looked.await.map_err(|panicked| panicked.to_string())?
    }

    /// Runs one tick of `drive` to its end or its bound, and writes what it
    /// did and what failed. Gives whether it answered with an error, none
    /// where it did not answer.
    async fn tick(&self, drive: &DriveId, what: &str) -> Option<bool> {
        let mut command = Command::new(&self.program);
        command.args(["tick", "--drive", drive.as_str()]);
        let call = Call::new("tick", command, TICK_WITHIN);
        let runs = self.runs.clone();
        let ended = self
            .tasks
            .core_caught(move |halt| runs.output(call, halt))
            .await;
        let answer = match ended {
            Ok(Ok(ended)) => answer(&ended),
            Ok(Err(error)) => Err(Some(format!("its tick did not run: {error}"))),
            Err(panicked) => Err(Some(format!("its tick did not run: {panicked}"))),
        };
        match answer {
            Ok(answer) => {
                let told = told(&answer);
                if let Some(did) = &told.did {
                    self.log.line(&format!("{what}: {did}"));
                }
                self.log.fails(what, &told.failures);
                for (adapter, failures) in &told.adapters {
                    self.log
                        .fails(&format!("{what}: the adapter {adapter}"), failures);
                }
                Some(!told.failures.is_empty())
            }
            Err(Some(mut why)) => {
                // Its adapters ended with it, and are due as before.
                let running = state::clear_left(&self.adapters(drive), &self.machine);
                if !running.is_empty() {
                    why += &format!(
                        "; {} was running, and runs again at the next look",
                        running.join(", ")
                    );
                }
                self.log.fails(what, &[why]);
                None
            }
            // The stop ended it.
            Err(None) => {
                state::clear_left(&self.adapters(drive), &self.machine);
                None
            }
        }
    }
}

/// Why the cloud refuses what the sync of `store` says of this host, in the
/// cloud's words, where it does.
fn name_refused(store: &OpenStore) -> Option<String> {
    match store.health() {
        SyncHealth::Cloud(sync) => sync.facts_refusal.map(|refusal| refusal.words),
        SyncHealth::NoBackend => None,
    }
}

/// Waits for the next trigger: true once one came, false once the store
/// ended. It never returns with no store.
async fn triggered(led: &mut Option<Led>, stop: &CancellationToken) -> bool {
    match led {
        Some(led) => led.triggers.changed(stop).await.is_ok(),
        None => std::future::pending().await,
    }
}

/// Waits until another count of the events of `store` than `waits` waits on
/// the cloud; for ever where none waits.
async fn ordered(store: Option<Arc<OpenStore>>, waits: Option<usize>) {
    let (Some(store), Some(waits)) = (store, waits) else {
        return std::future::pending().await;
    };
    while Synced::of(&store).waiting() == waits {
        tokio::time::sleep(ORDERED).await;
    }
}

/// The JSON that a tick printed, or why it failed, none where the
/// resident's own stop ended it.
fn answer(ended: &Ended) -> Result<Value, Option<String>> {
    match ended.stopped {
        Some(Stopped::Halted) => return Err(None),
        Some(Stopped::AtLimit) => {
            return Err(Some(format!(
                "its tick ran past {} seconds and was ended",
                TICK_WITHIN.as_secs()
            )))
        }
        None => {}
    }
    let last = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes);
        text.lines().last().unwrap_or_default().to_string()
    };
    if ended.status.is_some_and(|status| status.success()) {
        return serde_json::from_str(&last(&ended.stdout))
            .map_err(|error| Some(format!("its tick's answer does not read: {error}")));
    }
    let said = last(&ended.stderr);
    let said = said.strip_prefix("millpond: ").unwrap_or(&said);
    Err(Some(if said.is_empty() {
        match ended.status {
            Some(status) => format!("its tick failed: {status}"),
            None => "its tick failed".to_string(),
        }
    } else {
        format!("its tick failed: {said}")
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use std::sync::Mutex;
    use weir_resident::children::Halt;
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::{self, Answer, Cloud, Kit, Setup};

    use super::*;
    use crate::events::Event;
    use crate::resident::log::tests::Kept;
    use crate::resident::tests::hosting;
    use crate::store::drive::local;
    use crate::store::fixture::{mcp_offer, palette_offer};
    use crate::store::open::tests::{attach_at, own};
    use crate::store::open::STORE;
    use crate::store::{write, Scratch};

    /// The answer of a tick that did nothing.
    fn idle() -> Vec<u8> {
        json!({"ran": [], "errors": [], "policy": {"host": null}})
            .to_string()
            .into_bytes()
    }

    /// Each tick of `drive` that the kit's script was asked for.
    fn ticks(kit: &Kit, drive: &str) -> usize {
        kit.scripted()
            .calls()
            .iter()
            .filter(|call| call.arguments == ["tick", "--drive", drive])
            .count()
    }

    fn scripts(kit: &Kit, drive: &str, answer: Answer) {
        kit.scripted()
            .script("millpond", &["tick", "--drive", drive], answer);
    }

    /// At rest, with no boom to ask, no look starts a process.
    #[test]
    fn ten_looks_with_nothing_due_start_no_process() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let mut hosting = hosting(&kit, Arc::new(kit.scripted()), kept.clone());
            hosting.boom = || None;
            let quit = CancellationToken::new();
            let keeps = tokio::spawn(hosting.clone().keep(local(), quit.clone()));
            tokio::time::sleep(EVERY * 10).await;
            assert_eq!(kit.scripted().calls().len(), 0);
            // Words that come start one all the same.
            scripts(&kit, "local", Answer::code(0).stdout(idle()));
            offer(&hosting, palette_offer()).await;
            moment().await;
            assert_eq!(ticks(&kit, "local"), 1);
            quit.cancel();
            keeps.await.unwrap();
            assert_eq!(kept.lines(), Vec::<String>::new());
        });
    }

    /// Lets each task that can run do so, with less of the paused clock
    /// gone than the minute.
    async fn moment() {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    async fn offer(hosting: &Hosting, (name, args): (String, Value)) {
        let store = hosting.leads.led("millpond_local").expect("a led store");
        write::commit(&store, Event::read(&name, args).unwrap())
            .await
            .unwrap();
    }

    #[test]
    fn a_drive_is_ticked_at_the_start_at_each_trigger_and_each_minute() {
        kit::run(Setup::default(), |kit| async move {
            scripts(&kit, "local", Answer::code(0).stdout(idle()));
            let kept = Kept::default();
            let hosting = hosting(&kit, Arc::new(kit.scripted()), kept.clone());
            let quit = CancellationToken::new();
            let keeps = tokio::spawn(hosting.clone().keep(local(), quit.clone()));
            moment().await;
            assert_eq!(ticks(&kit, "local"), 1, "no tick at the start");
            offer(&hosting, palette_offer()).await;
            moment().await;
            assert_eq!(ticks(&kit, "local"), 2, "no tick at an offer");
            tokio::time::sleep(EVERY).await;
            assert_eq!(ticks(&kit, "local"), 3, "no tick at the minute");
            quit.cancel();
            keeps.await.unwrap();
            assert_eq!(kept.lines(), Vec::<String>::new());
        });
    }

    /// A tick that runs until the test lets it end, and counts itself.
    #[derive(Clone, Default)]
    struct Slow {
        ran: Arc<Mutex<usize>>,
        ends: CancellationToken,
    }

    impl Run for Slow {
        fn output(&self, _: Call, halt: &Halt) -> std::io::Result<Ended> {
            *self.ran.lock().unwrap() += 1;
            while !self.ends.is_cancelled() && !halt.halted() {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(Ended {
                status: Some(std::process::ExitStatus::default()),
                stopped: None,
                stdout: idle(),
                stderr: Vec::new(),
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    #[test]
    fn triggers_during_a_tick_start_one_more_at_its_end() {
        kit::run(Setup::default(), |kit| async move {
            let slow = Slow::default();
            let hosting = hosting(&kit, Arc::new(slow.clone()), Kept::default());
            let quit = CancellationToken::new();
            let keeps = tokio::spawn(hosting.clone().keep(local(), quit.clone()));
            // The clock stands while the tick holds a thread, so these waits
            // are turns of the runtime.
            while *slow.ran.lock().unwrap() == 0 {
                tokio::task::yield_now().await;
            }
            offer(&hosting, palette_offer()).await;
            offer(&hosting, mcp_offer()).await;
            assert_eq!(*slow.ran.lock().unwrap(), 1, "two ticks ran at once");
            slow.ends.cancel();
            moment().await;
            assert_eq!(*slow.ran.lock().unwrap(), 2);
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    #[test]
    fn a_failure_of_one_drive_is_written_once_and_stops_no_other() {
        kit::run(Setup::default(), |kit| async move {
            own(
                &kit.state().join("config"),
                "[[drives]]\nid = \"d1\"\n\n[[drives]]\nid = \"d2\"\n",
            );
            scripts(
                &kit,
                "d1",
                Answer::code(1).stderr("millpond: the settings do not read\n"),
            );
            scripts(&kit, "d2", Answer::code(0).stdout(idle()));
            let kept = Kept::default();
            let hosting = hosting(&kit, Arc::new(kit.scripted()), kept.clone());
            let quit = CancellationToken::new();
            let keeps = tokio::spawn(hosting.keep_each(quit.clone()));
            moment().await;
            tokio::time::sleep(EVERY * 3).await;
            assert_eq!((ticks(&kit, "d1"), ticks(&kit, "d2")), (4, 4));
            assert_eq!(
                kept.lines(),
                ["the drive d1: its tick failed: the settings do not read"]
            );
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    /// The drives follow the host.toml files, and a file that does not read
    /// ends no drive.
    #[test]
    fn the_drives_follow_the_host_toml_files() {
        kit::run(Setup::default(), |kit| async move {
            let config = kit.state().join("config");
            own(&config, "[[drives]]\nid = \"d1\"\n");
            for drive in ["d1", "d2"] {
                scripts(&kit, drive, Answer::code(0).stdout(idle()));
            }
            let kept = Kept::default();
            let hosting = hosting(&kit, Arc::new(kit.scripted()), kept.clone());
            let quit = CancellationToken::new();
            let keeps = tokio::spawn(hosting.keep_each(quit.clone()));
            moment().await;
            assert_eq!((ticks(&kit, "d1"), ticks(&kit, "d2")), (1, 0));

            std::fs::write(config.join(weir_attach::HOST_TOML), "not toml [").unwrap();
            tokio::time::sleep(EVERY * 2).await;
            assert_eq!((ticks(&kit, "d1"), ticks(&kit, "d2")), (3, 0));
            assert_eq!(kept.lines().len(), 1, "{:?}", kept.lines());

            own(&config, "[[drives]]\nid = \"d2\"\n");
            tokio::time::sleep(EVERY).await;
            let left = ticks(&kit, "d1");
            tokio::time::sleep(EVERY * 2).await;
            assert_eq!(ticks(&kit, "d1"), left, "a drive no file lists was ticked");
            assert!(ticks(&kit, "d2") >= 2);
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    /// The cloud learns the computer's name at the connect. Where it refuses
    /// the name, the drive syncs without it
    /// (millpond-host, "The program tells the cloud which computer it is").
    #[test]
    fn the_cloud_is_told_which_computer_is_connected() {
        let mut scratch = Scratch::new();
        let runtime = scratch.stores.clone();
        runtime.block_on(async {
            let cloud = Cloud::serve().await;
            let folder = scratch.stores.accounts.folder().to_path_buf();
            attach_at(&cloud.origin, &folder, "acc-a", &[("d1", None)], &[STORE]);
            let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
            scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
            let drive = DriveId::new("d1").unwrap();
            let tasks = Tasks::new();
            for (name, said) in [(Some("vega"), Some("vega")), (None, None)] {
                let before = cloud.facts_carried_by(TOKEN).len();
                let store = scratch.stores.lead(&drive, name, &tasks).await.unwrap();
                store.caught_up(Duration::from_secs(20)).await.unwrap();
                assert_eq!(name_refused(&store), None);
                let carried = cloud.facts_carried_by(TOKEN)[before].clone();
                assert_eq!(carried.map(|facts| facts.host).as_deref(), said);
                store.shut().await.unwrap();
            }

            let words = "the host attached as altair";
            let refusal = weir_attach::FactsRefusal {
                refused: "host".into(),
                words: words.into(),
            };
            cloud.refuse_facts_of(TOKEN, Some(refusal));
            let store = scratch
                .stores
                .lead(&drive, Some("vega"), &tasks)
                .await
                .unwrap();
            let end = Instant::now() + Duration::from_secs(20);
            while name_refused(&store).is_none() {
                assert!(Instant::now() < end, "no refusal came");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            assert_eq!(name_refused(&store).as_deref(), Some(words));
            store.shut().await.unwrap();
        });
    }

    #[test]
    fn a_tick_past_its_bound_is_said_so() {
        let ended = Ended {
            status: None,
            stopped: Some(Stopped::AtLimit),
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdout_cut: false,
            stderr_cut: false,
        };
        assert_eq!(
            answer(&ended),
            Err(Some("its tick ran past 600 seconds and was ended".into()))
        );
    }
}
