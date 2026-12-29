//! What a tick of a drive would act on now, told from the store's rows,
//! the adapters' files and the clock, so that `millpond host` starts a tick
//! only where something is due
//! (millpond-has-a-resident-millpond-host). It starts no process and asks
//! the cloud nothing. What it tests of a source, an item or a send is the
//! tick's own test ([`crate::tick`]), so the two never differ.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use jiff::{SignedDuration, Zoned};
use livestore_schema::Event as _;
use serde_json::Value;
use tokio::time::Instant;

use crate::events::v1;
use crate::refusals::Refusals;
use crate::send;
use crate::settings::ItemsGo;
use crate::starts;
use crate::state;
use crate::store::read::Read;
use crate::store::synced::Synced;
use crate::tick::{self, PolicysHost};
use crate::updates;

/// How long Boom's sends go unread in a drive with a cloud, where no
/// trigger of the cloud's tells of one.
pub const SENDS_EVERY: Duration = Duration::from_secs(60 * 60);

/// How long a repository that this host has no clone of is no reason for a
/// tick, once one asked for it. Any tick asks again.
const CLONE_EVERY: SignedDuration = SignedDuration::from_hours(1);

/// One reason to start a tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Due {
    /// A trigger of the cloud's that no tick has followed.
    Trigger,
    /// The adapter of this name, by its schedule.
    Adapter(String),
    /// The offer of this key, which waits.
    Offer(String),
    /// The open send of this item, whose landing sluice records.
    Landing(String),
    /// This rule's item, whose window has come.
    Close(String),
    /// This closed item, which its rule sends, or whose repository's line
    /// opens with it (instant-updates-have-brakes-alerts-and-an-off-switch).
    Send(String),
    /// This batch, which the cloud holds and no tick has followed since this
    /// host became the policy's.
    Batch(String),
    /// Boom's sends, which only boom can tell of.
    Sends,
}

/// The host that asks, and the time.
pub struct Here<'a> {
    pub machine: &'a str,
    /// The folder of the drive's adapters' files, with those of its work.
    pub adapters: &'a Path,
    pub boom: bool,
    pub now: &'a Zoned,
}

/// What the ticks of a drive have answered since the resident started. It
/// is lost with the resident, whose first look then starts one tick more
/// than it needs to at most.
#[derive(Clone, Debug, Default)]
pub struct Answered {
    triggers: usize,
    batches: BTreeSet<String>,
    /// Whether this host was the policy's when it answered the batches.
    policys: bool,
    sends: Option<Instant>,
}

/// One look at a drive.
#[derive(Clone, Debug)]
pub struct Look {
    pub due: Vec<Due>,
    /// How many events of the host's copy wait on the cloud, where a batch
    /// is among them: it is due once the cloud has ordered it.
    pub waits: Option<usize>,
    triggers: usize,
    batches: BTreeSet<String>,
    policys: bool,
    at: Instant,
}

impl Answered {
    /// Keeps what a tick that ended answered, of those things that stood at
    /// the `look` before it. A trigger has had its run at once. A batch and
    /// Boom's sends have their answer only from a tick with no error, and
    /// stay due otherwise.
    pub fn ticked(&mut self, look: Look, errors: bool) {
        self.triggers = look.triggers;
        if !errors {
            self.batches = look.batches;
            self.policys = look.policys;
            self.sends = Some(look.at);
        }
    }
}

