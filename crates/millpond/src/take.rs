//! Taking lines: weir's seven steps, from checking a line to recording
//! the run, through an inbox that commits each capture as one event of the
//! drive's store, formed and checked at the head of the host's copy, and
//! the host's bank, with the keeper's policy read in each capture's write
//! where it stands; and the import, one event of weir's import. The store
//! is held for the lines of one take alone, after the adapter's process has
//! ended (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::Path;

use serde_json::Value;
use weir_capture::{
    read_import_line, Bank, CameIn, Inbox as TakeInbox, Key, RawFile, Refusal, Refused,
    RuleOutcome, Take, Taken, Wrote,
};
use weir_policy::Policy;
use weir_signals::{ImportedCapture, InboxAt, NewMove, Write};

use crate::bank::FolderBank;
use crate::clock;
use crate::host::Inbox;
use crate::secret::{self, Found, HeldBack};
use crate::settings::{Settings, LIMIT};
use crate::state;
use crate::store::hold::Held;
use crate::store::open::Stores;
use crate::store::read::Read;
use crate::store::write::{Act, Formed, Join, Wait};

/// The first segment of each key that is millpond's own: a line of the
/// updates that wait, or an act that takes one.
pub const OWN: &str = "updates";

/// Whether `key` is millpond's own, which no adapter, no caller of the
/// intake and no import writes, so no source says that an update was taken.
/// The case of its letters says nothing: a disk that folds case keeps each
/// spelling as one folder of the bank. The capitals are compared, since such
/// a disk folds each letter of one capital, `s` and `\u{17f}` among them.
pub fn is_own(key: &str) -> bool {
    key.split('/')
        .next()
        .is_some_and(|first| first.to_uppercase() == OWN.to_uppercase())
}

/// Why a capture under `key`, millpond's own, is refused from any other
/// writer.
fn not_theirs(key: &str) -> String {
    format!("`{key}` is a key under `{OWN}/`, where millpond alone writes")
}

/// weir's report of a take or an import, with the place of the secret of each
/// line that was refused for one.
#[derive(Clone, Debug, Default)]
pub struct Report {
    of: weir_capture::Report,
    /// By the line's number.
    secrets: BTreeMap<usize, Found>,
}

impl Deref for Report {
    type Target = weir_capture::Report;

    fn deref(&self) -> &weir_capture::Report {
        &self.of
    }
}

impl Report {
    /// The report of a run that has ended, as weir finishes it.
    pub fn finish(self, exited_ok: bool) -> Report {
        Report {
            of: self.of.finish(exited_ok),
            secrets: self.secrets,
        }
    }

    /// weir's report as a host prints it, each refusal for a secret with its
    /// place in `secret`. weir's reader passes over the field.
    pub fn to_json(&self) -> Result<Value, String> {
        let mut report: Value =
            serde_json::from_str(&self.of.to_json()).map_err(|error| error.to_string())?;
        // weir writes the refusals in the order of `refused`.
        let written = report["refused"].as_array_mut().into_iter().flatten();
        for (written, refused) in written.zip(&self.of.refused) {
            if let Some(found) = self.secrets.get(&refused.line) {
                written["secret"] = found.json();
            }
        }
        Ok(report)
    }

    /// Adds the refusal of the line `line`, which holds a secret.
    fn hold_back(&mut self, line: usize, held: HeldBack) {
        self.of.refused.push(Refused {
            line,
            reason: held.why(),
            key: held.key,
        });
        self.secrets.insert(line, held.found);
    }
}

/// weir's take of `lines`, the one that each way in calls: a line that holds
/// a secret is refused before weir reads it, so nothing of it is banked or
/// written, and it stops no other line. What an adapter said of its failures
/// is kept with no token and no private key in it
/// (no-tool-repeats-a-secret-or-a-private-name).
pub(crate) fn take<L: AsRef<str>>(
    lines: impl IntoIterator<Item = L>,
    raw_place: Option<&Path>,
    how: &Take,
    inbox: &mut impl TakeInbox,
    bank: &mut impl Bank,
) -> Report {
    let mut report = Report::default();
    let (mut numbers, mut rest) = (Vec::new(), Vec::new());
    for (number, line) in (1..).zip(lines) {
        match secret::in_line(line.as_ref(), |key| inbox.holds(key)) {
            Some(held) => report.hold_back(number, held),
            None => {
                numbers.push(number);
                rest.push(line);
            }
        }
    }
    let held_back = std::mem::take(&mut report.of.refused);
    report.of = weir_capture::take(rest, raw_place, how, inbox, bank);
    for refused in &mut report.of.refused {
        refused.line = numbers[refused.line - 1];
    }
    report.of.refused.extend(held_back);
    report.of.refused.sort_by_key(|refused| refused.line);
    for failure in &mut report.of.failed {
        failure.what = secret::masked(&failure.what);
        failure.why = secret::masked(&failure.why);
    }
    for left in &mut report.of.not_taken {
        left.why = secret::masked(&left.why);
    }
    report
}

/// The host's bank as a run and the intake have it: it banks nothing under
/// a key that is millpond's own, and removes nothing there.
struct OthersBank(FolderBank);

impl Bank for OthersBank {
    fn bank(
        &mut self,
        key: &Key,
        files: &[RawFile],
        whole_excerpt: Option<&str>,
    ) -> Result<String, Refusal> {
        if is_own(key.as_str()) {
            return Err(Refusal(not_theirs(key.as_str())));
        }
        self.0.bank(key, files, whole_excerpt)
    }

