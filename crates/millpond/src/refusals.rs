//! The starts that flume refused: when each is tried again, and the one line
//! in the Inbox that says why a repository's work stands.
//!
//! A start is tried again a minute after its first refusal, and each time
//! after twice as long, up to an hour, so a refusal that lasts asks flume a
//! few times and not each minute. The times lie with this host's state of the
//! drive, since this host's flume refused; where they are lost the next tick
//! tries at once.
//!
//! The line and its answer are captures of millpond's own, keyed
//! `updates/refused/<time>/<item>` and `updates/resumed/<time>/<item>`, the
//! answer by its line's time and item. A line is open while the inbox holds
//! no capture under its answer's key. A repository has one line, whatever the
//! number of its starts that flume refused. A repository that flume refuses and
//! takes in turn has one line in a day: after a line of the day before, a new
//! one opens only once a start has stood refused for about an hour.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::{SignedDuration, Timestamp};
use serde_json::json;
use weir_capture::Key;
use weir_signals::InboxAt;

use crate::clock;
use crate::send::expand;
use crate::starts::Start;
use crate::state;
use crate::take::{Taker, OWN};
use crate::updates::{answer_both, is_millponds, shown, stated, MILLPOND, REPOSITORY};

/// How long the first refusal of a start holds it.
const FIRST: SignedDuration = SignedDuration::from_mins(1);

/// The longest that a refusal holds a start.
const LONGEST: SignedDuration = SignedDuration::from_hours(1);

/// How long after a repository's last line a refusal that does not last opens
/// no other.
const QUIET: SignedDuration = SignedDuration::from_hours(24);

/// How much of flume's words a line shows.
const SHOWN: usize = 500;

/// The refusals of one start since it was last taken: how many, and when the
/// last was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub times: u32,
    pub at: Timestamp,
}

impl Refusal {
    /// How long this refusal holds its start.
    fn holds_for(&self) -> SignedDuration {
        // Six doublings of a minute pass an hour.
        let doublings = self.times.saturating_sub(1).min(6);
        (FIRST * 2_i32.pow(doublings)).min(LONGEST)
    }

    /// Whether the start has stood refused so often that its distance is the
    /// longest, which is a little over an hour after its first refusal.
    fn lasts(&self) -> bool {
        self.holds_for() == LONGEST
    }
}

/// The refusals of a drive's starts on this host, each by its item and its
/// repository as the start writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refusals(BTreeMap<(String, String), Refusal>);

impl Refusals {
    /// What `dir`, the folder of the drive's files on this host, keeps.
    pub fn read(dir: &Path) -> Refusals {
        Refusals(state::refusals(dir))
    }

    /// Keeps these in `dir`, whole, where they are not what it keeps.
    pub fn keep(&self, dir: &Path) -> Result<(), String> {
        if state::refusals(dir) == self.0 {
            return Ok(());
        }
        state::keep_refusals(dir, &self.0)
    }

    /// Whether a refusal holds `start` at `now`. A clock that was set back
    /// holds none.
    pub fn hold(&self, start: &Start, now: Timestamp) -> bool {
        let key = (start.item.clone(), start.repository.clone());
        self.0.get(&key).is_some_and(|refusal| {
            let since = now.duration_since(refusal.at);
            !since.is_negative() && since < refusal.holds_for()
        })
    }

    /// Counts a refusal of `start` at `now`.
    pub fn refused(&mut self, start: &Start, now: Timestamp) {
        let key = (start.item.clone(), start.repository.clone());
        let refusal = self.0.entry(key).or_insert(Refusal { times: 0, at: now });
        refusal.times = refusal.times.saturating_add(1);
        refusal.at = now;
    }

    /// Whether `start` has stood refused for about an hour.
    pub fn lasts(&self, start: &Start) -> bool {
        let key = (start.item.clone(), start.repository.clone());
        self.0.get(&key).is_some_and(Refusal::lasts)
    }