/// Looks at a drive whose store holds the events `acts`, which lay the
/// inbox `read`, and syncs as `sync` says.
pub fn look(
    acts: &[(u64, String, Value)],
    read: &Read,
    sync: &Synced,
    here: &Here,
    answered: &Answered,
) -> Result<Look, String> {
    let settings = starts::settings_here(read, state::began(here.adapters))?;
    let without: BTreeSet<String> = state::without_clone(here.adapters)
        .into_iter()
        .filter(|(_, asked)| here.now.timestamp().duration_since(*asked) < CLONE_EVERY)
        .map(|(repository, _)| repository)
        .collect();
    let mut due = Vec::new();

    let triggers = acts
        .iter()
        .filter(|(_, name, _)| name == v1::TriggerReceived::NAME)
        .count();
    if triggers != answered.triggers {
        due.push(Due::Trigger);
    }
    for (name, setting) in &settings.adapters {
        if setting.host == here.machine
            && tick::adapter_is_due(here.adapters, name, setting, here.now)
        {
            due.push(Due::Adapter(name.clone()));
        }
    }
    due.extend(
        read.waiting()
            .iter()
            .map(|offer| Due::Offer(offer.key.clone())),
    );
    due.extend(
        tick::open_sends(read)
            .into_iter()
            .filter(|open| !without.contains(send::repository_of(&open.target)))
            .map(|open| Due::Landing(open.item)),
    );
    let (waiting, held) = tick::standing(acts, read.batches.clone(), sync);
    let policys = tick::policys_host(&settings, &held) == PolicysHost::Is(here.machine);
    if let (true, Ok(keeper)) = (policys, &settings.keeper) {
        let closes = tick::to_close(&read.inbox, keeper, here.now);
        due.extend(closes.into_iter().map(|(item, _)| Due::Close(item)));
        if settings.items_go == ItemsGo::Sends {
            let number = settings.updates_a_day;
            let refusals = Refusals::read(here.adapters);
            let now = here.now.timestamp();
            let sends = updates::due(&read.inbox, keeper, number, now, &without, &refusals);
            due.extend(sends.into_iter().map(Due::Send));
        }
    }
    let batches: BTreeSet<String> = held
        .iter()
        .map(|batch| batch.passed.batch.as_str().to_string())
        .collect();
    // A tick on a host that was not the policy's proposed nothing of a batch,
    // so each is due again once the host is.
    let followed = |batch: &String| answered.batches.contains(batch) && answered.policys >= policys;
    due.extend(
        batches
            .iter()
            .filter(|batch| !followed(batch))
            .cloned()
            .map(Due::Batch),
    );
    let at = Instant::now();
    let unread = answered
        .sends
        .is_none_or(|last| at.duration_since(last) >= SENDS_EVERY);
    if here.boom && (sync.backend.is_none() || unread) {
        due.push(Due::Sends);
    }
    Ok(Look {
        due,
        waits: (!waiting.is_empty()).then(|| sync.waiting()),
        triggers,
        batches,
        policys,
        at,
    })
}

#[cfg(test)]
mod tests {
    use jiff::tz::TimeZone;
    use jiff::Timestamp;
    use serde_json::json;

    use super::*;
    use crate::store::fixture::{capture_line, line, pass, signal, Host, FAMILY, ITEM, KEY};
    use crate::store::read;
    use crate::store::synced::Cloud;

    /// When each look is made, and the time of what a test gives no other.
    const AT: &str = "2027-01-04T09:00:00Z";

    /// The sync of a drive with a cloud, on which `waiting` events wait.
    fn cloud(waiting: usize) -> Synced {
        Synced {
            backend: Some("http://127.0.0.1:9".into()),
            cloud: Some(Cloud {
                principal: None,
                connected: true,
                waiting,
                last_error: None,
                token_refusal: None,
                push_refusal: None,
            }),
        }
    }

    /// The settings of [`FAMILY`] with `host` as the policy's, or none.
    fn family_on(host: Option<&str>) -> String {
        let named = host.map(|host| format!("host = \"{host}\"\n"));
        let rest = FAMILY.lines().filter(|line| !line.starts_with("host = "));
        rest.map(|line| match (line, &named) {
            ("[policy]", Some(named)) => format!("{line}\n{named}"),
            _ => format!("{line}\n"),
        })
        .collect()
    }

    /// A look on the host `altair` at a store of `events`.
    fn looked(events: &[(String, Value)], sync: &Synced, boom: bool, answered: &Answered) -> Look {
        looked_on("altair", events, sync, boom, answered)
    }

    fn looked_on(
        machine: &str,
        events: &[(String, Value)],
        sync: &Synced,
        boom: bool,
        answered: &Answered,
    ) -> Look {
        let folder = tempfile::tempdir().unwrap();
        let acts: Vec<(u64, String, Value)> = (1..)
            .zip(events)
            .map(|(seq, (name, args))| (seq, name.clone(), args.clone()))
            .collect();
        let read = read::lay(&acts).unwrap();
        let here = Here {
            machine,
            adapters: folder.path(),
            boom,
            now: &AT.parse::<Timestamp>().unwrap().to_zoned(TimeZone::UTC),
        };
        look(&acts, &read, sync, &here, answered).unwrap()
    }