    fn discard(&mut self, key: &Key) {
        if !is_own(key.as_str()) {
            self.0.discard(key);
        }
    }
}

/// The inbox take writes through: each capture one event of the drive's
/// store, formed and checked at the head, so the store's inbox holds at
/// most one capture per key, whatever writes at once.
struct StoreInbox<'a> {
    held: &'a Held<'a>,
    keys: BTreeSet<Key>,
    machine: &'a str,
    adapter: Option<String>,
    /// The rules with no window, as [`windowless`] gives them.
    windowless: BTreeSet<String>,
}

impl TakeInbox for StoreInbox<'_> {
    /// A key that is millpond's own is never answered as held, so its line
    /// is refused whether or not the inbox holds it.
    fn holds(&self, key: &Key) -> bool {
        !is_own(key.as_str()) && self.keys.contains(key)
    }

    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal> {
        let key = taken.capture.key.as_str();
        if is_own(key) {
            return Err(Refusal(not_theirs(key)));
        }
        self.held
            .write(self.machine, &taken.capture.taken_at, |head| {
                if head.inbox.holds(&taken.capture.key) {
                    return Ok((None, Wrote::Held));
                }
                let (taken, write) = own_write(&head.inbox, taken, &self.windowless)?;
                let act = act(&taken, self.adapter.clone());
                Ok((Some(Formed { act, write }), Wrote::Taken))
            })
            .map_err(Refusal)
    }
}

/// The inbox that takes a capture of millpond's own, in one event with the
/// moves that `moves` gives of the inbox that the capture's write leaves.
struct OwnInbox<'a, M> {
    held: &'a Held<'a>,
    keys: BTreeSet<Key>,
    machine: &'a str,
    moves: M,
}

impl<M: Fn(&InboxAt, &Taken) -> Vec<NewMove>> TakeInbox for OwnInbox<'_, M> {
    fn holds(&self, key: &Key) -> bool {
        self.keys.contains(key)
    }

    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal> {
        self.held
            .write(self.machine, &taken.capture.taken_at, |head| {
                if head.inbox.holds(&taken.capture.key) {
                    return Ok((None, Wrote::Held));
                }
                let mut write = write_of(&head.inbox, taken)?;
                let refused = |why: weir_signals::Refused| why.to_string();
                let mut left = head.inbox.check(&write).map_err(refused)?;
                for new in (self.moves)(&left, taken) {
                    write
                        .files
                        .extend(left.make_move(&new).map_err(refused)?.files);
                    left = head.inbox.check(&write).map_err(refused)?;
                }
                let act = act(taken, None);
                Ok((Some(Formed { act, write }), Wrote::Taken))
            })
            .map_err(Refusal)
    }
}

/// The rules of `policy` that have no window, by name.
pub fn windowless(policy: &Policy) -> BTreeSet<String> {
    policy
        .rules()
        .iter()
        .filter(|rule| rule.window.is_none())
        .map(|rule| rule.name.clone())
        .collect()
}

/// `taken` with its join in an item of its own, where its rule is one of
/// `windowless`: weir names a rule's item for the second of the take, so
/// where `inbox` holds an item of that name the join takes the first free
/// name of `<rule>-<time>-2`, then `-3`
/// (a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict).
pub fn own_item(inbox: &InboxAt, taken: &Taken, windowless: &BTreeSet<String>) -> Taken {
    let mut own = taken.clone();
    if let Some(rule_move) = &mut own.rule_move {
        if let RuleOutcome::Join { item, .. } = &mut rule_move.outcome {
            if windowless.contains(&rule_move.rule) && inbox.item(item).is_some() {
                *item = (2..)
                    .map(|n| format!("{item}-{n}"))
                    .find(|name| inbox.item(name).is_none())
                    .expect("an inbox holds finitely many items");
            }
        }
    }
    own
}

/// `taken` as [`own_item`] gives it, and its write at `head`. weir's take
/// joins a capture into its rule's open item, whatever name it is handed, so
/// a capture whose rule is one of `windowless` is formed on the tip that
/// `head` leaves once each open item of that rule is closed. The write holds
/// none of those closes, which stay the tick's, and is one that `head` takes.
pub fn own_write(
    head: &InboxAt,
    taken: &Taken,
    windowless: &BTreeSet<String>,
) -> Result<(Taken, Write), String> {
    let own = own_item(head, taken, windowless);
    let rule = match &own.rule_move {
        Some(rule_move) if windowless.contains(&rule_move.rule) => &rule_move.rule,
        _ => {
            let write = write_of(head, &own)?;
            return Ok((own, write));
        }
    };
    let mut tip = head.clone();
    while let Some(open) = tip.rule_item(rule) {
        let close = tip
            .close_rule_item(&open.item.item, &own.capture.taken_at)
            .map_err(|refused| refused.to_string())?;
        tip = tip.check(&close).map_err(|refused| refused.to_string())?;
    }
    let write = write_of(&tip, &own)?;
    Ok((own, write))
}

