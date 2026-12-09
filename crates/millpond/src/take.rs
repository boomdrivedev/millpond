//! Taking lines: weir's seven steps, from checking a line to recording
//! the run, through an inbox that commits each capture as one event of the
//! drive's store, formed and checked at the head of the host's copy, and
//! the host's bank, with the keeper's policy read in each capture's write
//! where it stands; and the import, one event of weir's import. The store
//! is held for the lines of one take alone, after the adapter's process has
//! ended (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::BTreeSet;
use std::path::Path;

use weir_capture::{
    read_import_line, take, CameIn, Inbox as TakeInbox, Key, Refusal, Refused, Report, RuleOutcome,
    Take, Taken, Wrote,
};
use weir_signals::ImportedCapture;

use crate::bank::FolderBank;
use crate::clock;
use crate::host::Inbox;
use crate::settings::Settings;
use crate::store::hold::Held;
use crate::store::open::Stores;
use crate::store::write::{Act, Formed, Join};

/// The inbox take writes through: each capture one event of the drive's
/// store, formed and checked at the head, so the store's inbox holds at
/// most one capture per key, whatever writes at once.
struct StoreInbox<'a> {
    held: &'a Held<'a>,
    keys: BTreeSet<Key>,
    machine: &'a str,
    adapter: Option<String>,
}

impl TakeInbox for StoreInbox<'_> {
    fn holds(&self, key: &Key) -> bool {
        self.keys.contains(key)
    }

    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal> {
        let act = act(taken, self.adapter.clone());
        self.held
            .write(self.machine, &taken.capture.taken_at, |head| {
                if head.inbox.holds(&taken.capture.key) {
                    return Ok((None, Wrote::Held));
                }
                let write = head
                    .inbox
                    .take(taken)
                    .map_err(|refused| refused.to_string())?;
                Ok((Some(Formed { act, write }), Wrote::Taken))
            })
            .map_err(Refusal)
    }
}

/// The act of taking `taken`, by a run of `adapter` or by the intake: its
/// key, and the join its rule's move makes, where it makes one.
pub fn act(taken: &Taken, adapter: Option<String>) -> Act {
    let join = taken.rule_move.as_ref().and_then(|rule_move| {
        let RuleOutcome::Join { item, .. } = &rule_move.outcome else {
            return None;
        };
        Some(Join {
            signal: format!("{}#1", taken.capture.key),
            item: item.clone(),
            rule: rule_move.rule.clone(),
        })
    });
    Act::Take {
        key: taken.capture.key.to_string(),
        adapter,
        join,
    }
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
        let read = self.stores.read(&self.inbox.drive)?;
        Settings::read(
            read.settings
                .as_ref()
                .map(|recorded| recorded.text.as_str()),
        )
    }

    /// Takes `lines` through the drive's store and this host's bank, the
    /// keys the head holds before the take held, the policy of the
    /// settings at that head read in each capture's write where it stands.
    pub fn take_lines(
        &self,
        lines: &[String],
        raw_dir: Option<&Path>,
        came_in: CameIn,
    ) -> Result<Report, String> {
        let held = self.stores.hold(&self.inbox.drive)?;
        let head = held.read()?;
        let settings = Settings::read(head.settings.as_ref().map(|r| r.text.as_str()))?;
        let adapter = match &came_in {
            CameIn::Run(name) => Some(name.clone()),
            _ => None,
        };
        let mut inbox = StoreInbox {
            held: &held,
            keys: head.inbox.keys().cloned().collect(),
            machine: self.machine,
            adapter,
        };
        let mut bank = FolderBank {
            root: self.inbox.bank.clone(),
        };
        let limit = self.limit.unwrap_or(settings.limit);
        let how = take_with(&settings, self.machine, limit, came_in)?;
        let report = take(lines, raw_dir, &how, &mut inbox, &mut bank);
        held.shut();
        Ok(report)
    }

    /// The import of `lines` as one event, formed and checked at the head:
    /// a line that is no import line refused by its number, and each
    /// capture the import refuses by its line; an import that takes no
    /// capture commits nothing.
    pub fn import(&self, lines: &[String]) -> Result<Report, String> {
        let mut refused = Vec::new();
        let mut captures: Vec<ImportedCapture> = Vec::new();
        let mut line_of = Vec::new();
        for (n, line) in (1..).zip(lines) {
            match read_import_line(line) {
                Ok(read) => {
                    captures.push(read.into());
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
        refused.sort_by_key(|refusal| refusal.line);
        Ok(Report {
            taken: report.written,
            held: report.held,
            refused,
            ..Report::default()
        }
        .finish(true))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::drive::local;
    use crate::store::fixture::{line, KEY};
    use crate::store::Scratch;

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
}