    /// A capture, and a batch that joins its signal to an intent.
    fn a_batch() -> Vec<(String, Value)> {
        let mut altair = Host::new("altair");
        let take = altair.take_line(&line("sluice", "0.97.0"), None, AT);
        let signal = signal(KEY);
        let joins = [(signal.as_str(), "the-shop-has-one-page")];
        let batch = altair.pass(pass("curate--2027-01-04-a", &joins, &[], &[]), AT);
        vec![take, batch]
    }

    /// An open send to a repository that this host has no clone of is due once
    /// an hour, not at each look (millpond-host, "A repository with no clone
    /// here").
    #[test]
    fn a_landing_with_no_clone_here_is_due_once_an_hour() {
        let mut deneb = Host::new("deneb");
        let events = [deneb.take("sluice", "0.97.0", Some(FAMILY), AT)];
        let item = deneb.head();
        let item = crate::items::names(&item).remove(0);
        let mut events = events.to_vec();
        events.push(deneb.close(&item, "family", AT));
        let target = format!("place:update:{item}--1:acme/web");
        events.push(deneb.send(&item, 1, &target, AT));
        let acts: Vec<(u64, String, Value)> = (1..)
            .zip(&events)
            .map(|(seq, (name, args))| (seq, name.clone(), args.clone()))
            .collect();
        let read = read::lay(&acts).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let due = |minutes: i64| {
            let now = AT.parse::<Timestamp>().unwrap() + SignedDuration::from_mins(minutes);
            let here = Here {
                machine: "vega",
                adapters: folder.path(),
                boom: false,
                now: &now.to_zoned(TimeZone::UTC),
            };
            look(
                &acts,
                &read,
                &Synced::NO_BACKEND,
                &here,
                &Answered::default(),
            )
            .unwrap()
            .due
        };
        assert_eq!(due(0), [Due::Landing(item.clone())]);
        let asked = [("acme/web".to_string(), AT.parse().unwrap())];
        state::keep_without_clone(folder.path(), &asked.into()).unwrap();
        assert_eq!(due(59), []);
        assert_eq!(due(60), [Due::Landing(item)]);
    }

    #[test]
    fn nothing_is_due_at_rest() {
        let look = looked(&[], &Synced::NO_BACKEND, false, &Answered::default());
        assert_eq!((look.due, look.waits), (vec![], None));
    }

    #[test]
    fn a_batch_is_due_once_and_only_once_the_cloud_has_ordered_it() {
        let events = a_batch();
        let mut answered = Answered::default();
        let waits = looked(&events, &cloud(1), false, &answered);
        assert_eq!((waits.due, waits.waits), (vec![], Some(1)));

        let ordered = looked(&events, &cloud(0), false, &answered);
        let batch = Due::Batch("curate--2027-01-04-a".into());
        assert_eq!((&ordered.due, ordered.waits), (&vec![batch.clone()], None));

        // A tick with an error leaves it due.
        answered.ticked(ordered.clone(), true);
        assert_eq!(looked(&events, &cloud(0), false, &answered).due, [batch]);
        answered.ticked(ordered, false);
        assert_eq!(looked(&events, &cloud(0), false, &answered).due, []);
    }

    /// A batch whose tick ran while another host was the policy's is due again
    /// once the settings name this one (millpond-host, "A host that becomes
    /// the policy's").
    #[test]
    fn a_batch_is_due_again_once_its_host_becomes_the_policys() {
        let mut events = a_batch();
        let mut answered = Answered::default();
        let batch = Due::Batch("curate--2027-01-04-a".into());
        let first = looked_on("vega", &events, &cloud(0), false, &answered);
        assert_eq!(first.due, std::slice::from_ref(&batch));
        answered.ticked(first, false);
        let next = looked_on("vega", &events, &cloud(0), false, &answered);
        assert_eq!(next.due, []);

        let set = json!({"text": "[policy]\nhost = \"vega\"\n", "host": "altair", "at": AT});
        events.push(("v1.SettingsSet".to_string(), set));
        let named = looked_on("vega", &events, &cloud(0), false, &answered);
        assert_eq!(named.due, [batch]);
        answered.ticked(named, false);
        let next = looked_on("vega", &events, &cloud(0), false, &answered);
        assert_eq!(next.due, []);
    }

