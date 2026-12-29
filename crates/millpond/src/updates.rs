//! The updates that a drive's rules start in a repository by themselves:
//! how many each has had in a day, whether one more starts or waits, the
//! one line in the Inbox that says so, and the act by which a person takes
//! what waits (instant-updates-have-brakes-alerts-and-an-off-switch).
//!
//! An update is an item that a rule sends to a place in a repository and
//! that holds a signal of news: of a release's capture, or of one that a run
//! of an adapter brought. A repository's starts of a
//! day are the sends of its updates on that day by UTC, less each that an
//! act names. An item that goes to several repositories is an update of each,
//! judged and counted there by itself. Both are read from the drive's store each time and kept
//! nowhere else, so a restart changes nothing and each host that keeps the
//! drive counts the same.
//!
//! The line and the act are captures of millpond's own, keyed
//! `updates/waits/<time>/<item>` and `updates/taken/<time>/<item>`, the
//! act by its line's time and item. What an act names starts by the same
//! number, so many in a repository in a day and the rest on the days after
//! with no other act, counted apart from what starts by itself.
//!
//! A line is open while the inbox holds
//! no capture under its act's key, so two hosts that take one line write
//! one key.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use serde::Serialize;
use serde_json::{json, Value};
use weir_capture::{CameIn, Capture, Key, SignalId, Taken, Wrote};
use weir_policy::Value as FactValue;
use weir_resident::store::DriveId;
use weir_signals::{InboxAt, NewMove, Word};

use crate::clock;
use crate::items;
use crate::refusals::Refusals;
use crate::send::{expand, place_of};
use crate::settings::{Keeper, UPDATES_A_DAY};
use crate::starts::{self, Start};
use crate::state;
use crate::store::kept::Kept;
use crate::store::open::Stores;
use crate::store::read::Read;
use crate::take::{Taker, OWN};

/// The source of each line and each act, which are millpond's own.
pub(crate) const MILLPOND: &str = "millpond";

/// The source of each capture of a version.
const RELEASE: &str = "release";

/// The fact by which an act names each update that it starts.
const STARTS: &str = "starts";

/// The fact by which a line and an act name their repository.
pub(crate) const REPOSITORY: &str = "repository";

/// How many updates that a person took start in one repository in a day, where
/// the settings let `number` start by themselves: as many, and the usual
/// number where they let none, so that an act starts something.
fn released_a_day(number: u64) -> u64 {
    match number {
        0 => UPDATES_A_DAY,
        number => number,
    }
}

/// How much of a text that names no advisory a tick's answer shows.
const SHOWN: usize = 60;

/// What a tick says of each text that `start` states as an advisory and that
/// is none, so a person can see why the update goes by the number.
pub fn unknown_advisories(start: &Start) -> Vec<String> {
    let unknown = start.advisories.unknown.iter();
    unknown
        .map(|text| {
            let cut: String = text.chars().take(SHOWN).collect();
            format!(
                "`{}` of {} is passed over: it is no advisory's name, such as \
                 GHSA-35jh-r3h4-6jhm or CVE-2021-23337, so the day's number decides",
                shown(&cut),
                start.item
            )
        })
        .collect()
}

/// The item of each line of `inbox`, which waited first on it.
pub fn openers(inbox: &InboxAt) -> BTreeSet<String> {
    inbox
        .keys()
        .filter(|key| key.as_str().starts_with(&waits()))
        .filter(|key| inbox.capture(key).is_some_and(is_millponds))
        .filter_map(|key| {
            let item = key.as_str().rsplit('/').next()?;
            if inbox.item(item).is_some() {
                return Some(item.to_string());
            }
            // The line of another repository in the same second.
            Some(item.rsplit_once('-')?.0.to_string())
        })
        .collect()
}

/// Each item that an act of `inbox` names.
pub fn named(inbox: &InboxAt) -> BTreeSet<String> {
    let taken = format!("{OWN}/taken/");
    inbox
        .keys()
        .filter(|key| key.as_str().starts_with(&taken))
        .filter_map(|key| inbox.capture(key))
        .filter(|capture| is_millponds(capture))
        .flat_map(|capture| stated(capture, STARTS))
        .collect()
}

/// The day of `at`, by UTC.
fn day(at: Timestamp) -> Date {
    at.to_zoned(TimeZone::UTC).date()
}

/// The first segments of a line's key, `updates/waits/`.
fn waits() -> String {
    format!("{OWN}/waits/")
}

/// The key of the act that takes the line `line`.
fn act_of(line: &Key) -> Result<Key, String> {
    let rest = line.as_str().strip_prefix(&waits()).unwrap_or_default();
    Key::parse(&format!("{OWN}/taken/{rest}")).map_err(|error| error.to_string())
}

/// Whether `capture` is one that millpond took as its own: of the source
/// `millpond`, by no run and no import. A host refuses every other writer a
/// key under `updates/`, but a store also holds what another host pushed,
/// and an older millpond there refuses none.
pub(crate) fn is_millponds(capture: &Capture) -> bool {
    capture.source == MILLPOND && capture.came_in == CameIn::Intake
}

/// Whether `capture` is news: a release, or what a run of an adapter brought.
/// A member's words are none, since a person started them.
fn is_news(capture: &Capture) -> bool {
    capture.source == RELEASE || matches!(capture.came_in, CameIn::Run(_))
}

/// The captures of `signals` that are news, in the signals' order.
fn news<'a, 's>(
    inbox: &'a InboxAt,
    signals: impl IntoIterator<Item = &'s SignalId>,
) -> Vec<&'a Capture> {
    signals
        .into_iter()
        .filter_map(|signal| inbox.capture(&signal.key))
        .filter(|capture| is_news(capture))
        .collect()
}

/// The values that `capture` states of the fact `fact`, each as text.
pub(crate) fn stated(capture: &Capture, fact: &str) -> Vec<String> {
    capture
        .facts
        .get(fact)
        .unwrap_or_default()
        .iter()
        .map(|value| match value {
            FactValue::Text(text) => text.clone(),
            other => match other.to_json() {
                serde_json::Value::String(text) => text,
                json => json.to_string(),
            },
        })
        .collect()
}

/// One version that an update brings, as its capture states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Version {
    pub identity: Option<String>,
    pub version: Option<String>,
}

/// The versions that `start` brings to its repository.
fn versions(inbox: &InboxAt, start: &Start) -> Vec<Version> {
    news(inbox, &start.signals)
        .into_iter()
        .map(|capture| Version {
            identity: stated(capture, "identity").into_iter().next(),
            version: stated(capture, "version").into_iter().next(),
        })
        .collect()
}

/// A line of updates that wait: its key, its repository as it names it,
/// and since when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub key: Key,
    pub repository: String,
    pub since: String,
}

/// A repository's starts of a day, and the repository as the first of them
/// names it.
#[derive(Clone, Debug)]
struct Starts {
    repository: String,
    count: u64,
}

/// How each repository stands, read from one inbox: its starts of the day,
/// its open line, and each update that an act of that repository named. A
/// repository is its folder, so two spellings of one folder share a count
/// and a line.
#[derive(Clone, Debug, Default)]
pub struct Standing {
    starts: BTreeMap<(PathBuf, Date), Starts>,
    /// The starts of a day that an act named.
    released: BTreeMap<(PathBuf, Date), u64>,
    taken: BTreeSet<(PathBuf, String)>,
    lines: BTreeMap<PathBuf, Line>,
}

impl Standing {
    /// How each repository stands in `inbox` on the day of `now`, by UTC.
    /// A start of an earlier day decides nothing, so none is counted. Where
    /// two hosts each opened a line of one repository, the earlier is its
    /// line until it is taken. A line or an act that is not millpond's own
    /// says nothing, whatever its key.
    pub fn read(inbox: &InboxAt, now: Timestamp) -> Standing {
        let mut standing = Standing::default();
        let taken = format!("{OWN}/taken/");
        for key in inbox.keys() {
            let Some(capture) = inbox.capture(key) else {
                continue;
            };
            if !is_millponds(capture) {
                continue;
            }
            let Some(repository) = stated(capture, REPOSITORY).into_iter().next() else {
                continue;
            };
            if key.as_str().starts_with(&taken) {
                let folder = expand(&repository);
                for item in stated(capture, STARTS) {
                    standing.taken.insert((folder.clone(), item));
                }
            } else if key.as_str().starts_with(&waits()) {
                let open = act_of(key).is_ok_and(|act| !inbox.holds(&act));
                if open {
                    standing.open(Line {
                        key: key.clone(),
                        repository,
                        since: capture.event_at.clone(),
                    });
                }
            }
        }
        let today = day(now);
        for item in items::names(inbox) {
            let Some(at) = inbox.item(&item) else {
                continue;
            };
            if at.item.rule.is_none() {
                continue;
            }
            for send in at.sends.iter().filter(|record| record.is_send()) {
                let (Some((_, _, repository)), Ok(sent_at)) =
                    (place_of(&send.target), send.sent_at.parse::<Timestamp>())
                else {
                    continue;
                };
                if day(sent_at) >= today {
                    standing.count_update(inbox, &item, repository, sent_at);
                }
            }
        }
        standing
    }

    /// Counts a start of `item` in `repository` at `at`, where it holds news:
    /// apart, where an act of that repository named it.
    pub fn count_update(&mut self, inbox: &InboxAt, item: &str, repository: &str, at: Timestamp) {
        if news(inbox, inbox.item_signals(item)).is_empty() {
            return;
        }
        let folder = expand(repository);
        if self.is_taken(&folder, item) {
            *self.released.entry((folder, day(at))).or_default() += 1;
        } else {
            self.count(repository, at);
        }
    }