    /// Forgets `start`, which flume took.
    pub fn took(&mut self, start: &Start) {
        self.0
            .remove(&(start.item.clone(), start.repository.clone()));
    }

    /// Each item with a refusal of a start that is none of `owed` any more. A
    /// tick then forgets it, and answers its repository's line.
    pub fn settled(&self, owed: &[Start]) -> Vec<String> {
        self.0
            .keys()
            .filter(|(item, repository)| !is_owed(owed, item, repository))
            .map(|(item, _)| item.clone())
            .collect()
    }

    /// Forgets each refusal of a start that is none of `owed` any more.
    pub fn forget_settled(&mut self, owed: &[Start]) {
        self.0
            .retain(|(item, repository), _| is_owed(owed, item, repository));
    }

    /// The folder of each repository with a start that stands refused.
    fn folders(&self) -> BTreeSet<PathBuf> {
        self.0
            .keys()
            .map(|(_, repository)| expand(repository))
            .collect()
    }
}

fn is_owed(owed: &[Start], item: &str, repository: &str) -> bool {
    owed.iter()
        .any(|start| start.item == item && start.repository == repository)
}

/// A line: its key, its repository as it names it, and when it opened.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    key: Key,
    repository: String,
    at: Option<Timestamp>,
}

/// The first segments of a line's key.
fn refused() -> String {
    format!("{OWN}/refused/")
}

/// The key of the answer of the line `line`.
fn answer_of(line: &Key) -> Result<Key, String> {
    let rest = line.as_str().strip_prefix(&refused()).unwrap_or_default();
    Key::parse(&format!("{OWN}/resumed/{rest}")).map_err(|error| error.to_string())
}

/// Whether `line` is one that no answer of `inbox` answers.
fn is_open(inbox: &InboxAt, line: &Line) -> bool {
    answer_of(&line.key).is_ok_and(|answer| !inbox.holds(&answer))
}

/// Each line of `inbox`, open or answered. A line that is not millpond's own
/// says nothing, whatever its key.
fn lines(inbox: &InboxAt) -> Vec<Line> {
    inbox
        .keys()
        .filter(|key| key.as_str().starts_with(&refused()))
        .filter_map(|key| {
            let capture = inbox.capture(key).filter(|capture| is_millponds(capture))?;
            Some(Line {
                key: key.clone(),
                repository: stated(capture, REPOSITORY).into_iter().next()?,
                at: capture.event_at.parse().ok(),
            })
        })
        .collect()
}

/// flume's words `why` as a line shows them: on one line, cut, and none that
/// weir reads a secret in, which the store would refuse.
fn words_of(why: &str) -> String {
    let one: Vec<&str> = why.split_whitespace().collect();
    let one = one.join(" ");
    if weir_words::first_secret_in_written(&one).is_some() {
        return "its words read as a secret, so they are not shown here".into();
    }
    let mut cut: String = one.chars().take(SHOWN).collect();
    if cut.len() < one.len() {
        cut.push('…');
    }
    shown(&cut)
}

/// Whether a refusal in a repository at `now` opens a line, where `lines` are
/// the repository's, each with whether it is open: never beside an open one,
/// and within [`QUIET`] of the last one's opening only where the refusal
/// `lasts`.
fn opens(lines: &[(bool, Option<Timestamp>)], lasts: bool, now: Timestamp) -> bool {
    let recent = |at: &Option<Timestamp>| at.is_some_and(|at| now.duration_since(at) < QUIET);
    !lines
        .iter()
        .any(|(open, at)| *open || (!lasts && recent(at)))
}