    /// Where the settings name no policy's host, a rule's item is due to be
    /// closed, and once closed to be sent, on the host that ran the newest
    /// curation, and on no other (curation, "One host carries out the
    /// policy").
    #[test]
    fn an_item_is_due_on_the_host_that_sorted_last() {
        let unnamed = family_on(None);
        // The item's window has come since its release was taken.
        let taken_at = "2026-11-19T10:03:00Z";
        let set = json!({"text": unnamed, "host": "altair", "at": taken_at});
        let mut altair = Host::new("altair");
        let take = altair.take_line(&line("sluice", "0.97.0"), Some(&unnamed), taken_at);
        let words = altair.take_line(&capture_line("a", "palette"), None, AT);
        let joins = [("a#1", "the-shop-has-one-page")];
        let sorted = altair.pass(pass("curate--2027-01-04-a", &joins, &[], &[]), AT);
        let mut events = vec![("v1.SettingsSet".to_string(), set), take, words, sorted];
        let only_on_altair = |events: &[(String, Value)], due: Due| {
            for (machine, is_due) in [("altair", true), ("vega", false)] {
                let look = looked_on(machine, events, &cloud(0), false, &Answered::default());
                assert_eq!(look.due.contains(&due), is_due, "{machine}: {due:?}");
            }
        };
        only_on_altair(&events, Due::Close(ITEM.into()));
        events.push(altair.close(ITEM, "family", AT));
        only_on_altair(&events, Due::Send(ITEM.into()));
    }

    #[test]
    fn a_trigger_is_due_until_a_tick_follows_it() {
        // The read passes a trigger over, so its fields count for nothing.
        let events = [(v1::TriggerReceived::NAME.to_string(), json!({}))];
        let mut answered = Answered::default();
        let look = looked(&events, &cloud(0), false, &answered);
        assert_eq!(look.due, [Due::Trigger]);
        answered.ticked(look, true);
        assert_eq!(looked(&events, &cloud(0), false, &answered).due, []);
    }

    /// The item of the family's rule and an adapter, each due on the one
    /// host that the settings name for it.
    #[test]
    fn a_window_and_a_schedule_are_due_on_their_own_host() {
        let family = family_on(Some("altair"));
        let text =
            format!("{family}\n[adapters.releases]\nhost = \"vega\"\nschedule = \"0 * * * *\"\n");
        let at = "2026-11-19T10:03:00Z";
        let set = json!({"text": text, "host": "altair", "at": at});
        let release = Host::new("altair").take_line(&line("sluice", "0.97.0"), Some(&family), at);
        let events = [("v1.SettingsSet".to_string(), set), release];
        for (machine, due) in [
            ("altair", vec![Due::Close(ITEM.into())]),
            ("vega", vec![Due::Adapter("releases".into())]),
            ("rigel", vec![]),
        ] {
            let look = looked_on(machine, &events, &cloud(0), false, &Answered::default());
            assert_eq!(look.due, due, "{machine}");
        }
    }

    #[test]
    fn booms_sends_are_due_each_look_only_with_no_cloud() {
        weir_resident::kit::run(weir_resident::kit::Setup::default(), |_| async move {
            for (sync, each) in [(Synced::NO_BACKEND, true), (cloud(0), false)] {
                let mut answered = Answered::default();
                let first = looked(&[], &sync, true, &answered);
                assert_eq!(first.due, [Due::Sends]);
                answered.ticked(first, false);
                let next = looked(&[], &sync, true, &answered);
                assert_eq!(next.due == [Due::Sends], each);
                tokio::time::sleep(SENDS_EVERY).await;
                assert_eq!(looked(&[], &sync, true, &answered).due, [Due::Sends]);
                assert_eq!(looked(&[], &sync, false, &answered).due, []);
            }
        });
    }
}