    /// Counts one start of an update of `repository` at `at`.
    pub fn count(&mut self, repository: &str, at: Timestamp) {
        self.starts
            .entry((expand(repository), day(at)))
            .or_insert_with(|| Starts {
                repository: repository.to_string(),
                count: 0,
            })
            .count += 1;
    }

    /// Opens `line`, unless its repository has an open line.
    pub fn open(&mut self, line: Line) {
        self.lines.entry(expand(&line.repository)).or_insert(line);
    }

    /// The starts of the repository at `folder` on the day of `now`, by
    /// UTC.
    pub fn starts(&self, folder: &Path, now: Timestamp) -> u64 {
        self.starts
            .get(&(folder.to_path_buf(), day(now)))
            .map_or(0, |starts| starts.count)
    }

    /// The starts of the repository at `folder` on the day of `now`, by UTC,
    /// that an act named.
    fn released(&self, folder: &Path, now: Timestamp) -> u64 {
        let on = (folder.to_path_buf(), day(now));
        self.released.get(&on).copied().unwrap_or_default()
    }

    /// The open line of the repository at `folder`.
    pub fn line(&self, folder: &Path) -> Option<&Line> {
        self.lines.get(folder)
    }

    /// Whether an act of the repository at `folder` named the item `item`.
    pub fn is_taken(&self, folder: &Path, item: &str) -> bool {
        self.taken
            .contains(&(folder.to_path_buf(), item.to_string()))
    }
}

/// What [`judge`] answers of one start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judged {
    /// It starts: whether its send counts on its day, and why it did not
    /// wait where it would have.
    Start { counted: bool, said: Option<String> },
    /// It waits, on its repository's open line, or on the one that it
    /// opens.
    Wait { line: Option<Key> },
    /// An act named it, and its repository has had as many of those today as
    /// start in a day: it starts on a later day, with no other act.
    Later,
}

/// Whether `start` starts at `now`, where a repository takes `number` updates
/// in a day by itself, the first of these that holds. `inbox` is the one that
/// owes it:
///
/// 1. it is no update: it starts, uncounted;
/// 2. an act of its repository named it: it starts, uncounted, or, once as
///    many of those started that day as start in one, on a later day, unless
///    it answers an advisory;
/// 3. it answers an advisory, by the word of an adapter that the settings
///    trust for it ([`crate::advisories`]): it starts, counted, saying so where 4 or 5
///    would have held it;
/// 4. its repository's line is open: it waits on that line, whatever the
///    day, so no day begins with a burst;
/// 5. the starts of the day are at the number: it waits, and a line opens;
/// 6. else it starts, counted.
pub fn judge(
    standing: &Standing,
    inbox: &InboxAt,
    start: &Start,
    number: u64,
    now: Timestamp,
) -> Judged {
    let starts = |counted| Judged::Start {
        counted,
        said: None,
    };
    let folder = expand(&start.repository);
    if news(inbox, &start.signals).is_empty() {
        return starts(false);
    }
    if standing.is_taken(&folder, &start.item) {
        let held = standing.released(&folder, now) >= released_a_day(number);
        if held && start.advisories.answered.is_empty() {
            return Judged::Later;
        }
        return starts(false);
    }
    let line = standing.line(&folder);
    let reached = standing.starts(&folder, now) >= number;
    if !reached && line.is_none() {
        return starts(true);
    }
    let advisories = &start.advisories.answered;
    if advisories.is_empty() {
        return Judged::Wait {
            line: line.map(|line| line.key.clone()),
        };
    }
    let past = if reached {
        "past the day's number"
    } else {
        "while other updates of the repository wait"
    };
    Judged::Start {
        counted: true,
        said: Some(format!(
            "started {past}: it answers {}",
            advisories.join(", ")
        )),
    }
}

/// Each item that gives the next tick something to do at `now`, in the order
/// of [`starts::all_owed`]: each with a start that goes, or that opens its
/// repository's line. An update that waits on an open line gives a tick nothing to do
/// until a person takes the line, so it is none of them. Neither is a start
/// that a refusal of `refusals` holds, which is due again at its time. An item
/// whose refused start is owed no more is due once, so its line is answered.
pub fn due(
    inbox: &InboxAt,
    keeper: &Keeper,
    number: u64,
    now: Timestamp,
    without: &BTreeSet<String>,
    refusals: &Refusals,
) -> Vec<String> {
    let owed = starts::all_owed(inbox, keeper);
    let settled = refusals.settled(&owed);
    if owed.is_empty() {
        return settled;
    }
    let standing = Standing::read(inbox, now);
    let mut due: Vec<String> = owed
        .into_iter()
        .filter(|start| !without.contains(&start.repository))
        .filter(|start| match judge(&standing, inbox, start, number, now) {
            Judged::Start { .. } => !refusals.hold(start, now),
            Judged::Wait { line } => line.is_none(),
            Judged::Later => false,
        })
        .map(|start| start.item)
        .chain(settled)
        .collect();
    due.dedup();
    due
}

/// `count` updates, in words.
fn updates_of(count: u64) -> String {
    match count {
        1 => "1 update".to_string(),
        count => format!("{count} updates"),
    }
}

/// `text` as one word of a shell, on one line and safe to paste. A backslash
/// stands outside the quotes, since fish reads one inside them. A text with
/// a control character, which could end the line or the paste, is written as
/// `$'...'`, which bash and zsh read, with each such byte by its number.
fn quoted(text: &str) -> String {
    if !text.contains(char::is_control) {
        let text = text.replace('\\', "\0").replace('\'', r"'\''");
        return format!("'{}'", text.replace('\0', r"'\\'"));
    }
    let mut word = String::from("$'");
    for letter in text.chars() {
        match letter {
            '\'' | '\\' => word.extend(['\\', letter]),
            letter if letter.is_control() => {
                for byte in letter.to_string().bytes() {
                    word.push_str(&format!("\\x{byte:02x}"));
                }
            }
            letter => word.push(letter),
        }
    }
    word.push('\'');
    word
}

/// `text` as a sentence names it: as it is, or as [`quoted`] writes it where
/// it holds a control character, so it never makes a line of its own.
pub(crate) fn shown(text: &str) -> String {
    if text.contains(char::is_control) {
        quoted(text)
    } else {
        text.to_string()
    }
}

/// What a line opened at `now` says: that each update of `repository` waits
/// until a person takes them, the command that takes them and the one that
/// lists them, and the field that changes the number, `number`. It names no
/// version, since more can join.
fn words(drive: &str, repository: &str, number: u64, now: Timestamp) -> String {
    // A name that begins with `-` would read as an option of its own.
    let to = if repository.starts_with('-') {
        "="
    } else {
        " "
    };
    let word = quoted(repository);
    let repository = shown(repository);
    let why = match number {
        0 => format!(
            "The drive's settings let no update of {repository} start by itself. Each one waits here until you take it."
        ),
        number => format!(
            "{repository} reached {} on {} (UTC) that no person started. Each later one waits here until you take it.",
            updates_of(number),
            day(now),
        ),
    };
    format!(
        "{why}\nTo start them, at most {} a day: millpond updates --drive {drive} --take{to}{word}\nTo see them: millpond updates --drive {drive}\nTo change the number: updates_a_day in the drive's settings",
        released_a_day(number),
    )
}

/// The line that the update `start` opens at `now` on this host, one capture
/// of the drive's store, or its repository's open line where the store has
/// one by now, which another host wrote. One item can open a line in each of
/// several repositories in one second, so each takes the first free key.
pub fn open_line(
    taker: &Taker,
    start: &Start,
    number: u64,
    now: Timestamp,
) -> Result<Line, String> {
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let inbox = held.read()?.inbox;
    let repository = start.repository.as_str();
    if let Some(line) = Standing::read(&inbox, now).line(&expand(repository)) {
        return Ok(line.clone());
    }
    let time = now.strftime("%Y%m%dT%H%M%SZ");
    let named = format!("{}{time}/{}", waits(), start.item);
    let mut key = Key::parse(&named).map_err(|error| error.to_string())?;
    let mut n = 1;
    while inbox.holds(&key) {
        n += 1;
        key = Key::parse(&format!("{named}-{n}")).map_err(|error| error.to_string())?;
    }
    let line = Line {
        key,
        repository: repository.to_string(),
        since: clock::stamp_of(now),
    };
    let name = shown(repository);
    let capture = json!({"capture": {
        "key": line.key.as_str(),
        "source": MILLPOND,
        "event_at": line.since,
        "title": format!("Updates of {name} wait for you"),
        "excerpt": {
            "text": words(taker.inbox.drive.as_str(), repository, number, now),
            "kind": "ask",
            "asserted_by": MILLPOND,
            "assertion": format!("Updates of {name} wait until a person takes them."),
            "subjects": ["updates", name],
            "argues_with": [],
            "position": "words",
        },
        "facts": {REPOSITORY: repository},
    }});
    taker.take_own(&held, &capture.to_string(), |_, _| Vec::new())?;
    held.shut();
    Ok(line)
}

/// One update as the listing gives it: its item and the versions that it
/// brings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub item: String,
    pub versions: Vec<Version>,
}

impl Listed {
    fn of(inbox: &InboxAt, start: &Start) -> Listed {
        Listed {
            item: start.item.clone(),
            versions: versions(inbox, start),
        }
    }
}

/// One repository as the listing gives it.
#[derive(Clone, Debug, Serialize)]
struct RepositoryListed {
    repository: String,
    started_today: u64,
    line: Option<String>,
    since: Option<String>,
    waiting: Vec<Listed>,
    taken: Vec<Listed>,
}