/// The write of `taken` at `head`: weir's take of the capture with its
/// rule's wait taken off. weir's take keeps no rule's wait in the inbox's
/// layout, and millpond keeps the wait as its own row, in the take's event
/// (a-rules-soak-waits-as-a-row-in-millpond), so the capture, its own
/// signal and the wait land in one write
/// (a-capture-its-own-signal-and-a-rules-move-land-in-one-write).
pub fn write_of(head: &InboxAt, taken: &Taken) -> Result<Write, String> {
    let laid = Taken {
        rule_wait: None,
        ..taken.clone()
    };
    head.take(&laid).map_err(|refused| refused.to_string())
}

/// The act of taking `taken`, by a run of `adapter` or by the intake, each
/// part as weir's take hands it and none formed by millpond: its key; the
/// join its rule's move makes, of the move's own signal, where it makes
/// one; and the rule's wait, where a rule waits in place of its move
/// (a-rules-soak-waits-as-a-row-in-millpond).
pub fn act(taken: &Taken, adapter: Option<String>) -> Act {
    let join = taken.rule_move.as_ref().and_then(|rule_move| {
        let RuleOutcome::Join { item, .. } = &rule_move.outcome else {
            return None;
        };
        Some(Join {
            signal: rule_move.signal.to_string(),
            window: item.clone(),
            rule: rule_move.rule.clone(),
        })
    });
    let wait = taken.rule_wait.as_ref().map(|wait| Wait {
        signal: wait.signal.to_string(),
        rule: wait.rule.clone(),
        until: wait.until.clone(),
    });
    Act::Take {
        key: taken.capture.key.to_string(),
        adapter,
        join,
        wait,
    }
}

/// The settings that `read` holds.
pub(crate) fn settings_of(read: &Read) -> Result<Settings, String> {
    Settings::read(
        read.settings
            .as_ref()
            .map(|recorded| recorded.text.as_str()),
    )
}

/// What a take needs of its host.
pub struct Taker<'a> {
    pub inbox: &'a Inbox,
    pub stores: &'a Stores,
    pub machine: &'a str,
    /// The limit a command named, in place of the settings'.
    pub limit: Option<usize>,
}

impl Taker<'_> {
    /// The settings at the head of the drive's store.
    pub fn settings(&self) -> Result<Settings, String> {
        settings_of(&self.stores.read(&self.inbox.drive)?)
    }

    /// The settings of the drive's store read from its source, as
    /// [`Stores::read_from_source`] reads it, for a command that acts on
    /// what others wrote: the host's copy then holds what the cloud held,
    /// so the command's later reads of it find that too.
    pub fn settings_from_source(&self) -> Result<Settings, String> {
        settings_of(&self.stores.read_from_source(&self.inbox.drive)?)
    }

    /// Takes `lines` through the drive's store, held for the take alone,
    /// as [`Taker::take_lines_in`] takes them.
    pub fn take_lines(
        &self,
        lines: &[String],
        raw_dir: Option<&Path>,
        came_in: CameIn,
    ) -> Result<Report, String> {
        let held = self.stores.hold(&self.inbox.drive)?;
        let report = self.take_lines_in(&held, lines, raw_dir, came_in);
        held.shut();
        report
    }

    /// Takes `lines` through the drive's store `held`, which the caller
    /// holds and shuts, and this host's bank, the keys the head holds
    /// before the take held, the policy of the settings at that head read
    /// in each capture's write where it stands.
    pub fn take_lines_in<L: AsRef<str>>(
        &self,
        held: &Held,
        lines: &[L],
        raw_dir: Option<&Path>,
        came_in: CameIn,
    ) -> Result<Report, String> {
        // What this take brings is news to the drive's rules, so the host has
        // begun before it.
        state::begin(&self.inbox.state, clock::now())?;
        let head = held.read()?;
        let settings = Settings::read(head.settings.as_ref().map(|r| r.text.as_str()))?;
        let adapter = match &came_in {
            CameIn::Run(name) => Some(name.clone()),
            _ => None,
        };
        let mut inbox = StoreInbox {
            held,
            keys: head.inbox.keys().cloned().collect(),
            machine: self.machine,
            adapter,
            windowless: windowless_of(&settings),
        };
        let mut bank = OthersBank(FolderBank {
            root: self.inbox.bank.clone(),
        });
        let limit = self.limit.unwrap_or(settings.limit);
        let how = take_with(&settings, self.machine, limit, came_in)?;
        Ok(take(lines, raw_dir, &how, &mut inbox, &mut bank))
    }

    /// Takes `line`, one capture of millpond's own, through the drive's
    /// store `held`, which the caller holds and shuts. No policy reads it,
    /// so no rule moves its signal, and its words are cut only at millpond's
    /// own limit. The moves that `moves` gives of the inbox that the
    /// capture's write leaves land in the capture's one event. Answers
    /// whether the capture is taken or its key was held.
    pub fn take_own(
        &self,
        held: &Held,
        line: &str,
        moves: impl Fn(&InboxAt, &Taken) -> Vec<NewMove>,
    ) -> Result<Wrote, String> {
        let mut inbox = OwnInbox {
            held,
            keys: held.read()?.inbox.keys().cloned().collect(),
            machine: self.machine,
            moves,
        };
        let mut bank = FolderBank {
            root: self.inbox.bank.clone(),
        };
        let how = Take::new(self.machine, clock::offset(), LIMIT, CameIn::Intake)
            .map_err(|error| error.to_string())?;
        let report = take([line], None, &how, &mut inbox, &mut bank);
        match report.refused.first() {
            Some(refused) => Err(refused.reason.clone()),
            None if report.held > 0 => Ok(Wrote::Held),
            None => Ok(Wrote::Taken),
        }
    }

    /// The import of `lines` as one event, formed and checked at the head:
    /// a line that is no import line, that holds a secret or whose key is
    /// millpond's own refused by its number, and each capture the import refuses by its line; an import that takes no
    /// capture commits nothing.
    pub fn import(&self, lines: &[String]) -> Result<Report, String> {
        let mut told = Report::default();
        let mut refused = Vec::new();
        let mut captures: Vec<ImportedCapture> = Vec::new();
        let mut line_of = Vec::new();
        for (n, line) in (1..).zip(lines) {
            if let Some(held) = secret::in_import_line(line) {
                told.hold_back(n, held);
                continue;
            }
            match read_import_line(line) {
                Ok(read) => {
                    let capture: ImportedCapture = read.into();
                    if is_own(&capture.key) {
                        refused.push(Refused {
                            line: n,
                            key: Some(capture.key.clone()),
                            reason: not_theirs(&capture.key),
                        });
                        continue;
                    }
                    captures.push(capture);
                    line_of.push(n);
                }
                Err(malformed) => refused.push(Refused {
                    line: n,
                    key: malformed.key.clone(),
                    reason: malformed.to_string(),
                }),
            }
        }
        let now = clock::offset();
        let held = self.stores.hold(&self.inbox.drive)?;
        let report = held.write(self.machine, &clock::stamp(), |head| {
            let done = head
                .inbox
                .import(&captures, self.machine, now)
                .map_err(|refused| refused.to_string())?;
            let keys: Vec<String> = done.report.written.iter().map(Key::to_string).collect();
            let formed = done.write.filter(|_| !keys.is_empty()).map(|write| Formed {
                act: Act::Import { keys },
                write,
            });
            Ok((formed, done.report))
        })?;
        held.shut();
        for refusal in report.refused {
            let line = captures
                .iter()
                .position(|capture| capture.key == refusal.key)
                .map_or(0, |at| line_of[at]);
            refused.push(Refused {
                line,
                key: Some(refusal.key),
                reason: format!("`{}` {}", refusal.field, refusal.why),
            });
        }
        told.of.refused.extend(refused);
        told.of.refused.sort_by_key(|refusal| refusal.line);
        told.of.taken = report.written;
        told.of.held = report.held;
        Ok(told.finish(true))
    }
}