/// Opens the line of `start`'s repository, whose launch flume refused for
/// `why` at `now`, where [`opens`] says so; `lasts` says whether the start has
/// stood refused for about an hour.
pub fn open_line(
    taker: &Taker,
    start: &Start,
    why: &str,
    lasts: bool,
    now: Timestamp,
) -> Result<(), String> {
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let inbox = held.read()?.inbox;
    let folder = expand(&start.repository);
    let here: Vec<(bool, Option<Timestamp>)> = lines(&inbox)
        .iter()
        .filter(|line| expand(&line.repository) == folder)
        .map(|line| (is_open(&inbox, line), line.at))
        .collect();
    if !opens(&here, lasts, now) {
        held.shut();
        return Ok(());
    }
    let name = shown(&start.repository);
    let time = now.strftime("%Y%m%dT%H%M%SZ");
    let named = format!("{}{time}/{}", refused(), start.item);
    // One item can be refused in several repositories in one second.
    let mut key = Key::parse(&named).map_err(|error| error.to_string())?;
    let mut n = 1;
    while inbox.holds(&key) {
        n += 1;
        key = Key::parse(&format!("{named}-{n}")).map_err(|error| error.to_string())?;
    }
    let text = format!(
        "The work of {} in {name} does not start: {}\n\
         millpond tries again by itself, at growing distances up to an hour. Once no work in {name} \
         stands refused, this line is answered.",
        start.item,
        words_of(why),
    );
    let capture = json!({"capture": {
        "key": key.as_str(),
        "source": MILLPOND,
        "event_at": clock::stamp_of(now),
        "title": format!("Work in {name} does not start"),
        "excerpt": {
            "text": text,
            "kind": "ask",
            "asserted_by": MILLPOND,
            "assertion": format!("flume refuses work in {name}."),
            "subjects": ["updates", name],
            "argues_with": [],
            "position": "words",
        },
        "facts": {REPOSITORY: start.repository},
    }});
    taker.take_own(&held, &capture.to_string(), |_, _| Vec::new())?;
    held.shut();
    Ok(())
}