/// `millpond updates`: the updates of the drive `kept` as [`answer`] gives
/// them, its store read once, and none where this host keeps no store of
/// it yet.
pub fn updates(stores: &Stores, kept: &Kept) -> Result<Value, String> {
    let began = state::began(&stores.adapters(&kept.drive));
    answer(&kept.drive, &stores.read_kept(kept)?, began, clock::now())
}

/// The updates of the drive `drive` as `read` gives them at `now` on a host
/// that began to start its work at `began`: the
/// number of the settings, and each repository with a start today, an open
/// line, an update that waits, or one that an act named and no tick has
/// sent, with each of these. Where the keeper's policy is refused no rule
/// sends anything, so no update is listed, and the answer says why.
pub fn answer(
    drive: &DriveId,
    read: &Read,
    began: Option<Timestamp>,
    now: Timestamp,
) -> Result<Value, String> {
    let settings = starts::settings_here(read, began)?;
    let number = settings.updates_a_day;
    let standing = Standing::read(&read.inbox, now);
    let mut listed: BTreeMap<PathBuf, RepositoryListed> = BTreeMap::new();
    let mut entry = |folder: PathBuf, repository: &str, add: &dyn Fn(&mut RepositoryListed)| {
        let line = standing.line(&folder);
        add(listed
            .entry(folder.clone())
            .or_insert_with(|| RepositoryListed {
                repository: line
                    .map_or(repository, |line| line.repository.as_str())
                    .to_string(),
                started_today: standing.starts(&folder, now),
                line: line.map(|line| line.key.to_string()),
                since: line.map(|line| line.since.clone()),
                waiting: Vec::new(),
                taken: Vec::new(),
            }));
    };
    for (folder, line) in &standing.lines {
        entry(folder.clone(), &line.repository, &|_| {});
    }
    for ((folder, on), start) in &standing.starts {
        if *on == day(now) {
            entry(folder.clone(), &start.repository, &|_| {});
        }
    }
    let mut refused = None;
    match &settings.keeper {
        Err(why) => refused = Some(why),
        Ok(keeper) => {
            let inbox = &read.inbox;
            for start in starts::all_owed(inbox, keeper) {
                let folder = expand(&start.repository);
                if standing.is_taken(&folder, &start.item) {
                    entry(folder, &start.repository, &|to| {
                        to.taken.push(Listed::of(inbox, &start))
                    });
                } else if let Judged::Wait { .. } = judge(&standing, inbox, &start, number, now) {
                    entry(folder, &start.repository, &|to| {
                        to.waiting.push(Listed::of(inbox, &start))
                    });
                }
            }
        }
    }
    let mut answer = json!({
        "drive": drive.as_str(),
        "updates_a_day": number,
        "repositories": listed.into_values().collect::<Vec<_>>(),
    });
    if let Some(why) = refused {
        answer["policy"] = json!({"refused": why});
    }
    Ok(answer)
}

/// What an act that takes `waiting` of `repository` says: how many updates
/// waited, and each version that they bring.
fn words_taken(inbox: &InboxAt, repository: &str, waiting: &[Start]) -> String {
    let repository = shown(repository);
    if waiting.is_empty() {
        return format!("Taken: no update of {repository} waited.");
    }
    let versions: Vec<String> = waiting
        .iter()
        .flat_map(|start| news(inbox, &start.signals))
        .map(|capture| {
            let named: Vec<String> = ["identity", "version"]
                .iter()
                .filter_map(|fact| stated(capture, fact).into_iter().next())
                .collect();
            shown(&if named.is_empty() {
                capture.key.to_string()
            } else {
                named.join(" ")
            })
        })
        .collect();
    format!(
        "Taken: {} of {repository} that waited: {}.",
        updates_of(waiting.len() as u64),
        versions.join(", ")
    )
}

/// The moves by which `answer`, a capture of millpond's own that `taken` is,
/// answers the signal of the line `line` and its own, each by the other's key
/// and each only where no move of the signal stands in `left`.
pub(crate) fn answer_both(
    left: &InboxAt,
    taken: &Taken,
    line: &Key,
    answer: &Key,
    machine: &str,
) -> Vec<NewMove> {
    [(line, answer), (answer, line)]
        .into_iter()
        .map(|(of, by)| (SignalId::new(of.clone(), 1), by))
        .filter(|(signal, _)| left.signal(signal).is_some() && left.standing(signal).is_none())
        .map(|(signal, by)| NewMove {
            signal,
            word: Word::Answered.as_str().to_string(),
            target: by.to_string(),
            note: None,
            by: machine.to_string(),
            at: taken.capture.taken_at.clone(),
            replaces: None,
        })
        .collect()
}

/// `millpond updates --take <repository>`: a person's act that takes all
/// that waits of the repository, on any host that keeps the drive. It
/// writes one capture that names each update that waits, and in the same
/// event answers the line's signal, where no move moved it, and its own. It
/// launches nothing: the ticks on the policy's host send each update named, as
/// many in a day as start by themselves, counted apart from those. Refused
/// where no line of the
/// repository is open, and where the keeper's policy is refused, since what
/// waits is then not known.
pub fn take(taker: &Taker, repository: &str) -> Result<Value, String> {
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let read = held.read()?;
    let settings = starts::settings_here(&read, state::began(&taker.inbox.state))?;
    let keeper = settings.keeper.as_ref().map_err(Clone::clone)?;
    let now = clock::now();
    let folder = expand(repository);
    let standing = Standing::read(&read.inbox, now);
    let line = standing
        .line(&folder)
        .ok_or_else(|| format!("no update of `{repository}` waits"))?;
    let act = act_of(&line.key)?;
    let waiting: Vec<Start> = starts::all_owed(&read.inbox, keeper)
        .into_iter()
        .filter(|start| expand(&start.repository) == folder)
        .filter(|start| {
            matches!(
                judge(&standing, &read.inbox, start, settings.updates_a_day, now),
                Judged::Wait { .. }
            )
        })
        .collect();
    let starts: Vec<&str> = waiting.iter().map(|start| start.item.as_str()).collect();
    let repository = line.repository.as_str();
    let name = shown(repository);
    let mut facts = json!({REPOSITORY: repository});
    if !starts.is_empty() {
        facts[STARTS] = json!(starts);
    }
    let capture = json!({"capture": {
        "key": act.as_str(),
        "source": MILLPOND,
        "event_at": clock::stamp_of(now),
        "title": format!("Updates of {name} taken"),
        "excerpt": {
            "text": words_taken(&read.inbox, repository, &waiting),
            "kind": "commitment",
            "asserted_by": taker.machine,
            "assertion": format!("The updates of {name} that waited were taken on {}.", taker.machine),
            "subjects": ["updates", name],
            "argues_with": [],
            "position": "words",
        },
        "facts": facts,
    }});
    let wrote = taker.take_own(&held, &capture.to_string(), |left, taken| {
        answer_both(left, taken, &line.key, &act, taker.machine)
    })?;
    held.shut();
    if wrote == Wrote::Held {
        return Err(format!("the updates of `{repository}` are taken already"));
    }
    Ok(json!({
        "drive": taker.inbox.drive.as_str(),
        "repository": repository,
        "line": line.key.as_str(),
        "taken_as": act.as_str(),
        "starts": starts,
    }))
}

/// What a tick held of one repository: its line, or none where the store
/// refused it or none waits on one, how many of its updates wait, and how
/// many that a person took start on a later day.
#[derive(Clone, Debug, Serialize)]
pub struct Waiting {
    pub repository: String,
    pub line: Option<String>,
    pub updates: u64,
    #[serde(skip_serializing_if = "is_none")]
    pub taken: u64,
}