/// The take of a host, given the keeper's policy where it stands and has
/// rules; a refused policy runs no rule.
pub(crate) fn take_with(
    settings: &Settings,
    machine: &str,
    limit: usize,
    came_in: CameIn,
) -> Result<Take, String> {
    let take = Take::new(machine, clock::offset(), limit, came_in).map_err(|e| e.to_string())?;
    Ok(match &settings.keeper {
        Ok(keeper) if !keeper.policy.rules().is_empty() => {
            take.with_policy(keeper.policy.clone(), keeper.people.clone(), clock::zone())
        }
        _ => take,
    })
}

/// The rules with no window that a take with `settings` runs: none where the
/// policy is refused.
pub(crate) fn windowless_of(settings: &Settings) -> BTreeSet<String> {
    settings
        .keeper
        .as_ref()
        .map(|keeper| windowless(&keeper.policy))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use jiff::tz::TimeZone;
    use serde_json::json;
    use time::format_description::well_known::Rfc3339;
    use time::OffsetDateTime;
    use weir_policy::People;

    use super::*;
    use crate::store::drive::local;
    use crate::store::fixture::{line, FAMILY, ITEM, KEY};
    use crate::store::Scratch;

    /// The rule of keeper-policy's scenarios: a patch is updated once the
    /// installation `production` has run it for a day.
    const POINT_RELEASES: &str = r#"
[[rules]]
name = "point-releases"
match = { all = [
  { level = ["patch"] },
  { installation = "production", soak_time = "1d" },
] }
kind = "update"
repository = "acme/web"
priority = "low"
"#;

    /// The key of zod 3.23.10's release, on which `point-releases` waits.
    const ZOD: &str = "release/npm/zod/3.23.10";

    /// zod 3.23.10's release, a patch, whose offer states the soak of
    /// `production` since 09:00 on 2026-12-14.
    fn zod() -> String {
        json!({"capture": {
            "key": ZOD,
            "source": "release",
            "event_at": "2026-12-14T08:30:00Z",
            "title": "zod 3.23.10",
            "url": "https://www.npmjs.com/package/zod/v/3.23.10",
            "soaks": {"production": "2026-12-14T09:00:00Z"},
            "excerpt": {
                "text": "## zod v3.23.10\n\n- Fix a regression in z.union\n",
                "kind": "ask",
                "asserted_by": "colinhacks/zod",
                "assertion": "zod 3.23.10 is released.",
                "subjects": ["release", "zod"],
                "argues_with": ["package.json"],
                "position": "release notes",
            },
            "facts": {"identity": "pkg:npm/zod", "level": "patch", "version": "3.23.10"},
        }})
        .to_string()
    }

    /// Takes `lines` into the drive `local`'s store of `scratch` as weir's
    /// take on deneb hands them at `at`, by `came_in`, with the policy
    /// `policy` where one is given, through the store's own inbox.
    fn take_at(
        scratch: &Scratch,
        lines: &[String],
        at: &str,
        came_in: CameIn,
        policy: Option<&str>,
    ) -> Report {
        let held = scratch.stores.hold(&local()).unwrap();
        let head = held.read().unwrap();
        let adapter = match &came_in {
            CameIn::Run(name) => Some(name.clone()),
            _ => None,
        };
        let mut inbox = StoreInbox {
            held: &held,
            keys: head.inbox.keys().cloned().collect(),
            machine: "deneb",
            adapter,
            windowless: policy
                .map(|text| windowless(&Policy::read(text).unwrap()))
                .unwrap_or_default(),
        };
        let mut bank = FolderBank {
            root: scratch.dir.path().join("bank"),
        };
        let at = OffsetDateTime::parse(at, &Rfc3339).unwrap();
        let mut how = Take::new("deneb", at, 8192, came_in).unwrap();
        if let Some(text) = policy {
            how = how.with_policy(
                Policy::read(text).unwrap(),
                People::read(text).unwrap(),
                TimeZone::UTC,
            );
        }
        let report = take(lines, None, &how, &mut inbox, &mut bank);
        held.shut();
        assert!(report.refused.is_empty(), "{report:?}");
        report
    }

    /// Each event of the drive `local`'s store of `scratch`, by its name,
    /// with its arguments.
    fn acts(scratch: &Scratch) -> Vec<(String, Value)> {
        let held = scratch.stores.hold(&local()).unwrap();
        let acts = held.acts().unwrap();
        held.shut();
        acts.into_iter()
            .map(|(_, name, args)| (name, args))
            .collect()
    }

    /// The text the event `args` carries for the place `place`.
    fn records_at<'a>(args: &'a Value, place: &str) -> Option<&'a str> {
        args["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|record| record["place"] == place)
            .and_then(|record| record["text"].as_str())
    }

    fn taker<'a>(scratch: &'a Scratch, inbox: &'a Inbox) -> Taker<'a> {
        Taker {
            inbox,
            stores: &scratch.stores,
            machine: "deneb",
            limit: None,
        }
    }

    fn inbox(scratch: &Scratch) -> Inbox {
        Inbox {
            drive: local(),
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        }
    }

    #[test]
    fn a_capture_lands_once_by_key_in_one_event() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let lines = [line("sluice", "0.97.0")];
        let first = taker.take_lines(&lines, None, CameIn::Intake).unwrap();
        assert_eq!(first.taken.len(), 1, "{first:?}");
        assert_eq!(first.taken[0].as_str(), KEY);
        assert_eq!(scratch.events(), ["v1.CaptureTaken"]);
        let read = scratch.stores.read(&local()).unwrap();
        assert!(read.inbox.holds(&Key::parse(KEY).unwrap()));
    }

    /// A take with no policy is one `v1.CaptureTaken` with no adapter and
    /// no join, wait or answer, its capture's record `weir-capture/2`
    /// (a-rules-soak-waits-as-a-row-in-millpond).
    #[test]
    fn a_take_with_no_rule_has_no_join_wait_or_answer() {
        let scratch = Scratch::new();
        take_at(
            &scratch,
            &[line("sluice", "0.97.0")],
            "2026-11-19T10:03:00Z",
            CameIn::Intake,
            None,
        );
        let acts = acts(&scratch);
        let [(name, args)] = acts.as_slice() else {
            panic!("one event: {acts:?}");
        };
        assert_eq!(name, "v1.CaptureTaken");
        assert_eq!(args["key"], KEY);
        assert_eq!(args["host"], "deneb");
        assert_eq!(args["adapter"], Value::Null);
        assert_eq!(args["join"], Value::Null);
        assert_eq!(args["wait"], Value::Null);
        assert_eq!(args["answers"], Value::Null);
        let capture = records_at(args, &format!("inbox/captures/{KEY}/capture.rec")).unwrap();
        assert!(capture.starts_with("format: weir-capture/2\n"), "{capture}");
    }

    /// A run's take that the family's rule joins names the adapter and the
    /// join of the capture's own signal into the rule's item, with no wait
    /// and no answer.
    #[test]
    fn a_take_whose_rule_joins_names_its_own_signal() {
        let scratch = Scratch::new();
        take_at(
            &scratch,
            &[line("sluice", "0.97.0")],
            "2026-11-19T10:03:00Z",
            CameIn::Run("releases".into()),
            Some(FAMILY),
        );
        let acts = acts(&scratch);
        let (name, args) = &acts[0];
        assert_eq!(name, "v1.CaptureTaken");
        assert_eq!(args["adapter"], "releases");
        assert_eq!(
            args["join"],
            json!({"signal": format!("{KEY}#1"), "window": ITEM, "rule": "family"})
        );
        assert_eq!(args["wait"], Value::Null);
        assert_eq!(args["answers"], Value::Null);
    }

    /// A patch taken before production's soak has passed lands with no
    /// move: one write, one `v1.CaptureTaken`, carries the capture, its own
    /// signal and the rule's wait of that signal on `point-releases`,
    /// holding at the soak's end; the event names no join and no answer,
    /// the inbox holds the capture and its signal, its moves record no move
    /// of that signal, and no item lists it (keeper-policy, "A point
    /// release before its soak has passed";
    /// a-rules-soak-waits-as-a-row-in-millpond,
    /// a-capture-its-own-signal-and-a-rules-move-land-in-one-write).
    #[test]
    fn a_take_whose_rule_waits_names_its_wait_and_no_move() {
        let scratch = Scratch::new();
        let report = take_at(
            &scratch,
            &[zod()],
            "2026-12-14T09:05:00Z",
            CameIn::Intake,
            Some(POINT_RELEASES),
        );
        assert_eq!(report.taken, [Key::parse(ZOD).unwrap()], "{report:?}");
        let acts = acts(&scratch);
        let [(name, args)] = acts.as_slice() else {
            panic!("one event: {acts:?}");
        };
        assert_eq!(name, "v1.CaptureTaken");
        let capture = records_at(args, &format!("inbox/captures/{ZOD}/capture.rec")).unwrap();
        assert!(capture.starts_with("format: weir-capture/2\n"), "{capture}");
        let signals = records_at(args, &format!("inbox/captures/{ZOD}/signals.rec")).unwrap();
        assert!(signals.contains(&format!("signal: {ZOD}#1\n")), "{signals}");
        assert_eq!(
            args["wait"],
            json!({
                "signal": format!("{ZOD}#1"),
                "rule": "point-releases",
                "until": "2026-12-15T09:00:00Z",
            })
        );
        assert_eq!(args["join"], Value::Null);
        assert_eq!(args["answers"], Value::Null);
        assert_eq!(records_at(args, "inbox/moves/moves.rec"), None, "{args}");
        let read = scratch.stores.read(&local()).unwrap();
        assert!(read.inbox.holds(&Key::parse(ZOD).unwrap()));
        let moves = read.inbox.files().get("inbox/moves/moves.rec");
        assert!(
            moves.is_none_or(|moves| !moves.contains(&format!("signal: {ZOD}#1\n"))),
            "{moves:?}"
        );
        assert!(
            crate::items::names(&read.inbox).is_empty(),
            "{:?}",
            crate::items::names(&read.inbox)
        );
    }

    #[test]
    fn a_held_key_commits_nothing() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let lines = [line("sluice", "0.97.0")];
        taker.take_lines(&lines, None, CameIn::Intake).unwrap();
        let again = taker.take_lines(&lines, None, CameIn::Intake).unwrap();
        assert!(again.taken.is_empty(), "{again:?}");
        assert_eq!(again.held, 1);
        assert_eq!(scratch.events(), ["v1.CaptureTaken"]);
    }

    #[test]
    fn a_runs_capture_names_its_adapter() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let lines = [line("sluice", "0.97.0")];
        taker
            .take_lines(&lines, None, CameIn::Run("releases".into()))
            .unwrap();
        let held = scratch.stores.hold(&local()).unwrap();
        let acts = held.acts().unwrap();
        assert_eq!(acts[0].2["adapter"], "releases");
    }

    /// The key of an act that says an update was taken, as a source could
    /// offer one.
    const ACT: &str = "updates/taken/20261219T101030Z/family-20261219T101000Z";

    /// The key of a line of updates that wait.
    const WAITS: &str = "updates/waits/20261219T101030Z/family-20261219T101000Z";

    /// A run's line under `updates` is refused, naming its key and that
    /// millpond alone writes there, whether or not the inbox holds the key;
    /// its raw file is not banked, what is banked there stays, and the next
    /// line is taken (intake, "An adapter offers an act").
    #[test]
    fn a_line_under_updates_is_refused_and_banks_nothing() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let raw = tempfile::tempdir().unwrap();
        std::fs::write(raw.path().join("act.json"), "{}").unwrap();
        let mut offered: Value = serde_json::from_str(&line("sluice", "0.97.0")).unwrap();
        offered["capture"]["key"] = json!(ACT);
        offered["capture"]["raw"] = json!(["act.json"]);
        let lines = [offered.to_string(), line("sluice", "0.97.0")];
        let run = |lines: &[String]| {
            taker
                .take_lines(lines, Some(raw.path()), CameIn::Run("releases".into()))
                .unwrap()
        };
        let report = run(&lines);
        assert_eq!(report.taken, [Key::parse(KEY).unwrap()]);
        let [refused] = report.refused.as_slice() else {
            panic!("one refusal: {report:?}");
        };
        assert_eq!((refused.line, refused.key.as_deref()), (1, Some(ACT)));
        assert!(refused.reason.contains(ACT), "{}", refused.reason);
        assert!(
            refused.reason.contains("millpond alone writes"),
            "{}",
            refused.reason
        );
        assert!(!inbox.bank.join("updates").exists(), "the line was banked");

        let held = scratch.stores.hold(&local()).unwrap();
        let own = own_line(ACT);
        assert_eq!(
            taker.take_own(&held, &own, |_, _| Vec::new()).unwrap(),
            Wrote::Taken
        );
        held.shut();
        let banked = inbox.bank.join(ACT);
        std::fs::create_dir_all(&banked).unwrap();
        let again = run(&lines[..1]);
        assert_eq!((again.held, again.refused.len()), (0, 1), "{again:?}");
        assert!(banked.exists(), "a refused line removed what was banked");
        assert_eq!(scratch.events(), ["v1.CaptureTaken", "v1.CaptureTaken"]);
    }

    /// A key under `updates` is millpond's own in any case of its letters,
    /// since a disk that folds case keeps `Updates/` and `updates/` as one
    /// folder of the bank, and `\u{17f}` as an `s` (intake, "Another case of
    /// letters").
    #[test]
    fn a_key_under_updates_in_any_case_is_millponds_own() {
        for first in ["updates", "Updates", "UPDATES", "uPdAtEs", "update\u{17f}"] {
            assert!(is_own(&format!("{first}/taken/x")), "{first}");
        }
        for first in ["update", "updates-of", "release"] {
            assert!(!is_own(&format!("{first}/updates/x")), "{first}");
        }
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let mut offered: Value = serde_json::from_str(&line("sluice", "0.97.0")).unwrap();
        offered["capture"]["key"] = json!(ACT.replacen("updates", "Updates", 1));
        let report = taker(&scratch, &inbox)
            .take_lines(&[offered.to_string()], None, CameIn::Intake)
            .unwrap();
        assert_eq!((report.taken.len(), report.refused.len()), (0, 1));
        assert!(scratch.events().is_empty());
    }

    /// An import under `updates` is refused by its line, and the import of
    /// the other line stands (intake, "An import of a line").
    #[test]
    fn an_import_under_updates_is_refused() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let import = |key: &str| {
            json!({"import": {
                "capture": {"key": key, "source": "release", "event_at": "2026-12-19T09:58:00Z", "title": key},
                "came_in": "import:partition-x",
                "signals": [],
                "moves": [],
            }})
            .to_string()
        };
        let report = taker.import(&[import(WAITS), import(KEY)]).unwrap();
        assert_eq!(report.taken, [Key::parse(KEY).unwrap()]);
        let [refused] = report.refused.as_slice() else {
            panic!("one refusal: {report:?}");
        };
        assert_eq!((refused.line, refused.key.as_deref()), (1, Some(WAITS)));
        assert!(
            refused.reason.contains("millpond alone writes"),
            "{}",
            refused.reason
        );
        let read = scratch.stores.read(&local()).unwrap();
        assert!(!read.inbox.holds(&Key::parse(WAITS).unwrap()));
    }

    /// A capture of millpond's own under `key`, its own signal an ask.
    fn own_line(key: &str) -> String {
        json!({"capture": {
            "key": key,
            "source": "millpond",
            "event_at": "2026-12-19T10:10:30Z",
            "title": "Updates of ~/Code/web wait for you",
            "excerpt": {
                "text": "Each later one waits here until you take it.",
                "kind": "ask",
                "asserted_by": "millpond",
                "assertion": "Updates of ~/Code/web wait.",
                "subjects": ["updates"],
                "argues_with": [],
                "position": "words",
            },
        }})
        .to_string()
    }

    /// A rule that matches the source `millpond` moves no signal of a
    /// capture of millpond's own, and a second take of its key is held
    /// (update-limit, "A rule that matches every capture").
    #[test]
    fn an_own_capture_is_read_by_no_rule() {
        let scratch = Scratch::new();
        let settings = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "all"
match = { source = "millpond" }
kind = "design"
repository = "~/Code/millpond"
priority = "normal"
"#;
        let held = scratch.stores.hold(&local()).unwrap();
        crate::settings::record(&held, "local", settings, "deneb", "2026-12-19T09:00:00Z").unwrap();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        for wrote in [Wrote::Taken, Wrote::Held] {
            assert_eq!(
                taker.take_own(&held, &own_line(WAITS), |_, _| Vec::new()),
                Ok(wrote)
            );
        }
        let read = held.read().unwrap();
        held.shut();
        assert!(crate::items::names(&read.inbox).is_empty());
        let unmoved: Vec<String> = read
            .inbox
            .unmoved()
            .iter()
            .map(|unmoved| unmoved.signal.signal.to_string())
            .collect();
        assert_eq!(unmoved, [format!("{WAITS}#1")]);
        assert_eq!(scratch.events(), ["v1.SettingsSet", "v1.CaptureTaken"]);
    }

    /// The moves that a caller adds, of another capture's signal and of the
    /// capture's own, are in the capture's one event.
    #[test]
    fn an_own_capture_carries_moves_in_one_event() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let held = scratch.stores.hold(&local()).unwrap();
        taker
            .take_own(&held, &own_line(WAITS), |_, _| Vec::new())
            .unwrap();
        let answered = |of: &str, by: &str, taken: &Taken| NewMove {
            signal: weir_capture::SignalId::new(Key::parse(of).unwrap(), 1),
            word: "answered".into(),
            target: by.into(),
            note: None,
            by: "deneb".into(),
            at: taken.capture.taken_at.clone(),
            replaces: None,
        };
        taker
            .take_own(&held, &own_line(ACT), |_, taken| {
                vec![answered(WAITS, ACT, taken), answered(ACT, WAITS, taken)]
            })
            .unwrap();
        let read = held.read().unwrap();
        held.shut();
        let acts = acts(&scratch);
        assert_eq!(acts.len(), 2, "{acts:?}");
        let moves = records_at(&acts[1].1, "inbox/moves/moves.rec").unwrap();
        assert_eq!(moves.matches("move: answered\n").count(), 2, "{moves}");
        assert_eq!(read.inbox.moves().len(), 2);
        assert!(read.inbox.unmoved().is_empty());
        assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
    }

    #[test]
    fn an_import_of_held_keys_commits_nothing() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch);
        let taker = taker(&scratch, &inbox);
        let lines = [serde_json::json!({"import": {
            "capture": {"key": KEY, "source": "release", "event_at": "2026-11-19T09:58:00Z", "title": "sluice 0.97.0"},
            "came_in": "import:partition-x",
            "signals": [],
            "moves": [],
        }})
        .to_string()];
        let first = taker.import(&lines).unwrap();
        assert_eq!(first.taken.len(), 1, "{first:?}");
        assert_eq!(scratch.events(), ["v1.CapturesImported"]);
        let again = taker.import(&lines).unwrap();
        assert!(again.taken.is_empty(), "{again:?}");
        assert_eq!(again.held, 1);
        assert_eq!(scratch.events(), ["v1.CapturesImported"]);
    }

    /// keeper-policy's rule with no window, which updates each repository
    /// that a version is offered to.
    const BUMPS: &str = r#"