/// Answers each open line of a repository where no start stands refused, as
/// `refusals` say, and that is none of `unknown`, the folders of those where
/// this tick could not tell. `inbox` is one that this tick read before it
/// opened any line; one that it opened stands refused still.
pub fn answer_lines(
    taker: &Taker,
    inbox: &InboxAt,
    refusals: &Refusals,
    unknown: &BTreeSet<PathBuf>,
    now: Timestamp,
) -> Result<(), String> {
    let refused = refusals.folders();
    let over: Vec<Line> = lines(inbox)
        .into_iter()
        .filter(|line| is_open(inbox, line))
        .filter(|line| {
            let folder = expand(&line.repository);
            !refused.contains(&folder) && !unknown.contains(&folder)
        })
        .collect();
    if over.is_empty() {
        return Ok(());
    }
    let held = taker.stores.hold(&taker.inbox.drive)?;
    for line in over {
        let answer = answer_of(&line.key)?;
        let name = shown(&line.repository);
        let capture = json!({"capture": {
            "key": answer.as_str(),
            "source": MILLPOND,
            "event_at": clock::stamp_of(now),
            "title": format!("No work in {name} stands refused"),
            "excerpt": {
                "text": format!("No work in {name} stands refused any more."),
                "kind": "commitment",
                "asserted_by": MILLPOND,
                "assertion": format!("No work in {name} stands refused."),
                "subjects": ["updates", name],
                "argues_with": [],
                "position": "words",
            },
            "facts": {REPOSITORY: line.repository},
        }});
        taker.take_own(&held, &capture.to_string(), |left, taken| {
            answer_both(left, taken, &line.key, &answer, taker.machine)
        })?;
    }
    held.shut();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn start(item: &str, repository: &str) -> Start {
        Start {
            item: item.into(),
            rule: "web-bumps".into(),
            kind: "update".into(),
            repository: repository.into(),
            signals: Vec::new(),
            advisories: Default::default(),
            brief: String::new(),
            params: json!([]),
            priority: 20,
        }
    }

    /// Each refusal holds its start twice as long as the one before, up to an
    /// hour, and holds no other start (rule-sends, "A refusal that lasts").
    #[test]
    fn a_start_is_tried_again_at_growing_distances() {
        let (refused, other) = (start("a", "acme/web"), start("a", "acme/api"));
        let mut refusals = Refusals::default();
        let mut now = at("2026-12-24T10:00:00Z");
        for minutes in [1, 2, 4, 8, 16, 32, 60, 60, 60] {
            assert!(!refusals.hold(&refused, now));
            refusals.refused(&refused, now);
            let tried = now + SignedDuration::from_mins(minutes);
            assert!(refusals.hold(&refused, now), "{minutes}");
            assert!(refusals.hold(&refused, tried - SignedDuration::from_secs(1)));
            assert!(!refusals.hold(&refused, tried), "{minutes}");
            assert!(!refusals.hold(&other, now));
            now = tried;
        }
        // A clock that was set back holds nothing for longer.
        assert!(!refusals.hold(&refused, at("2026-12-24T09:00:00Z")));
        refusals.took(&refused);
        assert_eq!(refusals, Refusals::default());
    }

    /// A start lasts from its seventh refusal, a little over an hour after the
    /// first, and one that flume took begins again.
    #[test]
    fn a_refusal_lasts_after_an_hour() {
        let refused = start("a", "acme/web");
        let mut refusals = Refusals::default();
        for times in 1..=8 {
            refusals.refused(&refused, at("2026-12-24T10:00:00Z"));
            assert_eq!(refusals.lasts(&refused), times >= 7, "{times}");
        }
        refusals.took(&refused);
        assert!(!refusals.lasts(&refused));
    }

    /// A repository has one line at a time, and within a day of its last line
    /// only a refusal that lasts opens another (rule-sends, "A repository that
    /// refuses and accepts in turn").
    #[test]
    fn a_repository_that_refuses_in_turn_has_one_line_in_a_day() {
        let now = at("2026-12-24T10:00:00Z");
        let (hour, day) = (at("2026-12-24T09:00:00Z"), at("2026-12-23T10:00:00Z"));
        assert!(opens(&[], false, now));
        assert!(!opens(&[(true, Some(day))], true, now));
        assert!(!opens(&[(false, Some(hour))], false, now));
        assert!(opens(&[(false, Some(hour))], true, now));
        assert!(opens(&[(false, Some(day))], false, now));
        assert!(!opens(
            &[(false, Some(day)), (false, Some(hour))],
            false,
            now
        ));
    }

    /// What a host keeps reads back, and a start that is owed no more is
    /// forgotten.
    #[test]
    fn refusals_are_kept_until_their_start_is_owed_no_more() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("d1");
        assert_eq!(Refusals::read(&folder), Refusals::default());
        let (web, api) = (start("a", "acme/web"), start("b", "~/Code/api"));
        let mut refusals = Refusals::default();
        for _ in 0..3 {
            refusals.refused(&web, at("2026-12-24T10:00:00Z"));
        }
        refusals.refused(&api, at("2026-12-24T10:01:00Z"));
        refusals.keep(&folder).unwrap();
        assert_eq!(Refusals::read(&folder), refusals);
        let owed = [api];
        assert_eq!(refusals.settled(&owed), ["a"]);
        refusals.forget_settled(&owed);
        assert!(refusals.settled(&owed).is_empty());
        assert_eq!(refusals.folders(), BTreeSet::from([expand("~/Code/api")]));
    }

    /// flume's words stand on one line, cut, with no control character, and
    /// with no secret.
    #[test]
    fn the_words_of_a_refusal_are_safe_to_show() {
        assert_eq!(words_of("no room\n  on deneb\n"), "no room on deneb");
        assert_eq!(words_of(&"é".repeat(600)).chars().count(), SHOWN + 1);
        assert!(!words_of("a\u{1b}[31mb").contains('\u{1b}'));
        let secret = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
        assert!(!words_of(&format!("token {secret} refused")).contains(&secret));
    }
}