fn is_none(count: &u64) -> bool {
    *count == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::Event;
    use crate::host::Inbox;
    use crate::settings::Settings;
    use crate::store::drive::local;
    use crate::store::fixture::{pass, Host};
    use crate::store::Scratch;

    /// The rules `web-bumps` and `api-bumps`, each of one repository and
    /// with no window, over the releases whose identity names `web` or
    /// `api`, and `asks`, over the palette's words; with the adapter
    /// `headwater` on deneb, trusted for advisories, and `feeds`, not.
    const RULES: &str = r#"[policy]
host = "deneb"

[adapters.headwater]
host = "deneb"
schedule = "0 * * * *"
advisories = true

[adapters.feeds]
host = "deneb"
schedule = "0 * * * *"

[priorities]
normal = 20

[[rules]]
name = "web-bumps"
match = { identity = { contains = "pkg:npm/web-" } }
kind = "update"
repository = "~/Code/web"
priority = "normal"

[[rules]]
name = "api-bumps"
match = { identity = { contains = "pkg:npm/api-" } }
kind = "update"
repository = "~/Code/api"
priority = "normal"

[[rules]]
name = "asks"
match = { source = "palette" }
kind = "design"
repository = "~/Code/web"
priority = "normal"
"#;

    /// The version `version` of the package `name` as headwater offers a
    /// release, stating `advisories` where there is one.
    fn release(name: &str, version: &str, advisories: Option<Value>) -> String {
        let mut line = json!({"capture": {
            "key": format!("release/npm/{name}/{version}"),
            "source": "release",
            "event_at": "2026-12-19T08:00:00Z",
            "title": format!("{name} {version}"),
            "excerpt": {
                "text": format!("## {name} v{version}\n"),
                "kind": "ask",
                "asserted_by": name,
                "assertion": format!("{name} {version} is released."),
                "subjects": ["release", name],
                "argues_with": ["package.json"],
                "position": "release notes",
            },
            "facts": {"identity": format!("pkg:npm/{name}"), "version": version},
        }});
        if let Some(advisories) = advisories {
            line["capture"]["facts"]["advisories"] = advisories;
        }
        line.to_string()
    }

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    /// The instant `seconds` after `from`, as an event writes it.
    fn after(from: &str, seconds: i64) -> String {
        let at = at(from) + jiff::SignedDuration::from_secs(seconds);
        at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
    }

    /// Takes `line` at `when` on `host` and closes the item of `rule` that
    /// it makes, and gives the item and its two events.
    fn closed(
        host: &mut Host,
        rule: &str,
        line: &str,
        when: &str,
    ) -> (String, Vec<(String, Value)>) {
        let take = host.take_line(line, Some(RULES), when);
        let item = format!("{rule}-{}", at(when).strftime("%Y%m%dT%H%M%SZ"));
        let close = host.close(&item, rule, when);
        (item, vec![take, close])
    }

    /// Takes `line` at `when` on `host` by a run of `adapter`, closes the
    /// item of `web-bumps` that it makes, and gives the item.
    fn closed_run(host: &mut Host, adapter: &str, line: &str, when: &str) -> String {
        host.run_line(adapter, line, Some(RULES), when);
        let item = format!("web-bumps-{}", at(when).strftime("%Y%m%dT%H%M%SZ"));
        host.close(&item, "web-bumps", when);
        item
    }

    /// Sends `item` to the repository `repository` at `when` on `host`.
    fn sent(host: &mut Host, item: &str, repository: &str, when: &str) -> (String, Value) {
        host.send(
            item,
            1,
            &format!("place:update:{item}--1:{repository}"),
            when,
        )
    }

    /// The update of the package `web-<n>`, closed on `host` and sent to
    /// `~/Code/web` at `when`.
    fn started(host: &mut Host, n: usize, when: &str) -> String {
        let line = release(&format!("web-{n}"), "1.0.0", None);
        let (item, _) = closed(host, "web-bumps", &line, when);
        sent(host, &item, "~/Code/web", when);
        item
    }

    fn keeper() -> Keeper {
        Settings::read(Some(RULES)).unwrap().keeper.unwrap()
    }

    /// The starts of `repository` in `host`'s inbox on the day of `now`.
    fn starts(host: &Host, repository: &str, now: &str) -> u64 {
        Standing::read(&host.head(), at(now)).starts(&expand(repository), at(now))
    }

    /// What [`judge`] answers of `item` at `now` in `inbox`, at `number`.
    fn judged(inbox: &InboxAt, item: &str, number: u64, now: &str) -> Judged {
        let keeper = keeper();
        let owed = starts::all_owed(inbox, &keeper);
        let start = owed
            .iter()
            .find(|start| start.item == item)
            .unwrap_or_else(|| panic!("{item} is no item to send"));
        judge(
            &Standing::read(inbox, at(now)),
            inbox,
            start,
            number,
            at(now),
        )
    }

    const COUNTED: Judged = Judged::Start {
        counted: true,
        said: None,
    };

    const UNCOUNTED: Judged = Judged::Start {
        counted: false,
        said: None,
    };

    /// The key of the line that `item` opened at 10:10:30 on 2026-12-19.
    fn line_key(item: &str) -> Key {
        Key::parse(&format!("updates/waits/20261219T101030Z/{item}")).unwrap()
    }

    /// Lays on `host` the line of `~/Code/web` that `item` opened at
    /// 10:10:30 on 2026-12-19, and gives its key.
    fn opened(host: &mut Host, item: &str) -> Key {
        let key = line_key(item);
        own(host, &key, json!({"repository": "~/Code/web"}));
        key
    }

    /// Lays on `host` the act that takes the line `line` and names
    /// `starts`.
    fn acted(host: &mut Host, line: &Key, starts: &[&str]) {
        let facts = json!({"repository": "~/Code/web", "starts": starts});
        own(host, &act_of(line).unwrap(), facts);
    }

    fn own(host: &mut Host, key: &Key, facts: Value) {
        let line = json!({"capture": {
            "key": key.as_str(),
            "source": "millpond",
            "event_at": "2026-12-19T10:10:30Z",
            "title": "Updates of ~/Code/web",
            "excerpt": {
                "text": "Each later one waits here until you take it.",
                "kind": "ask",
                "asserted_by": "millpond",
                "assertion": "Updates of ~/Code/web wait until a person takes them.",
                "subjects": ["updates"],
                "argues_with": [],
                "position": "words",
            },
            "facts": facts,
        }});
        host.take_line(&line.to_string(), None, "2026-12-19T10:10:30Z");
    }

    /// A send at the last second of 2026-12-19 by UTC and one at the first
    /// of the next day each count on their own day.
    #[test]
    fn a_send_counts_on_its_day_by_utc() {
        let mut deneb = Host::new("deneb");
        started(&mut deneb, 1, "2026-12-19T23:59:59Z");
        assert_eq!(starts(&deneb, "~/Code/web", "2026-12-19T23:59:59Z"), 1);
        started(&mut deneb, 2, "2026-12-20T00:00:00Z");
        assert_eq!(starts(&deneb, "~/Code/web", "2026-12-19T23:59:59Z"), 1);
        assert_eq!(starts(&deneb, "~/Code/web", "2026-12-20T00:00:00Z"), 1);
        assert_eq!(starts(&deneb, "~/Code/api", "2026-12-20T00:00:00Z"), 0);
    }

    /// A rule's item that holds only a member's words is no update: its
    /// send counts for nothing, and at 0 it starts all the same (update-limit,
    /// "A rule's work on something else").
    #[test]
    fn a_members_words_are_no_update() {
        let mut deneb = Host::new("deneb");
        let words = crate::store::fixture::capture_line("palette/dlv-1", "palette");
        let when = "2026-12-19T10:00:00Z";
        let (item, _) = closed(&mut deneb, "asks", &words, when);
        assert_eq!(judged(&deneb.head(), &item, 0, when), UNCOUNTED);
        sent(&mut deneb, &item, "~/Code/web", when);
        assert_eq!(starts(&deneb, "~/Code/web", when), 0);
    }

    /// Two hosts' sends of one item are one start, since the read passes
    /// over the second.
    #[test]
    fn a_second_send_passed_over_counts_once() {
        let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
        let when = "2026-12-19T10:00:00Z";
        let (item, events) = closed(
            &mut deneb,
            "web-bumps",
            &release("web-1", "1.0.0", None),
            when,
        );
        for event in &events {
            vega.sees(event);
        }
        sent(&mut deneb, &item, "~/Code/web", "2026-12-19T10:01:00Z");
        let second = sent(&mut vega, &item, "~/Code/web", "2026-12-19T10:02:00Z");
        deneb.sees(&second);
        assert_eq!(starts(&deneb, "~/Code/web", when), 1);
    }

    /// `~/Code/web` and that folder's whole path are one repository.
    #[test]
    fn two_spellings_of_one_folder_share_a_count() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        started(&mut deneb, 1, when);
        let whole = expand("~/Code/web").to_string_lossy().into_owned();
        assert_ne!(whole, "~/Code/web");
        let line = release("web-2", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, "2026-12-19T10:01:00Z");
        sent(&mut deneb, &item, &whole, "2026-12-19T10:01:00Z");
        assert_eq!(starts(&deneb, "~/Code/web", when), 2);
        assert_eq!(starts(&deneb, &whole, when), 2);
    }

    /// Below the number an update starts and counts, and at the number the
    /// next one waits and opens a line.
    #[test]
    fn the_update_past_the_number_waits_and_opens_a_line() {
        let mut deneb = Host::new("deneb");
        started(&mut deneb, 1, "2026-12-19T10:00:00Z");
        let when = "2026-12-19T10:01:00Z";
        let line = release("web-2", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        assert_eq!(judged(&deneb.head(), &item, 2, when), COUNTED);
        assert_eq!(
            judged(&deneb.head(), &item, 1, when),
            Judged::Wait { line: None }
        );
    }

    /// An open line holds the next day's update, whatever the count and the
    /// number (update-limit, "What waits stays waiting at the day's turn").
    #[test]
    fn an_open_line_holds_the_next_days_update() {
        let mut deneb = Host::new("deneb");
        let line = release("web-1", "1.0.0", None);
        let (first, _) = closed(&mut deneb, "web-bumps", &line, "2026-12-19T10:00:00Z");
        let key = opened(&mut deneb, &first);
        let next = "2026-12-20T10:00:00Z";
        let line = release("web-2", "1.0.0", None);
        let (second, _) = closed(&mut deneb, "web-bumps", &line, next);
        for item in [&first, &second] {
            assert_eq!(
                judged(&deneb.head(), item, 200, next),
                Judged::Wait {
                    line: Some(key.clone())
                }
            );
        }
        let line = release("api-1", "1.0.0", None);
        let (api, _) = closed(&mut deneb, "api-bumps", &line, next);
        assert_eq!(judged(&deneb.head(), &api, 200, next), COUNTED);
    }

    /// An update that an act names starts uncounted, before its send and
    /// after it, and the day's count decides of the next (update-limit, "Taken the
    /// next day", "More on the day of the act").
    #[test]
    fn a_taken_update_starts_uncounted() {
        let mut deneb = Host::new("deneb");
        started(&mut deneb, 1, "2026-12-19T09:00:00Z");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-2", "1.0.0", None);
        let (taken, _) = closed(&mut deneb, "web-bumps", &line, when);
        let key = opened(&mut deneb, &taken);
        acted(&mut deneb, &key, &[&taken]);
        assert_eq!(judged(&deneb.head(), &taken, 1, when), UNCOUNTED);
        sent(&mut deneb, &taken, "~/Code/web", when);
        assert_eq!(starts(&deneb, "~/Code/web", when), 1);
        let line = release("web-3", "1.0.0", None);
        let later = "2026-12-19T11:00:00Z";
        let (next, _) = closed(&mut deneb, "web-bumps", &line, later);
        assert_eq!(
            judged(&deneb.head(), &next, 1, later),
            Judged::Wait { line: None }
        );
        assert_eq!(judged(&deneb.head(), &next, 2, later), COUNTED);
    }

    /// What an act named starts by the day's number too, apart from what
    /// starts by itself, and the rest on the next day with no other act; one
    /// that answers an advisory never waits (update-limit, "What a person
    /// takes starts by the same number").
    #[test]
    fn taken_updates_start_by_the_same_number() {
        let (when, next) = ("2026-12-19T10:00:00Z", "2026-12-20T00:00:00Z");
        let mut deneb = Host::new("deneb");
        let advisory = Some(json!(["GHSA-35jh-r3h4-6jhm"]));
        let items: Vec<String> = [None, None, None, advisory]
            .into_iter()
            .enumerate()
            .map(|(n, advisories)| {
                let line = release(&format!("web-{n}"), "1.0.0", advisories);
                let at = after("2026-12-19T09:00:00Z", n as i64);
                closed_run(&mut deneb, "headwater", &line, &at)
            })
            .collect();
        let key = opened(&mut deneb, &items[0]);
        acted(
            &mut deneb,
            &key,
            &items.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        sent(&mut deneb, &items[0], "~/Code/web", when);
        let inbox = deneb.head();
        assert_eq!(judged(&inbox, &items[1], 1, when), Judged::Later);
        assert_eq!(judged(&inbox, &items[1], 2, when), UNCOUNTED);
        assert_eq!(judged(&inbox, &items[3], 1, when), UNCOUNTED);
        assert_eq!(judged(&inbox, &items[1], 1, next), UNCOUNTED);
        // At 0 an act starts as many as the usual number.
        assert_eq!(judged(&inbox, &items[1], 0, when), UNCOUNTED);
        // The act's starts take none of the day's own.
        let line = release("web-9", "1.0.0", None);
        let (own, _) = closed(&mut deneb, "web-bumps", &line, "2026-12-19T10:30:00Z");
        assert_eq!(judged(&deneb.head(), &own, 1, when), COUNTED);
        let due = |now| {
            due(
                &inbox,
                &keeper(),
                1,
                at(now),
                &BTreeSet::new(),
                &Refusals::default(),
            )
        };
        assert_eq!(due(when), [items[3].as_str()]);
        assert_eq!(due(next).len(), 3);
    }

    /// What a run of an adapter brought is news whatever its source, and a
    /// member's words are none (update-limit, "News that is no version").
    #[test]
    fn what_a_run_brought_is_news() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let words = crate::store::fixture::capture_line("palette/dlv-1", "palette");
        deneb.take_line(&words, None, when);
        let inbox = deneb.head();
        let mut capture = inbox
            .keys()
            .find_map(|key| inbox.capture(key))
            .unwrap()
            .clone();
        assert!(!is_news(&capture));
        capture.came_in = CameIn::Run("feeds".into());
        assert!(is_news(&capture));
    }

    /// An update that names an advisory starts past the number and while a
    /// line is open, says so with each advisory, and counts; below the
    /// number it says nothing (update-limit, "Past the number").
    #[test]
    fn an_advisory_starts_past_the_number_and_counts() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-1", "1.0.0", Some(json!(["GHSA-35jh-r3h4-6jhm"])));
        let item = closed_run(&mut deneb, "headwater", &line, when);
        assert_eq!(judged(&deneb.head(), &item, 50, when), COUNTED);
        let said = |said: &str| Judged::Start {
            counted: true,
            said: Some(said.into()),
        };
        assert_eq!(
            judged(&deneb.head(), &item, 0, when),
            said("started past the day's number: it answers GHSA-35jh-r3h4-6jhm")
        );
        opened(&mut deneb, "web-bumps-20261219T090000Z");
        assert_eq!(
            judged(&deneb.head(), &item, 50, when),
            said("started while other updates of the repository wait: it answers GHSA-35jh-r3h4-6jhm")
        );
        sent(&mut deneb, &item, "~/Code/web", when);
        assert_eq!(starts(&deneb, "~/Code/web", when), 1);
    }

    /// A release that states no advisories, or one of the four words that
    /// name none, waits as any other (update-limit, "Nothing said of
    /// advisories").
    #[test]
    fn each_word_for_no_advisory_waits() {
        let mut deneb = Host::new("deneb");
        let words = crate::advisories::NO_ADVISORY
            .iter()
            .map(|word| Some(json!(word)));
        for (n, advisories) in words.chain([None]).enumerate() {
            let when = after("2026-12-19T10:00:00Z", n as i64);
            let line = release(&format!("web-{n}"), "1.0.0", advisories.clone());
            let item = closed_run(&mut deneb, "headwater", &line, &when);
            assert_eq!(
                judged(&deneb.head(), &item, 0, &when),
                Judged::Wait { line: None },
                "{advisories:?}"
            );
            assert!(said_unknown(&deneb, &keeper()).is_empty());
        }
    }

    /// What a tick says of each text of `host`'s starts that names no
    /// advisory.
    fn said_unknown(host: &Host, keeper: &Keeper) -> Vec<String> {
        let owed = starts::all_owed(&host.head(), keeper);
        owed.iter().flat_map(unknown_advisories).collect()
    }

    /// A text of a trusted adapter that has no advisory's form counts as
    /// none, and is said, cut and on one line (update-limit, "A word that
    /// names no advisory").
    #[test]
    fn a_word_that_names_no_advisory_waits_and_is_said() {
        let long = format!("a\n{}", "b".repeat(200));
        for (word, shown) in [
            ("no", "`no`".to_string()),
            ("CVE-2021", "`CVE-2021`".to_string()),
            (long.as_str(), format!("`$'a\\x0a{}'`", "b".repeat(58))),
        ] {
            let mut deneb = Host::new("deneb");
            let when = "2026-12-19T10:00:00Z";
            let line = release("web-1", "1.0.0", Some(json!([word])));
            let item = closed_run(&mut deneb, "headwater", &line, when);
            assert_eq!(
                judged(&deneb.head(), &item, 0, when),
                Judged::Wait { line: None }
            );
            let said = said_unknown(&deneb, &keeper());
            assert_eq!(said.len(), 1, "{said:?}");
            let begins = format!("{shown} of {item} is passed over: it is no advisory's name");
            assert!(said[0].starts_with(&begins), "{said:?}");
        }
    }

    /// An advisory counts only by a run of an adapter that the settings trust,
    /// on the host that they name for it: not by the intake, by an adapter
    /// that they name and don't trust, by one that they don't name, or by a
    /// run of the trusted name on another computer (update-limit, "Who may
    /// say it").
    #[test]
    fn only_a_trusted_adapters_word_passes_the_number() {
        let when = "2026-12-19T10:00:00Z";
        let advisory = Some(json!(["GHSA-35jh-r3h4-6jhm"]));
        let line = release("web-1", "1.0.0", advisory);
        let starts = |host: &Host, item: &str| {
            assert!(said_unknown(host, &keeper()).is_empty());
            matches!(judged(&host.head(), item, 0, when), Judged::Start { .. })
        };
        for (host, adapter, passes) in [
            ("deneb", "headwater", true),
            ("deneb", "feeds", false),
            ("deneb", "elsewhere", false),
            ("deneb", "headwater/without-trust", false),
            ("vega", "headwater", false),
        ] {
            let mut host = Host::new(host);
            let item = closed_run(&mut host, adapter, &line, when);
            assert_eq!(starts(&host, &item), passes, "{adapter} on {}", host.name);
        }
        let mut deneb = Host::new("deneb");
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        assert!(!starts(&deneb, &item), "the intake");
    }

    /// Trust that a person gives later says nothing of what came before, and
    /// trust that they take away ends at once (update-limit, "Trust given
    /// later").
    #[test]
    fn trust_counts_from_when_it_is_given_until_it_is_taken() {
        let trusting = RULES.to_string();
        let without = RULES.replacen("advisories = true\n", "", 1);
        let set = |text: &str| {
            let args = json!({"text": text, "host": "deneb", "at": "2026-12-19T09:00:00Z"});
            ("v1.SettingsSet".to_string(), args)
        };
        let answered = |host: &Host| -> Vec<bool> {
            let settings = starts::settings_here(&host.read(), None).unwrap();
            let owed = starts::all_owed(&host.head(), &settings.keeper.unwrap());
            owed.iter()
                .map(|start| !start.advisories.answered.is_empty())
                .collect()
        };
        let advisory = || Some(json!(["CVE-2021-23337"]));
        let mut deneb = Host::new("deneb");
        deneb.sees(&set(&without));
        let line = release("web-1", "1.0.0", advisory());
        closed_run(&mut deneb, "headwater", &line, "2026-12-19T10:00:00Z");
        deneb.sees(&set(&trusting));
        assert_eq!(answered(&deneb), [false]);
        let line = release("web-2", "1.0.0", advisory());
        closed_run(&mut deneb, "headwater", &line, "2026-12-19T10:01:00Z");
        assert_eq!(answered(&deneb), [false, true]);
        deneb.sees(&set(&without));
        assert_eq!(answered(&deneb), [false, false]);
    }

    /// At 0 the first update of a day waits.
    #[test]
    fn at_0_each_update_waits() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-1", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        assert_eq!(starts(&deneb, "~/Code/web", when), 0);
        assert_eq!(
            judged(&deneb.head(), &item, 0, when),
            Judged::Wait { line: None }
        );
    }

    /// The whole text of a line at the number 50, whose repository's name a
    /// shell takes as one word (update-limit, "The words of a line").
    #[test]
    fn the_words_of_a_line() {
        let now = at("2026-12-19T10:10:30Z");
        assert_eq!(
            words("d1", "~/Code/web", 50, now),
            "~/Code/web reached 50 updates on 2026-12-19 (UTC) that no person started. Each later one waits here until you take it.\n\
             To start them, at most 50 a day: millpond updates --drive d1 --take '~/Code/web'\n\
             To see them: millpond updates --drive d1\n\
             To change the number: updates_a_day in the drive's settings"
        );
        assert!(words("d1", "~/Code/web", 1, now).starts_with("~/Code/web reached 1 update on "));
        assert_eq!(quoted("~/it's"), r"'~/it'\''s'");
    }

    /// The whole text of a line where the settings let no update start by
    /// itself (update-limit, "A drive that lets none start by itself").
    #[test]
    fn the_words_of_a_line_at_0() {
        assert_eq!(
            words("d1", "~/Code/web", 0, at("2026-12-19T10:10:30Z")),
            "The drive's settings let no update of ~/Code/web start by itself. Each one waits here until you take it.\n\
             To start them, at most 50 a day: millpond updates --drive d1 --take '~/Code/web'\n\
             To see them: millpond updates --drive d1\n\
             To change the number: updates_a_day in the drive's settings"
        );
    }

    /// The settings of [`RULES`] at the number `number`, recorded in the
    /// drive `local`'s store of `scratch`.
    fn record(scratch: &Scratch, number: u64) {
        let text = format!("updates_a_day = {number}\n{RULES}");
        let held = scratch.stores.hold(&local()).unwrap();
        crate::settings::record(&held, "local", &text, "deneb", "2026-12-19T07:00:00Z").unwrap();
        held.shut();
    }

    /// A store at two updates in a day, whose events are those of `deneb`:
    /// two updates of `~/Code/web` sent on 2026-12-19, and lodash 4.17.21's,
    /// closed at 10:10:00, on the line that it opened. Gives the item that
    /// waits.
    fn one_waits(scratch: &Scratch, deneb: &mut Host) -> String {
        record(scratch, 2);
        started(deneb, 1, "2026-12-19T09:00:00Z");
        started(deneb, 2, "2026-12-19T09:01:00Z");
        let line = release("web-lodash", "4.17.21", None);
        let (item, _) = closed(deneb, "web-bumps", &line, "2026-12-19T10:10:00Z");
        opened(deneb, &item);
        commit(scratch, &deneb.events());
        item
    }

    /// The listing of the drive `local` of `scratch` at `now`.
    fn listed(scratch: &Scratch, now: &str) -> Value {
        let read = scratch.stores.read(&local()).unwrap();
        answer(&local(), &read, None, at(now)).unwrap()
    }

    /// Two starts, a line and the version that waits, and once an act names
    /// it, the same update as taken and no line (update-limit, "What waits").
    #[test]
    fn the_list_gives_what_waits_and_what_is_taken() {
        const NOW: &str = "2026-12-19T10:11:00Z";
        let scratch = Scratch::new();
        let mut deneb = Host::new("deneb");
        let item = one_waits(&scratch, &mut deneb);
        let update = json!([{
            "item": item,
            "versions": [{"identity": "pkg:npm/web-lodash", "version": "4.17.21"}],
        }]);
        assert_eq!(
            listed(&scratch, NOW),
            json!({"drive": "local", "updates_a_day": 2, "repositories": [{
                "repository": "~/Code/web",
                "started_today": 2,
                "line": line_key(&item).as_str(),
                "since": "2026-12-19T10:10:30Z",
                "waiting": update,
                "taken": [],
            }]})
        );
        let before = deneb.events().len();
        acted(&mut deneb, &line_key(&item), &[&item]);
        commit(&scratch, &deneb.events()[before..]);
        assert_eq!(
            listed(&scratch, NOW)["repositories"],
            json!([{
                "repository": "~/Code/web",
                "started_today": 2,
                "line": null,
                "since": null,
                "waiting": [],
                "taken": update,
            }])
        );
    }

    /// `millpond updates --take <repository>` on the host `machine`, over the
    /// drive `local`'s store of `scratch`.
    fn take_on(scratch: &Scratch, machine: &str, repository: &str) -> Result<Value, String> {
        with_taker(scratch, machine, |taker| take(taker, repository))
    }

    /// What `act` answers of the drive `local`'s store of `scratch` on the
    /// host `machine`.
    fn with_taker<T>(scratch: &Scratch, machine: &str, act: impl FnOnce(&Taker) -> T) -> T {
        let inbox = Inbox {
            drive: local(),
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        };
        act(&Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine,
            limit: None,
        })
    }

    /// The last event of the drive `local`'s store of `scratch`.
    fn last(scratch: &Scratch) -> (String, Value) {
        let held = scratch.stores.hold(&local()).unwrap();
        let (_, name, args) = held.acts().unwrap().pop().unwrap();
        held.shut();
        (name, args)
    }

    /// The act is one capture taken that names the update that waits and
    /// says its version, and in the same event it answers the line's signal
    /// and its own, each by the other's key.
    #[test]
    fn the_act_names_each_update_that_waits_and_answers_both_signals() {
        let scratch = Scratch::new();
        let item = one_waits(&scratch, &mut Host::new("deneb"));
        let (line, before) = (line_key(&item), scratch.events().len());
        let act = act_of(&line).unwrap();
        assert_eq!(
            take_on(&scratch, "vega", "~/Code/web").unwrap(),
            json!({
                "drive": "local",
                "repository": "~/Code/web",
                "line": line.as_str(),
                "taken_as": act.as_str(),
                "starts": [item],
            })
        );
        assert_eq!(scratch.events().len(), before + 1);
        let (name, args) = last(&scratch);
        assert_eq!(name, "v1.CaptureTaken");
        assert_eq!(
            (&args["key"], &args["host"]),
            (&json!(act.as_str()), &json!("vega"))
        );
        assert_eq!(args["join"], Value::Null);
        let inbox = scratch.stores.read(&local()).unwrap().inbox;
        let capture = inbox.capture(&act).unwrap();
        assert_eq!(
            capture.title.as_deref(),
            Some("Updates of ~/Code/web taken")
        );
        assert_eq!(stated(capture, STARTS), [item.as_str()]);
        let signal = inbox.signal(&SignalId::new(act.clone(), 1)).unwrap();
        assert_eq!(
            signal.excerpt.trim_end(),
            "Taken: 1 update of ~/Code/web that waited: pkg:npm/web-lodash 4.17.21."
        );
        for (of, by) in [(&line, &act), (&act, &line)] {
            let (_, answered) = inbox.standing(&SignalId::new(of.clone(), 1)).unwrap();
            assert_eq!(
                (answered.word, answered.target.as_str()),
                (Word::Answered, by.as_str())
            );
            assert_eq!(answered.by, "vega");
        }
    }

    /// A move that curation made of the line's signal stays the one that
    /// stands, the line is open all the same, and the act answers its own
    /// signal alone.
    #[test]
    fn an_act_leaves_a_move_that_the_lines_signal_has() {
        let scratch = Scratch::new();
        let item = one_waits(&scratch, &mut Host::new("deneb"));
        let line = SignalId::new(line_key(&item), 1);
        // An import of no signal carries the record of the move.
        let held = scratch.stores.hold(&local()).unwrap();
        held.write("deneb", "2026-12-19T10:12:00Z", |head| {
            let write = head
                .inbox
                .make_move(&NewMove {
                    signal: line.clone(),
                    word: "drop".into(),
                    target: "read".into(),
                    note: None,
                    by: "chuck".into(),
                    at: "2026-12-19T10:12:00Z".into(),
                    replaces: None,
                })
                .map_err(|refused| refused.to_string())?;
            let act = crate::store::write::Act::Import {
                keys: vec!["note/curation/1".into()],
            };
            Ok((Some(crate::store::write::Formed { act, write }), ()))
        })
        .unwrap();
        held.shut();
        let taken = take_on(&scratch, "deneb", "~/Code/web").unwrap();
        assert_eq!(taken["starts"], json!([item]));
        let inbox = scratch.stores.read(&local()).unwrap().inbox;
        let (number, standing) = inbox.standing(&line).unwrap();
        assert_eq!((number, standing.word), (1, Word::Drop));
        let act = SignalId::new(act_of(&line.key).unwrap(), 1);
        assert_eq!(inbox.standing(&act).unwrap().1.word, Word::Answered);
    }

    /// Two hosts each take one line before either has the other's event:
    /// the read lays the first and passes over the second, its key held, and
    /// the update is one to send, taken (update-limit, "Taken twice").
    #[test]
    fn two_acts_of_one_line_are_one() {
        const NOW: &str = "2026-12-19T10:20:00Z";
        let mut deneb = Host::new("deneb");
        let (first, second) = (Scratch::new(), Scratch::new());
        let item = one_waits(&first, &mut deneb);
        record(&second, 2);
        commit(&second, &deneb.events());
        take_on(&first, "deneb", "~/Code/web").unwrap();
        take_on(&second, "vega", "~/Code/web").unwrap();
        commit(&first, &[last(&second)]);
        let read = first.stores.read(&local()).unwrap();
        let over: Vec<(&str, &str)> = read
            .passed_over
            .iter()
            .map(|over| (over.host.as_str(), over.why.as_str()))
            .collect();
        assert_eq!(over, [("vega", "its key is held")]);
        assert_eq!(judged(&read.inbox, &item, 2, NOW), UNCOUNTED);
        assert!(read
            .inbox
            .unmoved()
            .iter()
            .all(|unmoved| { !unmoved.signal.signal.to_string().starts_with("updates/") }));
    }

    /// A sort on one host moved the line's signal, and another host that had
    /// not seen it took the line: the inbox reads, the sort's move stands,
    /// and the rest of the act counts (update-limit, "Taken while a sort
    /// moves the line").
    #[test]
    fn an_act_after_a_batch_that_moved_the_line_still_reads() {
        const NOW: &str = "2026-12-19T10:20:00Z";
        let mut deneb = Host::new("deneb");
        let (first, second) = (Scratch::new(), Scratch::new());
        let item = one_waits(&first, &mut deneb);
        record(&second, 2);
        commit(&second, &deneb.events());
        let line = SignalId::new(line_key(&item), 1);
        let moved = line.to_string();
        let joins = [(moved.as_str(), "the-shop-has-one-page")];
        let sorted = deneb.pass(pass("curate--2026-12-19-a", &joins, &[], &[]), NOW);
        commit(&first, &[sorted]);
        take_on(&second, "vega", "~/Code/web").unwrap();
        commit(&first, &[last(&second)]);
        let read = first.stores.read(&local()).unwrap();
        let over: Vec<(&str, &str)> = read
            .passed_over
            .iter()
            .map(|over| (over.names.as_str(), over.why.as_str()))
            .collect();
        let named = format!("the move of {line}");
        assert_eq!(over, [(named.as_str(), "the signal has a standing move")]);
        assert_eq!(read.inbox.standing(&line).unwrap().1.word, Word::Join);
        let act = SignalId::new(act_of(&line.key).unwrap(), 1);
        assert_eq!(read.inbox.standing(&act).unwrap().1.word, Word::Answered);
        assert_eq!(judged(&read.inbox, &item, 2, NOW), UNCOUNTED);
    }

    /// An update is due while it starts or opens its repository's line. On an
    /// open line it is not, so no look starts a tick for it, until an act
    /// takes it (millpond-host, "An update that waits").
    #[test]
    fn an_update_on_an_open_line_is_not_due() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-1", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        let is_due = |host: &Host, number| {
            due(
                &host.head(),
                &keeper(),
                number,
                at(when),
                &BTreeSet::new(),
                &Refusals::default(),
            )
        };
        assert_eq!(is_due(&deneb, 50), [item.as_str()]);
        assert_eq!(is_due(&deneb, 0), [item.as_str()]);
        let key = opened(&mut deneb, &item);
        assert!(is_due(&deneb, 0).is_empty());
        assert!(crate::curation::unmoved(&deneb.head())
            .iter()
            .all(|unmoved| !unmoved.key.starts_with("updates/")));
        acted(&mut deneb, &key, &[&item]);
        assert_eq!(is_due(&deneb, 0), [item.as_str()]);
    }

    /// A start that flume refused is due again at its time and not before, and
    /// one that would open its repository's line is due all the same. Once it
    /// is owed no more it is due until a tick forgets it (millpond-host, "A
    /// start that flume refused").
    #[test]
    fn a_refused_start_is_due_at_its_time() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-1", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        let mut refusals = Refusals::default();
        refusals.refused(&starts::all_owed(&deneb.head(), &keeper())[0], at(when));
        let due_at = |host: &Host, number, now: &str| {
            let without = BTreeSet::new();
            due(
                &host.head(),
                &keeper(),
                number,
                at(now),
                &without,
                &refusals,
            )
        };
        assert!(due_at(&deneb, 50, "2026-12-19T10:00:59Z").is_empty());
        assert_eq!(due_at(&deneb, 0, "2026-12-19T10:00:59Z"), [item.as_str()]);
        assert_eq!(due_at(&deneb, 50, "2026-12-19T10:01:00Z"), [item.as_str()]);
        sent(&mut deneb, &item, "~/Code/web", when);
        assert_eq!(due_at(&deneb, 50, "2026-12-19T10:00:30Z"), [item.as_str()]);
    }

    /// A take of a repository with no open line is refused, says so and
    /// commits nothing, once its line is taken too (update-limit, "Nothing
    /// waits").
    #[test]
    fn a_repository_with_no_line_is_refused_and_commits_nothing() {
        let scratch = Scratch::new();
        one_waits(&scratch, &mut Host::new("deneb"));
        take_on(&scratch, "deneb", "~/Code/web").unwrap();
        let events = scratch.events();
        for repository in ["~/Code/api", "~/Code/web"] {
            assert_eq!(
                take_on(&scratch, "deneb", repository).unwrap_err(),
                format!("no update of `{repository}` waits")
            );
        }
        assert_eq!(scratch.events(), events);
    }

    /// A shell that writes `~/` out hands the folder's whole path, which
    /// takes the line of `~/Code/web` (update-limit, "The home folder written
    /// out").
    #[test]
    fn the_whole_path_takes_the_line() {
        let scratch = Scratch::new();
        let item = one_waits(&scratch, &mut Host::new("deneb"));
        let whole = expand("~/Code/web").to_string_lossy().into_owned();
        let taken = take_on(&scratch, "deneb", &whole).unwrap();
        assert_eq!(taken["repository"], "~/Code/web");
        assert_eq!(taken["starts"], json!([item]));
    }

    /// A drive that this host keeps no store of yet lists no repository,
    /// and the listing makes no folder (update-limit, "A drive with no
    /// store").
    #[test]
    fn a_drive_with_no_store_lists_no_repository() {
        let scratch = Scratch::new();
        let kept = Kept {
            drive: DriveId::new("d1").unwrap(),
            stored: false,
        };
        assert_eq!(
            updates(&scratch.stores, &kept).unwrap(),
            json!({"drive": "d1", "updates_a_day": 50, "repositories": []})
        );
        assert!(!scratch.stores.state.exists(), "updates made a folder");
    }

    /// The rules [`RULES`] with `web-bumps` in the repository `repository`.
    fn moved_to(repository: &str) -> Keeper {
        let text = RULES.replacen(
            "repository = \"~/Code/web\"",
            &format!("repository = {}", json!(repository)),
            1,
        );
        Settings::read(Some(&text)).unwrap().keeper.unwrap()
    }

    /// An act takes the updates of its own repository. Where the rule of one
    /// that it names sends to another repository since, that repository's
    /// day and line decide of it, and its send counts there (update-limit,
    /// "A rule changed after the act").
    #[test]
    fn a_taken_update_whose_rule_moved_is_judged_in_its_new_repository() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let line = release("web-1", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        let key = opened(&mut deneb, &item);
        acted(&mut deneb, &key, &[&item]);
        assert_eq!(judged(&deneb.head(), &item, 0, when), UNCOUNTED);
        let inbox = deneb.head();
        let keeper = moved_to("~/Code/api");
        let owed = starts::all_owed(&inbox, &keeper);
        let standing = Standing::read(&inbox, at(when));
        assert_eq!(
            judge(&standing, &inbox, &owed[0], 0, at(when)),
            Judged::Wait { line: None }
        );
        assert_eq!(judge(&standing, &inbox, &owed[0], 1, at(when)), COUNTED);
        sent(&mut deneb, &item, "~/Code/api", when);
        assert_eq!(starts(&deneb, "~/Code/api", when), 1);
    }

    /// An item of two releases of which one names an advisory answers it
    /// (update-limit, "One release of two").
    #[test]
    fn one_release_of_two_that_names_an_advisory_is_enough() {
        let mut deneb = Host::new("deneb");
        let when = "2026-12-19T10:00:00Z";
        let advisories = Some(json!(["GHSA-35jh-r3h4-6jhm"]));
        let first = release("web-1", "1.0.0", Some(json!("none")));
        deneb.run_line("headwater", &first, Some(RULES), when);
        let second = release("web-2", "1.0.0", advisories);
        deneb.run_line("headwater", &second, Some(RULES), "2026-12-19T10:00:05Z");
        let item = "web-bumps-20261219T100000Z";
        deneb.close(item, "web-bumps", "2026-12-19T10:00:10Z");
        let inbox = deneb.head();
        assert_eq!(
            versions(&inbox, &starts::all_owed(&inbox, &keeper())[0]).len(),
            2
        );
        assert_eq!(
            judged(&inbox, item, 0, when),
            Judged::Start {
                counted: true,
                said: Some("started past the day's number: it answers GHSA-35jh-r3h4-6jhm".into()),
            }
        );
    }

    /// A line and an act that another host's older millpond let a source
    /// write reach the store by its sync, and neither holds nor frees an
    /// update: each is read only of the source `millpond`, by no run and no
    /// import (update-limit, "An act that a source wrote").
    #[test]
    fn a_line_and_an_act_of_another_source_are_not_read() {
        let when = "2026-12-19T10:00:00Z";
        let forged = |key: &Key, source: &str, facts: Value| {
            json!({"capture": {
                "key": key.as_str(),
                "source": source,
                "event_at": when,
                "title": "Updates of ~/Code/web",
                "facts": facts,
            }})
            .to_string()
        };
        let mut deneb = Host::new("deneb");
        let line = release("web-1", "1.0.0", None);
        let (item, _) = closed(&mut deneb, "web-bumps", &line, when);
        let key = line_key(&item);
        let repository = json!({"repository": "~/Code/web"});
        deneb.take_line(&forged(&key, "feed", repository), None, when);
        assert_eq!(judged(&deneb.head(), &item, 1, when), COUNTED);
        let act = json!({"repository": "~/Code/web", "starts": [item]});
        deneb.take_line(&forged(&act_of(&key).unwrap(), "feed", act), None, when);
        assert_eq!(
            judged(&deneb.head(), &item, 0, when),
            Judged::Wait { line: None }
        );
    }

    /// The rule `every-bump`, which names no repository.
    const EACH: &str = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "every-bump"