[[rules]]
name = "acme-bumps"
match = { source = "release" }
kind = "update"
priority = "normal"
"#;

    /// The release of the npm package `package` at `version`, offered to
    /// `acme/web`.
    fn offered(package: &str, version: &str) -> String {
        json!({"capture": {
            "key": format!("release/npm/{package}/{version}"),
            "source": "release",
            "event_at": "2026-12-24T09:58:00Z",
            "title": format!("{package} {version}"),
            "excerpt": {
                "text": format!("## {package} v{version}\n"),
                "kind": "ask",
                "asserted_by": package,
                "assertion": format!("{package} {version} is released."),
                "subjects": ["release", package],
                "argues_with": ["package.json"],
                "position": "release notes",
            },
            "facts": {
                "identity": format!("pkg:npm/{package}"),
                "version": version,
                "offered_to": ["acme/web"],
            },
        }})
        .to_string()
    }

    /// Each item of `scratch`'s drive `local`, by name, with its signals.
    fn items_of(scratch: &Scratch) -> Vec<(String, Vec<String>)> {
        let inbox = scratch.stores.read(&local()).unwrap().inbox;
        let names: BTreeSet<String> = crate::items::names(&inbox).into_iter().collect();
        names
            .into_iter()
            .map(|name| {
                let signals = inbox.item_signals(&name);
                let signals = signals.iter().map(|id| id.to_string()).collect();
                (name, signals)
            })
            .collect()
    }

    /// Two versions of one run are two items of a rule with no window, each
    /// with the one signal, and each take's event names its own (keeper-policy,
    /// "Two versions in one run").
    #[test]
    fn own_items_for_two_captures_of_one_run() {
        let scratch = Scratch::new();
        take_at(
            &scratch,
            &[offered("lodash", "4.17.21"), offered("zod", "3.23.10")],
            "2026-12-24T10:10:03Z",
            CameIn::Run("releases".into()),
            Some(BUMPS),
        );
        let (first, second) = (
            "acme-bumps-20261224T101003Z",
            "acme-bumps-20261224T101003Z-2",
        );
        assert_eq!(
            items_of(&scratch),
            [
                (first.into(), vec!["release/npm/lodash/4.17.21#1".into()]),
                (second.into(), vec!["release/npm/zod/3.23.10#1".into()]),
            ]
        );
        let joined: Vec<Value> = acts(&scratch)
            .iter()
            .map(|(_, args)| args["join"]["window"].clone())
            .collect();
        assert_eq!(joined, [first, second]);
    }

    #[test]
    fn own_items_take_the_first_free_name() {
        let scratch = Scratch::new();
        take_at(
            &scratch,
            &[
                offered("lodash", "4.17.21"),
                offered("zod", "3.23.10"),
                offered("astro", "5.1.0"),
            ],
            "2026-12-24T10:10:03Z",
            CameIn::Intake,
            Some(BUMPS),
        );
        let names: Vec<String> = items_of(&scratch)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(
            names,
            [
                "acme-bumps-20261224T101003Z",
                "acme-bumps-20261224T101003Z-2",
                "acme-bumps-20261224T101003Z-3",
            ]
        );
    }

    /// A capture that lands while the rule's item before it is still open,
    /// no tick having closed it, makes its own item too.
    #[test]
    fn own_items_for_two_runs_before_a_tick() {
        let scratch = Scratch::new();
        for (package, version, at) in [
            ("lodash", "4.17.21", "2026-12-24T10:10:03Z"),
            ("zod", "3.23.10", "2026-12-24T10:10:40Z"),
        ] {
            let lines = [offered(package, version)];
            take_at(&scratch, &lines, at, CameIn::Intake, Some(BUMPS));
        }
        assert_eq!(
            items_of(&scratch),
            [
                (
                    "acme-bumps-20261224T101003Z".into(),
                    vec!["release/npm/lodash/4.17.21#1".into()]
                ),
                (
                    "acme-bumps-20261224T101040Z".into(),
                    vec!["release/npm/zod/3.23.10#1".into()]
                ),
            ]
        );
        // Each stays open, for the tick to close.
        let inbox = scratch.stores.read(&local()).unwrap().inbox;
        for name in crate::items::names(&inbox) {
            assert_eq!(inbox.item(&name).unwrap().item.closed_at, None, "{name}");
        }
    }

    #[test]
    fn own_items_leave_a_rule_with_a_window_alone() {
        let scratch = Scratch::new();
        take_at(
            &scratch,
            &[offered("lodash", "4.17.21"), offered("zod", "3.23.10")],
            "2026-12-24T10:10:03Z",
            CameIn::Intake,
            Some(&format!("{BUMPS}window = \"*/10 * * * *\"\n")),
        );
        let items = items_of(&scratch);
        assert_eq!(items.len(), 1, "{items:?}");
        assert_eq!(items[0].0, "acme-bumps-20261224T102000Z");
        assert_eq!(items[0].1.len(), 2, "{items:?}");
    }
}