match = { source = "release" }
kind = "update"
priority = "normal"
"#;

    /// The item of one version offered to `acme/web` and `acme/api`, closed
    /// at 10:00 on 2026-12-19 on `deneb`, under [`EACH`].
    fn offered_to_two(deneb: &mut Host) -> &'static str {
        const ITEM: &str = "every-bump-20261219T100000Z";
        let mut line: Value = serde_json::from_str(&release("web-1", "1.0.0", None)).unwrap();
        line["capture"]["facts"]["offered_to"] = json!(["acme/web", "acme/api"]);
        deneb.take_line(&line.to_string(), Some(EACH), "2026-12-19T10:00:00Z");
        deneb.close(ITEM, "every-bump", "2026-12-19T10:00:00Z");
        ITEM
    }

    /// One item that goes to two repositories counts in each, and is judged
    /// in each by itself (update-limit, "One version in three repositories").
    #[test]
    fn one_item_is_an_update_of_each_repository_that_it_goes_to() {
        let when = "2026-12-19T10:00:00Z";
        let mut deneb = Host::new("deneb");
        let item = offered_to_two(&mut deneb);
        sent(&mut deneb, item, "acme/web", when);
        assert_eq!(starts(&deneb, "acme/web", when), 1);
        assert_eq!(starts(&deneb, "acme/api", when), 0);
        let keeper = Settings::read(Some(EACH)).unwrap().keeper.unwrap();
        let inbox = deneb.head();
        let owed = starts::all_owed(&inbox, &keeper);
        assert_eq!(owed.len(), 1);
        assert_eq!(owed[0].repository, "acme/api");
        let standing = Standing::read(&inbox, at(when));
        assert_eq!(judge(&standing, &inbox, &owed[0], 1, at(when)), COUNTED);
        let target = format!("place:update:{item}--2:acme/api");
        deneb.send(item, 2, &target, when);
        assert_eq!(starts(&deneb, "acme/web", when), 1);
        assert_eq!(starts(&deneb, "acme/api", when), 1);
    }

    /// One item opens a line in each of two repositories in one second, each
    /// under a key of its own, and the act of one frees the item there alone
    /// (update-limit, "One version that waits in two repositories").
    #[test]
    fn one_item_waits_on_a_line_of_each_repository() {
        let scratch = Scratch::new();
        let text = format!("updates_a_day = 0\n{EACH}");
        let held = scratch.stores.hold(&local()).unwrap();
        crate::settings::record(&held, "local", &text, "deneb", "2026-12-19T07:00:00Z").unwrap();
        held.shut();
        let mut deneb = Host::new("deneb");
        let item = offered_to_two(&mut deneb);
        commit(&scratch, &deneb.events());
        let keeper = Settings::read(Some(&text)).unwrap().keeper.unwrap();
        let now = at("2026-12-19T10:10:30Z");
        let owed = starts::all_owed(&scratch.stores.read(&local()).unwrap().inbox, &keeper);
        let keys: Vec<String> = with_taker(&scratch, "deneb", |taker| {
            let open = |start| open_line(taker, start, 0, now).unwrap().key.to_string();
            owed.iter().map(open).collect()
        });
        let first = line_key(item).to_string();
        assert_eq!(keys, [first.clone(), format!("{first}-2")]);
        let act = take_on(&scratch, "vega", "acme/api").unwrap();
        assert_eq!(act["starts"], json!([item]));
        let inbox = scratch.stores.read(&local()).unwrap().inbox;
        let standing = Standing::read(&inbox, now);
        let judged: Vec<Judged> = starts::all_owed(&inbox, &keeper)
            .iter()
            .map(|start| judge(&standing, &inbox, start, 0, now))
            .collect();
        let waits = Judged::Wait {
            line: Some(line_key(item)),
        };
        assert_eq!(judged, [waits, UNCOUNTED]);
        assert_eq!(
            due(
                &inbox,
                &keeper,
                0,
                now,
                &BTreeSet::new(),
                &Refusals::default()
            ),
            [item]
        );
        // A repository that this host has no clone of is no reason to tick.
        let without = BTreeSet::from(["acme/api".to_string()]);
        assert!(due(&inbox, &keeper, 0, now, &without, &Refusals::default()).is_empty());
    }

    /// Names of a repository that a shell, a line or a terminal could read as
    /// more than a name.
    const NAMES: [&str; 8] = [
        "~/it's",
        "~/$HOME/$(touch x)/`id`",
        "~/a\\'; touch x; '",
        "~/a\nrm -rf x",
        "~/a\r\u{1b}[201~touch x\u{9b}",
        "~/a !! \"b\" *",
        "--drive",
        "~/a\\",
    ];

    /// Each command that a line shows is one line, holds no control
    /// character, and hands a shell the repository's whole name as one word
    /// (update-limit, "A name that a shell would read").
    #[test]
    fn the_command_of_a_line_is_safe_to_paste() {
        for name in NAMES {
            let text = words("d1", name, 50, at("2026-12-19T10:10:30Z"));
            assert_eq!(text.lines().count(), 4, "{text:?}");
            assert!(
                !text.chars().any(|c| c.is_control() && c != '\n'),
                "{text:?}"
            );
            let command = text
                .lines()
                .find_map(|line| line.strip_prefix("To start them, at most 50 a day: "))
                .unwrap();
            let output = std::process::Command::new("bash")
                .args([
                    "-c",
                    &format!("millpond() {{ printf '%s\\0' \"$@\"; }}; {command}"),
                ])
                .output()
                .unwrap();
            let given = String::from_utf8(output.stdout).unwrap();
            let mut words: Vec<&str> = given.split_terminator('\0').collect();
            if let Some(joined) = words[3].strip_prefix("--take=") {
                words.splice(3.., ["--take", joined]);
            }
            assert_eq!(words, ["updates", "--drive", "d1", "--take", name]);
        }
    }

    /// No backslash of a name stands inside quotes, where fish reads it and
    /// the shells of POSIX do not.
    #[test]
    fn a_quoted_name_keeps_its_backslashes_out_of_the_quotes() {
        assert_eq!(quoted("a\\'b"), r"'a'\\''\''b'");
    }

    /// A repository of each such name has a line, whose title is one line,
    /// and the act that the line names takes it.
    #[test]
    fn a_repository_of_any_name_has_a_line_and_an_act() {
        for name in NAMES {
            let scratch = Scratch::new();
            record(&scratch, 0);
            let mut deneb = Host::new("deneb");
            let line = release("web-1", "1.0.0", None);
            let (item, _) = closed(&mut deneb, "web-bumps", &line, "2026-12-19T10:00:00Z");
            commit(&scratch, &deneb.events());
            let inbox = scratch.stores.read(&local()).unwrap().inbox;
            let keeper = moved_to(name);
            let owed = starts::all_owed(&inbox, &keeper);
            let line = with_taker(&scratch, "deneb", |taker| {
                open_line(taker, &owed[0], 0, at("2026-12-19T10:10:30Z"))
            })
            .unwrap_or_else(|why| panic!("{name:?}: {why}"));
            let inbox = scratch.stores.read(&local()).unwrap().inbox;
            let title = inbox.capture(&line.key).unwrap().title.clone().unwrap();
            assert!(!title.chars().any(char::is_control), "{title:?}");
            let taken = take_on(&scratch, "deneb", name).unwrap();
            assert_eq!(taken["repository"], name);
            sent(&mut deneb, &item, name, "2026-12-19T10:20:00Z");
            assert_eq!(starts(&deneb, name, "2026-12-19T10:20:00Z"), 1, "{name:?}");
        }
    }

    /// Commits `events` to the drive `local`'s store of `scratch`, held for
    /// them alone.
    fn commit(scratch: &Scratch, events: &[(String, Value)]) {
        let held = scratch.stores.hold(&local()).unwrap();
        for (name, args) in events {
            held.commit(Event::read(name, args.clone()).unwrap())
                .unwrap();
        }
        held.shut();
    }

    /// Fifty updates of `~/Code/web` are sent in a day, some before and some
    /// after the stores are shut and opened again on the same folder: the
    /// fifty-first waits, an update of `~/Code/api` starts, and a second
    /// host's copy of the same events judges the same (update-limit, "The
    /// fifty-first in a day", "A restart between", "A second computer").
    #[test]
    fn fifty_one_in_a_day_hold_the_last_after_a_restart() {
        const AT: &str = "2026-12-19T08:00:00Z";
        const NOW: &str = "2026-12-19T12:00:00Z";
        let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
        let mut events = Vec::new();
        for n in 0..50 {
            let when = after(AT, n * 60);
            let line = release(&format!("web-{n}"), "1.0.0", None);
            let (item, made) = closed(&mut deneb, "web-bumps", &line, &when);
            events.extend(made);
            events.push(sent(&mut deneb, &item, "~/Code/web", &when));
        }
        let restart = events.len() / 2;
        let line = release("web-50", "1.0.0", None);
        let (last, made) = closed(&mut deneb, "web-bumps", &line, NOW);
        events.extend(made);
        let line = release("api-1", "1.0.0", None);
        let (api, made) = closed(&mut deneb, "api-bumps", &line, NOW);
        events.extend(made);
        for event in &events {
            vega.sees(event);
        }

        let scratch = Scratch::new();
        commit(&scratch, &events[..restart]);
        let scratch = scratch.again();
        commit(&scratch, &events[restart..]);
        let read = scratch.stores.read(&local()).unwrap();
        for inbox in [&read.inbox, &vega.head()] {
            let standing = Standing::read(inbox, at(NOW));
            assert_eq!(standing.starts(&expand("~/Code/web"), at(NOW)), 50);
            assert_eq!(judged(inbox, &last, 50, NOW), Judged::Wait { line: None });
            assert_eq!(judged(inbox, &api, 50, NOW), COUNTED);
        }
    }
}
