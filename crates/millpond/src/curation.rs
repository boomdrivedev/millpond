//! What a curation run reads of a drive's inbox and what it writes
//! (a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file).
//!
//! [`signals`] lists each signal with no standing move, with its words, for
//! one who only looks; a run's own reading is [`crate::cut`].
//! [`curate`] takes the run's one file of moves: it refuses the file whole,
//! naming each wrong entry by its list and its place, or writes its moves
//! as one `v1.BatchPassed`. What curation sorts always stands, for a signal
//! of any source, and no setting decides it. A run opens no intent and starts no work
//! (a-curation-run-opens-no-intent-and-starts-no-work): a new intent waits
//! in its batch for the tick ([`crate::intents`]).

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};
use weir_attach::KeptDrive;
use weir_capture::Capture;
use weir_signals::{InboxAt, SignalId};

use crate::boom;
use crate::clock;
use crate::events::v1;
use crate::intents::{self, Intents, IN_PROGRESS};
use crate::offers::FACT;
use crate::questions;
use crate::state;
use crate::status;
use crate::store::kept::Kept;
use crate::store::open::Stores;
use crate::store::read::{self, Batch, Read};
use crate::store::write::Pass;
use crate::tick;
use crate::updates;

/// `millpond signals --unmoved`, a plain look: the drive `kept` and
/// [`unmoved`] of its inbox, with what each batch that stands asks a member,
/// its store read once and never waited on, and none where this host keeps
/// no store of it yet. A run's own reading is
/// [`crate::cut::cut`].
pub fn signals(stores: &Stores, kept: &Kept) -> Result<Value, String> {
    let read = stores.read_kept(kept)?;
    let signals: Vec<Value> = unmoved(&read.inbox).iter().map(Unmoved::entry).collect();
    Ok(json!({
        "drive": kept.drive.as_str(),
        "signals": signals,
        "questions": questions::asked_by(&read.batches),
    }))
}

/// A signal with no standing move: its id, its capture's key, source and
/// event time, who asserted it, its excerpt, and whether its capture is
/// marked as a new intent.
pub(crate) struct Unmoved {
    signal: String,
    pub(crate) key: String,
    source: String,
    pub(crate) event_at: String,
    pub(crate) asserted_by: String,
    pub(crate) excerpt: String,
    new_intent: bool,
}

impl Unmoved {
    /// The signal's entry in the answer.
    pub(crate) fn entry(&self) -> Value {
        json!({
            "signal": self.signal,
            "source": self.source,
            "event_at": self.event_at,
            "asserted_by": self.asserted_by,
            "excerpt": self.excerpt,
            "new_intent": self.new_intent,
        })
    }
}

/// Each signal of `inbox` with no standing move, by its capture's event
/// time, compared as instants, the oldest first, then by its name. A line of
/// updates that wait is left out: a person's act alone answers it, and a sort
/// that moved its signal would hide what waits.
pub(crate) fn unmoved(inbox: &InboxAt) -> Vec<Unmoved> {
    let mut entries: Vec<(Option<Timestamp>, Unmoved)> = inbox
        .unmoved()
        .into_iter()
        .filter_map(|unmoved| {
            let signal = unmoved.signal;
            let capture = inbox.capture(&signal.signal.key)?;
            if updates::is_millponds(capture) {
                return None;
            }
            let entry = Unmoved {
                signal: signal.signal.to_string(),
                key: signal.signal.key.to_string(),
                source: capture.source.clone(),
                event_at: capture.event_at.clone(),
                asserted_by: signal.asserted_by.clone(),
                excerpt: signal.excerpt.clone(),
                new_intent: is_marked(capture),
            };
            Some((capture.event_at.parse().ok(), entry))
        })
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.signal.cmp(&b.1.signal)));
    entries.into_iter().map(|(_, entry)| entry).collect()
}

/// Whether a person marked `capture` as the start of a new intent, by the
/// fact that it states and never by its words
/// (intent-marks-a-capture-as-a-new-intent).
fn is_marked(capture: &Capture) -> bool {
    let marked = weir_policy::Value::Bool(true);
    let stated = capture.facts.get(FACT);
    stated.is_some_and(|values| values.contains(&marked))
}

/// `text` as two signals of the same words both give it: with no case, no
/// spaces and no mark that ends a sentence at its end.
fn same_words(text: &str) -> String {
    let words: String = text.split_whitespace().collect();
    words.trim_end_matches(['.', '!', '?', '…']).to_lowercase()
}

/// The six lists of a run's file, in the order that a refusal reads them.
const JOINS: &str = "joins";
const ATTACHES: &str = "attaches";
const CHORES: &str = "chores";
const OTHERS: &str = "others";
const INTENTS: &str = "intents";
const ELABORATIONS: &str = "elaborations";

/// The most characters of a run's name.
const LONGEST_RUN: usize = 200;

/// The most characters of the one line that an intent or an elaboration is
/// known by, where a file writes it. A read holds no intent to it.
const LONGEST_SUBJECT: usize = 80;

/// The most characters of a chore's repository.
const LONGEST_REPOSITORY: usize = 200;

/// One wrong entry of a run's file: its list, its place in it from 0, and
/// why it is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    list: &'static str,
    place: usize,
    why: String,
}

/// The refusal of a file for each of `wrong`, in the file's order. Entries
/// that are wrong for one same reason are named together, and it is told
/// once.
fn refusal(mut wrong: Vec<Wrong>) -> String {
    let order = |list: &str| {
        [JOINS, ATTACHES, CHORES, OTHERS, INTENTS, ELABORATIONS]
            .iter()
            .position(|named| *named == list)
    };
    wrong.sort_by_key(|entry| (order(entry.list), entry.place));
    let mut told: Vec<(String, Vec<String>)> = Vec::new();
    for Wrong { list, place, why } in wrong {
        let entry = format!("`{list}[{place}]`");
        match told.iter_mut().find(|(held, _)| *held == why) {
            Some((_, entries)) if entries.contains(&entry) => {}
            Some((_, entries)) => entries.push(entry),
            None => told.push((why, vec![entry])),
        }
    }
    let named: Vec<String> = told
        .iter()
        .map(|(why, entries)| format!("{}: {why}", entries.join(", ")))
        .collect();
    format!("the file is refused whole: {}", named.join("; "))
}

/// A curation run's file: its six lists, each entry in the form that
/// `v1.BatchPassed` gives it.
#[derive(Clone, Debug, Default)]
pub struct File {
    joins: Vec<v1::Move>,
    attaches: Vec<v1::Move>,
    chores: Vec<v1::Chore>,
    others: Vec<v1::Other>,
    intents: Vec<v1::NewIntent>,
    elaborations: Vec<v1::Elaboration>,
}

impl File {
    /// The file that `text` holds: one object of the six lists and no other
    /// key, each entry with the fields of its form and no other, and each
    /// text within its bounds. A file of another form is refused naming
    /// each place that is wrong.
    pub fn read(text: &str) -> Result<File, String> {
        let value: Value =
            serde_json::from_str(text).map_err(|error| format!("the file is no JSON: {error}"))?;
        let Value::Object(mut lists) = value else {
            return Err("the file is not one JSON object".into());
        };
        let mut wrong = Vec::new();
        let file = File {
            joins: entries(&mut lists, JOINS, &["signal", "intent"], &mut wrong)?,
            attaches: entries(&mut lists, ATTACHES, &["signal", "intent"], &mut wrong)?,
            chores: entries(
                &mut lists,
                CHORES,
                &["signal", "repository", "subject", "why", "questions"],
                &mut wrong,
            )?,
            others: entries(
                &mut lists,
                OTHERS,
                &["signal", "move", "claim", "why"],
                &mut wrong,
            )?,
            intents: entries(
                &mut lists,
                INTENTS,
                &["name", "subject", "brief"],
                &mut wrong,
            )?,
            elaborations: entries(
                &mut lists,
                ELABORATIONS,
                &["subject", "kind", "intents", "claims", "why", "questions"],
                &mut wrong,
            )?,
        };
        if let Some(key) = lists.keys().next() {
            return Err(format!(
                "the file holds `{key}`, which is none of its lists"
            ));
        }
        if wrong.is_empty() {
            wrong = file.out_of_bounds();
        }
        if wrong.is_empty() {
            Ok(file)
        } else {
            Err(refusal(wrong))
        }
    }

    /// The signal of each entry of the four lists of moves, with its list
    /// and its place in it.
    fn moved(&self) -> Vec<(&'static str, usize, &str)> {
        let signals: [(&'static str, Vec<&str>); 4] = [
            (
                JOINS,
                self.joins.iter().map(|join| join.signal.as_str()).collect(),
            ),
            (
                ATTACHES,
                self.attaches
                    .iter()
                    .map(|attach| attach.signal.as_str())
                    .collect(),
            ),
            (
                CHORES,
                self.chores
                    .iter()
                    .map(|chore| chore.signal.as_str())
                    .collect(),
            ),
            (
                OTHERS,
                self.others
                    .iter()
                    .map(|other| other.signal.as_str())
                    .collect(),
            ),
        ];
        signals
            .into_iter()
            .flat_map(|(list, signals)| {
                signals
                    .into_iter()
                    .enumerate()
                    .map(move |(place, signal)| (list, place, signal))
            })
            .collect()
    }

    /// Whether a list names an intent, so that Boom must be asked.
    fn names_an_intent(&self) -> bool {
        !(self.joins.is_empty() && self.attaches.is_empty() && self.intents.is_empty())
    }

    /// Each entry with a text that `v1.BatchPassed` takes none of, so the
    /// refusal names the entry and not the event.
    fn out_of_bounds(&self) -> Vec<Wrong> {
        let mut texts = Texts::default();
        for (list, moves) in [(JOINS, &self.joins), (ATTACHES, &self.attaches)] {
            for (place, entry) in moves.iter().enumerate() {
                texts.name(list, place, "intent", &entry.intent);
            }
        }
        for (place, chore) in self.chores.iter().enumerate() {
            texts.line(CHORES, place, "subject", &chore.subject, Some(200));
            texts.text(CHORES, place, "why", &chore.why, Some(300));
            texts.questions(CHORES, place, &chore.questions);
        }
        for (place, other) in self.others.iter().enumerate() {
            texts.text(OTHERS, place, "why", &other.why, Some(300));
            if let Some(claim) = &other.claim {
                texts.claim(OTHERS, place, "claim", claim);
            }
        }
        for (place, intent) in self.intents.iter().enumerate() {
            texts.name(INTENTS, place, "name", &intent.name);
            let subject = &intent.subject;
            texts.line(INTENTS, place, "subject", subject, Some(LONGEST_SUBJECT));
            texts.text(INTENTS, place, "brief", &intent.brief, None);
        }
        for (place, elaboration) in self.elaborations.iter().enumerate() {
            let subject = &elaboration.subject;
            texts.line(
                ELABORATIONS,
                place,
                "subject",
                subject,
                Some(LONGEST_SUBJECT),
            );
            texts.text(ELABORATIONS, place, "kind", &elaboration.kind, Some(200));
            if elaboration.kind.contains('@') {
                let why = "its `kind` names a version, and the launch picks the kind's version";
                texts.wrong(ELABORATIONS, place, why.into());
            }
            texts.text(ELABORATIONS, place, "why", &elaboration.why, Some(300));
            for (at, claim) in elaboration.claims.iter().enumerate() {
                texts.claim(ELABORATIONS, place, &format!("claims[{at}]"), claim);
            }
            texts.questions(ELABORATIONS, place, &elaboration.questions);
            if elaboration.intents.is_empty() {
                texts.wrong(ELABORATIONS, place, "its `intents` is empty".into());
            }
        }
        texts.wrong
    }
}

/// The entries of the list `list`, taken out of `lists`, each with `fields`
/// and no other. A list that is not there refuses the file; an entry out of
/// its form goes to `wrong`.
fn entries<T: DeserializeOwned>(
    lists: &mut Map<String, Value>,
    list: &'static str,
    fields: &[&str],
    wrong: &mut Vec<Wrong>,
) -> Result<Vec<T>, String> {
    let entries = match lists.remove(list) {
        Some(Value::Array(entries)) => entries,
        Some(_) => return Err(format!("the file's `{list}` is not a list")),
        None => {
            return Err(format!(
                "the file holds no `{list}`, and each of its six lists is there, empty or not"
            ))
        }
    };
    let mut read = Vec::new();
    for (place, entry) in entries.into_iter().enumerate() {
        let unknown = entry
            .as_object()
            .and_then(|entry| entry.keys().find(|key| !fields.contains(&key.as_str())));
        let unread = match unknown {
            Some(key) => vec![format!("holds `{key}`, which is no field of an entry")],
            None if !entry.is_object() => vec!["is not an object".to_string()],
            None if list == ELABORATIONS && entry.get("subject").is_none() => vec![format!(
                "it holds no `subject`: write in one line, of 1 to {LONGEST_SUBJECT} characters, \
                 what this piece of work is about"
            )],
            None => entry
                .get("questions")
                .map(questions::out_of_form)
                .unwrap_or_default(),
        };
        if unread.is_empty() {
            match serde_json::from_value(entry) {
                Ok(entry) => read.push(entry),
                Err(error) => wrong.push(Wrong {
                    list,
                    place,
                    why: error.to_string(),
                }),
            }
        }
        wrong.extend(unread.into_iter().map(|why| Wrong { list, place, why }));
    }
    Ok(read)
}

/// The check of each text of a file against the bounds of its event.
#[derive(Default)]
struct Texts {
    wrong: Vec<Wrong>,
}

impl Texts {
    fn wrong(&mut self, list: &'static str, place: usize, why: String) {
        self.wrong.push(Wrong { list, place, why });
    }

    /// Holds `text` to one character or more, and `most` at the most.
    fn text(
        &mut self,
        list: &'static str,
        place: usize,
        field: &str,
        text: &str,
        most: Option<usize>,
    ) {
        if text.is_empty() {
            self.wrong(list, place, format!("its `{field}` is empty"));
        }
        if let Some(most) = most.filter(|most| text.chars().count() > *most) {
            self.wrong(
                list,
                place,
                format!("its `{field}` is longer than {most} characters"),
            );
        }
    }

    /// Holds `text` to one line too.
    fn line(
        &mut self,
        list: &'static str,
        place: usize,
        field: &str,
        text: &str,
        most: Option<usize>,
    ) {
        self.text(list, place, field, text, most);
        if text.contains(['\n', '\r']) {
            self.wrong(list, place, format!("its `{field}` is more than one line"));
        }
    }

    /// Holds `questions` to the form of a question of curation's.
    fn questions(&mut self, list: &'static str, place: usize, questions: &[v1::CurationQuestion]) {
        for why in questions::wrong(questions) {
            self.wrong(list, place, why);
        }
    }

    /// Holds `text` to a claim at a version.
    fn claim(&mut self, list: &'static str, place: usize, field: &str, text: &str) {
        if !is_claim(text) {
            self.wrong(
                list,
                place,
                format!(
                    "its `{field}` is `{text}`, not `<name>@<version>`, a name of lowercase words \
                     and digits joined by `-` and a version of 12 lowercase hex digits"
                ),
            );
        }
    }

    /// Holds `text` to an intent's name.
    fn name(&mut self, list: &'static str, place: usize, field: &str, text: &str) {
        if !is_name(text) {
            self.wrong(
                list,
                place,
                format!("its `{field}` is `{text}`, not lowercase words and digits joined by `-`"),
            );
        }
    }
}

/// Whether `brief` quotes `signal`: it has a quoted line, which starts with
/// `> `, and it names the signal's id whole, so that `…#1` is not read in
/// `…#12`.
fn quotes(brief: &str, signal: &str) -> bool {
    let names = brief.match_indices(signal).any(|(at, _)| {
        let after = brief[at + signal.len()..].chars().next();
        !after.is_some_and(|c| c.is_ascii_digit())
    });
    names && brief.lines().any(|line| line.starts_with("> "))
}

/// Whether `text` is a name in Boom: lowercase words and digits joined by
/// `-`.
fn is_name(text: &str) -> bool {
    text.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

/// Whether `text` is a repository as `v1.BatchPassed` takes one:
/// `owner/name`, each of ASCII letters, digits, `_`, `.` and `-`, the owner
/// starting with a letter or a digit, [`LONGEST_REPOSITORY`] at the most.
fn is_repository(text: &str) -> bool {
    let sound = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    };
    text.len() <= LONGEST_REPOSITORY
        && text.split_once('/').is_some_and(|(owner, name)| {
            sound(owner) && sound(name) && owner.starts_with(|c: char| c.is_ascii_alphanumeric())
        })
}

/// Whether `text` is a claim at a version, `<name>@<version>`.
fn is_claim(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, version)| {
        is_name(name)
            && version.len() == 12
            && version
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, 'a'..='f'))
    })
}

/// What the entries of a file are checked against: the head of the drive's
/// store, Boom's intents, none where the file names no intent, and the
/// drive as the host's `host.toml` files list it, none where they do not.
pub struct Against<'a> {
    pub inbox: &'a InboxAt,
    pub batches: &'a [Batch],
    pub intents: &'a Intents,
    pub drive: Option<&'a KeptDrive>,
}

impl Against<'_> {
    /// The registered address of `repository`, which the drive may keep
    /// under an earlier name of it.
    fn registered(&self, repository: &str) -> Option<&str> {
        self.drive?
            .repositories
            .iter()
            .find(|kept| {
                std::iter::once(&kept.address)
                    .chain(&kept.was)
                    .any(|name| name.eq_ignore_ascii_case(repository))
            })
            .map(|kept| kept.address.as_str())
    }

    /// Why a chore of `repository` is refused.
    fn unregistered(&self, repository: &str) -> String {
        let kept: Vec<&str> = self
            .drive
            .iter()
            .flat_map(|drive| &drive.repositories)
            .map(|kept| kept.address.as_str())
            .collect();
        let list = if kept.is_empty() {
            "host.toml gives the drive no repository".to_string()
        } else {
            format!("the drive's repositories: {}", kept.join(", "))
        };
        format!("`{repository}` is no registered repository of the drive; {list}")
    }

    /// The state that Boom holds the intent `name` in, in words.
    fn state(&self, name: &str) -> String {
        match self.intents.state(name) {
            Some(state) => format!("Boom holds the intent `{name}` as `{state}`"),
            None => format!("Boom holds no intent `{name}`"),
        }
    }

    /// Every wrong entry of `file`, weir's refusal of a move among them,
    /// for a batch named `batch` made at `at`.
    pub fn wrong(&self, file: &File, batch: &str, at: &str) -> Vec<Wrong> {
        let mut wrong = Vec::new();
        self.wrong_signals(file, &mut wrong);
        self.wrong_moves(file, &mut wrong);
        self.wrong_marks(file, &mut wrong);
        self.wrong_intents(file, &mut wrong);
        wrong.extend(self.refused_by_weir(file, &wrong, batch, at));
        wrong
    }

    /// Each signal that the inbox does not hold, that has a standing move,
    /// or that stands in more than one entry.
    fn wrong_signals(&self, file: &File, wrong: &mut Vec<Wrong>) {
        let moved = file.moved();
        let mut places: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (list, place, signal) in &moved {
            places
                .entry(signal)
                .or_default()
                .push(format!("`{list}[{place}]`"));
        }
        for (list, place, signal) in moved {
            let id = SignalId::parse(signal);
            let held = id
                .as_ref()
                .ok()
                .and_then(|id| self.inbox.signal(id).map(|_| id));
            let why = match held {
                None => Some(format!("the inbox holds no signal `{signal}`")),
                Some(id) => self.inbox.standing(id).map(|(_, stands)| {
                    format!(
                        "the signal `{signal}` has a standing move, `{}` to `{}`",
                        stands.word, stands.target
                    )
                }),
            };
            let twice = Some(&places[signal])
                .filter(|places| places.len() > 1)
                .map(|places| {
                    format!(
                        "the signal `{signal}` stands in {}, and a signal has one move",
                        places.join(" and ")
                    )
                });
            wrong.extend(
                [why, twice]
                    .into_iter()
                    .flatten()
                    .map(|why| Wrong { list, place, why }),
            );
        }
    }

    /// Each join, attach, chore and other move whose target cannot stand.
    fn wrong_moves(&self, file: &File, wrong: &mut Vec<Wrong>) {
        let new: BTreeSet<&str> = file.intents.iter().map(|new| new.name.as_str()).collect();
        let mut add = |list, place, why| wrong.push(Wrong { list, place, why });
        for (place, join) in file.joins.iter().enumerate() {
            let name = join.intent.as_str();
            if !new.contains(name) && self.intents.state(name) != Some("proposed") {
                add(
                    JOINS,
                    place,
                    format!(
                        "{}, and a join names a new intent of the file or a proposed one",
                        self.state(name)
                    ),
                );
            }
        }
        for (place, attach) in file.attaches.iter().enumerate() {
            let name = attach.intent.as_str();
            if self.intents.state(name) != Some(IN_PROGRESS) {
                add(
                    ATTACHES,
                    place,
                    format!("{}, and an attach names one in progress", self.state(name)),
                );
            }
        }
        for (place, chore) in file.chores.iter().enumerate() {
            match self.registered(&chore.repository) {
                None => add(CHORES, place, self.unregistered(&chore.repository)),
                Some(address) if !is_repository(address) => {
                    let why = format!(
                        "host.toml gives the repository as `{address}`, and a batch takes \
                         `owner/name` of ASCII letters, digits, `_`, `.` and `-`, \
                         {LONGEST_REPOSITORY} characters at the most"
                    );
                    add(CHORES, place, why);
                }
                Some(_) => {}
            }
        }
        for (place, other) in file.others.iter().enumerate() {
            let why = match (&other.move_, &other.claim) {
                (v1::OtherMove::Drop, Some(claim)) => {
                    format!("a `drop` names no claim, and it names `{claim}`")
                }
                (v1::OtherMove::Answered, None) => "an `answered` names its claim".to_string(),
                (v1::OtherMove::Challenge, None) => "a `challenge` names its claim".to_string(),
                _ => continue,
            };
            add(OTHERS, place, why);
        }
    }

    /// Each move of a signal that a person marked as a new intent, where it
    /// neither joins a new intent of the file nor adds to an intent made
    /// from the same words (intent-marks-a-capture-as-a-new-intent). A signal
    /// that the inbox does not hold, or that has a standing move, is refused
    /// for that alone.
    fn wrong_marks(&self, file: &File, wrong: &mut Vec<Wrong>) {
        let mut passed_over: Vec<(&'static str, usize, &str)> = Vec::new();
        for (list, place, signal) in file.moved() {
            let Ok(id) = SignalId::parse(signal) else {
                continue;
            };
            let Some(held) = self.inbox.signal(&id) else {
                continue;
            };
            let marked = self.inbox.capture(&id.key).is_some_and(is_marked);
            if !marked || self.inbox.standing(&id).is_some() {
                continue;
            }
            let intent = match list {
                JOINS => file.joins[place].intent.as_str(),
                ATTACHES => file.attaches[place].intent.as_str(),
                _ => {
                    passed_over.push((list, place, signal));
                    continue;
                }
            };
            let is_new = file.intents.iter().any(|new| new.name.as_str() == intent);
            if !(list == JOINS && is_new || self.made_from(intent, &held.excerpt)) {
                passed_over.push((list, place, signal));
            }
        }
        let signals: BTreeSet<String> = passed_over
            .iter()
            .map(|(_, _, signal)| format!("`{signal}`"))
            .collect();
        let named = signals.iter().cloned().collect::<Vec<_>>().join(", ");
        let why = if signals.len() == 1 {
            format!(
                "the signal {named} was captured as a new intent, and no intent was made from \
                 the same words: give it a new intent of its own"
            )
        } else {
            format!(
                "the signals {named} were each captured as a new intent, and no intent was made \
                 from the same words: give each a new intent of its own"
            )
        };
        wrong.extend(passed_over.into_iter().map(|(list, place, _)| Wrong {
            list,
            place,
            why: why.clone(),
        }));
    }

    /// Whether the inbox holds a signal of the intent `name` with the same
    /// words as `text`.
    fn made_from(&self, name: &str, text: &str) -> bool {
        let words = same_words(text);
        let signals = self.inbox.item_signals(name).into_iter();
        signals
            .filter_map(|id| self.inbox.signal(id))
            .any(|signal| same_words(&signal.excerpt) == words)
    }

    /// Each new intent whose name is held already, that no join names,
    /// whose brief does not quote each signal joined into it, or that is not
    /// in one elaboration, and each elaboration that names an intent which
    /// is not new in the file and which no attach of the file names, or one
    /// in progress that an elaboration names already.
    fn wrong_intents(&self, file: &File, wrong: &mut Vec<Wrong>) {
        let mut add = |list, place, why| wrong.push(Wrong { list, place, why });
        for (place, new) in file.intents.iter().enumerate() {
            let name = new.name.as_str();
            let batch = self.batches.iter().find(|batch| {
                let mut held = batch.passed.intents.iter();
                held.any(|held| held.name.as_str() == name)
            });
            if self.intents.state(name).is_some() {
                let why = format!("{}, and a new intent takes a new name", self.state(name));
                add(INTENTS, place, why);
            } else if let Some(batch) = batch {
                let why = format!(
                    "the batch `{}` holds the new intent `{name}` already",
                    batch.passed.batch.as_str()
                );
                add(INTENTS, place, why);
            }
            if let Some(first) = file.intents[..place]
                .iter()
                .position(|held| held.name.as_str() == name)
            {
                let why = format!("`intents[{first}]` holds the name `{name}` already");
                add(INTENTS, place, why);
            }
            let joined: BTreeSet<&str> = file
                .joins
                .iter()
                .filter(|join| join.intent.as_str() == name)
                .map(|join| join.signal.as_str())
                .collect();
            if joined.is_empty() {
                add(INTENTS, place, format!("no join names the intent `{name}`"));
            }
            for signal in joined {
                if !quotes(&new.brief, signal) {
                    let why = format!(
                        "the brief of `{name}` does not quote the signal `{signal}`: \
                         it gives the words after `> ` and a line with the signal's id"
                    );
                    add(INTENTS, place, why);
                }
            }
            let covered = file
                .elaborations
                .iter()
                .flat_map(|elaboration| &elaboration.intents)
                .filter(|held| held.as_str() == name)
                .count();
            if covered != 1 {
                let many = match covered {
                    0 => "no elaboration".to_string(),
                    _ => format!("{covered} places of the elaborations"),
                };
                let why = format!("the intent `{name}` stands in {many}, and a new one in one");
                add(INTENTS, place, why);
            }
        }
        let new: BTreeSet<&str> = file.intents.iter().map(|new| new.name.as_str()).collect();
        let attached: BTreeSet<&str> = file
            .attaches
            .iter()
            .map(|attach| attach.intent.as_str())
            .collect();
        let mut first: BTreeMap<&str, usize> = BTreeMap::new();
        for (place, elaboration) in file.elaborations.iter().enumerate() {
            for name in &elaboration.intents {
                let name = name.as_str();
                // The check of `intents` counts the places of a new one.
                if new.contains(name) {
                    continue;
                }
                if !attached.contains(name) {
                    let why = format!(
                        "it covers `{name}`, which is no new intent of the file and which no \
                         attach of the file names"
                    );
                    add(ELABORATIONS, place, why);
                } else if let Some(held) = first.get(name) {
                    let why = format!(
                        "`elaborations[{held}]` covers the intent `{name}` already, and one in \
                         progress stands in one at the most"
                    );
                    add(ELABORATIONS, place, why);
                } else {
                    first.insert(name, place);
                }
            }
        }
    }

    /// Each move that weir's check of the batch refuses, in weir's words,
    /// among the entries that `wrong` does not name yet.
    fn refused_by_weir(&self, file: &File, wrong: &[Wrong], batch: &str, at: &str) -> Vec<Wrong> {
        let sound = |list: &str, place: usize| {
            !wrong
                .iter()
                .any(|entry| entry.list == list && entry.place == place)
        };
        let rest = File {
            joins: kept(&file.joins, |place, _| sound(JOINS, place)),
            attaches: kept(&file.attaches, |place, _| sound(ATTACHES, place)),
            chores: kept(&file.chores, |place, _| sound(CHORES, place)),
            others: kept(&file.others, |place, _| sound(OTHERS, place)),
            ..File::default()
        };
        if rest.moved().is_empty() {
            return Vec::new();
        }
        let Err(refused) = rest.pass(batch, "", self.intents).form(self.inbox, at) else {
            return Vec::new();
        };
        let moved = file.moved();
        refused
            .0
            .iter()
            .flat_map(|not_taken| {
                let named: Vec<Wrong> = moved
                    .iter()
                    .filter(|(_, _, signal)| *signal == not_taken.what)
                    .map(|(list, place, _)| Wrong {
                        list,
                        place: *place,
                        why: not_taken.to_string(),
                    })
                    .collect();
                named
            })
            .collect()
    }
}

/// The entries of `list` that `keeps` keeps, by its place and itself.
fn kept<T: Clone>(list: &[T], keeps: impl Fn(usize, &T) -> bool) -> Vec<T> {
    list.iter()
        .enumerate()
        .filter(|(place, entry)| keeps(*place, entry))
        .map(|(_, entry)| entry.clone())
        .collect()
}

impl File {
    /// The batch `batch` of these moves, which the run `run` wrote, where
    /// Boom holds `intents`.
    fn pass(self, batch: &str, run: &str, intents: &Intents) -> Pass {
        Pass {
            batch: batch.to_string(),
            run: run.to_string(),
            joins: self.joins,
            attaches: self.attaches,
            chores: self.chores,
            others: self.others,
            intents: self.intents,
            elaborations: self.elaborations,
            in_progress: intents.in_progress().map(str::to_string).collect(),
        }
    }
}

/// The name of the next batch of `inbox` at `at`: its day in UTC and the
/// first letters, `a` to `z` and then `aa`, that no batch of the inbox has
/// had.
fn next_batch(inbox: &InboxAt, at: Timestamp) -> String {
    let day = at.strftime("%Y-%m-%d").to_string();
    (1..)
        .map(|count| format!("{day}-{}", letters(count)))
        .find(|name| inbox.batch(name).is_none())
        .expect("the counts have no end")
}

/// The letters of `count`, from 1: `a` to `z`, then `aa`, `ab` and on.
fn letters(mut count: usize) -> String {
    let mut letters = Vec::new();
    while count > 0 {
        count -= 1;
        letters.push(char::from(b'a' + (count % 26) as u8));
        count /= 26;
    }
    letters.iter().rev().collect()
}

/// The batch that `file` of the run `run` comes to at the head `read`,
/// against Boom's `intents` and the listed `drive`, made at the instant
/// `now`: every move of the file, or none where it holds no move.
fn judge(
    file: &File,
    run: &str,
    read: &Read,
    intents: &Intents,
    drive: Option<&KeptDrive>,
    now: Timestamp,
    at: &str,
) -> Result<Option<Pass>, String> {
    let batch = next_batch(&read.inbox, now);
    let against = Against {
        inbox: &read.inbox,
        batches: &read.batches,
        intents,
        drive,
    };
    let wrong = against.wrong(file, &batch, at);
    if !wrong.is_empty() {
        return Err(refusal(wrong));
    }
    let mut file = file.clone();
    for chore in &mut file.chores {
        if let Some(address) = against.registered(&chore.repository) {
            chore.repository = address.to_string();
        }
    }
    Ok((!file.moved().is_empty()).then(|| file.pass(&batch, run, intents)))
}

/// `millpond curate`: takes `text`, the file of the curation run `run`, to
/// the inbox of the drive `kept` on the host `machine`. The file's form is
/// read first, then the host's drives, then Boom's intents, only where the
/// file names one and with the store let go; and then one hold of the store
/// reads the head, checks each entry, forms the batch and commits it, so
/// the batch stands on the head it was checked at
/// (a-millpond-command-opens-its-store-only-to-read-or-write-it). Where the
/// batch holds a new intent, it is then proposed in Boom at once, as a tick
/// proposes it ([`tick::propose`]). The batch stands whatever comes of that,
/// so what is not proposed goes to the answer's `errors`, and a later tick
/// proposes it. The answer gives the batch, none where the file moves
/// nothing, the signals that passed, the batch's new intents, those
/// proposed, what the batch asks a member and the store's sync.
pub fn curate(
    stores: &Stores,
    kept: &Kept,
    machine: &str,
    text: &str,
    run: &str,
) -> Result<Value, String> {
    if run.is_empty() {
        return Err("`--run` is empty, and a batch names the run that wrote it".into());
    }
    if run.chars().count() > LONGEST_RUN {
        return Err(format!(
            "`--run` is longer than {LONGEST_RUN} characters, the most that a batch takes"
        ));
    }
    let file = File::read(text)?;
    let listed = stores
        .accounts
        .drives()
        .map_err(|error| error.to_string())?
        .drives
        .into_iter()
        .find(|drive| drive.id == kept.drive.as_str());
    let intents = if file.names_an_intent() {
        intents::ask(boom::program().as_deref(), kept.drive.as_str())
            .map_err(|why| format!("the file is refused, as Boom's intents are not read: {why}"))?
    } else {
        Intents::default()
    };
    let (now, at) = (clock::now(), clock::stamp());
    let judged = |read: &Read| judge(&file, run, read, &intents, listed.as_ref(), now, &at);
    // A drive with no store on this host holds no signal, so its file is
    // refused or empty, and the store is not made for it.
    if !kept.stored {
        judged(&read::lay(&[])?)?;
        let sync = status::unstored_sync();
        return Ok(answer(kept, &file, None, sync, &[], &[]));
    }
    let held = stores.hold(&kept.drive)?;
    let written = held.write(machine, &at, |head| {
        let pass = judged(head)?;
        let formed = pass
            .clone()
            .map(|pass| pass.form(&head.inbox, &at))
            .transpose()
            .map_err(|refused| refused.to_string())?;
        Ok((formed, pass))
    });
    let sync = held.sync();
    let opens = matches!(&written, Ok(Some(pass)) if !pass.intents.is_empty());
    // The events are read before the sync, as [`tick::batches`] asks.
    let stand = opens.then(|| {
        let acts = held.acts()?;
        tick::batches(
            &acts,
            &held.sync()?,
            state::began(&stores.adapters(&kept.drive)),
        )
    });
    held.shut();
    // A batch that is written is answered as written, whatever its sync says.
    let pass = written?;
    let sync = sync.map_or_else(|why| json!({"said": why}), |sync| json!(sync));
    let mut errors = Vec::new();
    let proposed = match stand {
        None => Vec::new(),
        Some(Ok(batches)) => {
            let boom = boom::program();
            let boom = boom.as_deref();
            tick::propose(stores, &kept.drive, machine, boom, &batches, &mut errors)
        }
        Some(Err(why)) => {
            errors.push(format!("the new intents are not proposed yet: {why}"));
            Vec::new()
        }
    };
    Ok(answer(kept, &file, pass.as_ref(), sync, &proposed, &errors))
}

/// The answer of [`curate`] for `file`, whose every move `pass` holds, with
/// the intents `proposed` in Boom, what the batch asks a member and the
/// `errors` of the proposal.
fn answer(
    kept: &Kept,
    file: &File,
    pass: Option<&Pass>,
    sync: Value,
    proposed: &[String],
    errors: &[String],
) -> Value {
    let moved = file.moved().into_iter();
    let passed: Vec<&str> = moved.map(|(_, _, signal)| signal).collect();
    let asked = pass.map(|pass| questions::asked(&pass.batch, &pass.elaborations, &pass.chores));
    let intents: Vec<&str> = pass
        .iter()
        .flat_map(|pass| &pass.intents)
        .map(|new| new.name.as_str())
        .collect();
    json!({
        "drive": kept.drive.as_str(),
        "batch": pass.map(|pass| pass.batch.as_str()),
        "passed": passed,
        "intents": intents,
        "proposed": proposed,
        "questions": asked.unwrap_or_default(),
        "sync": sync,
        "errors": errors,
    })
}

#[cfg(test)]
mod tests {
    use weir_attach::Repository;

    use super::*;
    use crate::store::fixture::{self, signal, Host, MCP, PALETTE};

    const PAGE: &str = "the-shop-has-one-page";
    const RUN: &str = "0123456789ab/curate--2027-01-04-a";
    const AT: &str = "2027-01-04T09:00:00Z";
    const RELEASE: &str = "release/github/boomdrivedev/sluice/0.97.0";

    /// The text of a file whose lists are those of `lists`, each other list
    /// empty.
    fn text(lists: Value) -> String {
        let mut file = json!({
            "joins": [], "attaches": [], "chores": [],
            "others": [], "intents": [], "elaborations": [],
        });
        for (list, entries) in lists.as_object().unwrap() {
            file[list] = entries.clone();
        }
        file.to_string()
    }

    fn file(lists: Value) -> File {
        File::read(&text(lists)).unwrap()
    }

    /// The part of a brief that quotes `signal`.
    fn quote(signal: &str) -> String {
        format!("> One page\n\nmember-7f3a, 2027-01-04 08:58 UTC, {signal}\n")
    }

    /// The new intent `name`, whose brief quotes `signal`, and the
    /// elaboration of it.
    fn new_intent(name: &str, signal: &str) -> (Value, Value) {
        (
            json!({"name": name, "subject": "The shop has one page", "brief": quote(signal)}),
            json!({
                "subject": "What the shop's page holds", "kind": "ruling", "intents": [name],
                "why": "The words state it whole.", "questions": [],
            }),
        )
    }

    /// A file that joins the signal `joined` into the new intent [`PAGE`].
    fn joining(joined: &str) -> Value {
        let (intent, elaboration) = new_intent(PAGE, joined);
        json!({
            "joins": [{"signal": joined, "intent": PAGE}],
            "intents": [intent],
            "elaborations": [elaboration],
        })
    }

    fn chore(signal: &str, repository: &str) -> Value {
        json!({
            "signal": signal, "repository": repository,
            "subject": "Correct the street", "why": "The words name the one line to change.",
            "questions": [],
        })
    }

    /// A host with no settings and an unmoved signal of the palette, one of
    /// `mcp` and one of a release.
    fn host() -> Host {
        let mut host = Host::new("altair");
        for (key, source) in [(PALETTE, "palette"), (MCP, "mcp"), (RELEASE, "release")] {
            let line = fixture::capture_line(key, source);
            host.take_line(&line, None, "2027-01-04T08:59:00Z");
        }
        host
    }

    /// The drive with its registered repositories `acme/shop`, once
    /// `acme/store`, and `acme/site`.
    fn drive() -> KeptDrive {
        let repository = |address: &str, was: &[&str]| Repository {
            address: address.into(),
            was: was.iter().map(|name| name.to_string()).collect(),
        };
        KeptDrive {
            id: "d1".into(),
            name: None,
            repositories: vec![
                repository("acme/shop", &["acme/store"]),
                repository("acme/site", &[]),
            ],
            account: None,
        }
    }

    /// What `lists` comes to at the head of `host`, where Boom holds
    /// `intents`.
    fn judged(host: &Host, lists: Value, intents: &[(&str, &str)]) -> Result<Option<Pass>, String> {
        judge(
            &file(lists),
            RUN,
            &host.read(),
            &Intents::of(intents),
            Some(&drive()),
            AT.parse().unwrap(),
            AT,
        )
    }

    /// The refusal of `lists`, which holds each of `words`.
    fn refused(host: &Host, lists: Value, intents: &[(&str, &str)], words: &[&str]) {
        let why = match judged(host, lists, intents) {
            Err(why) => why,
            Ok(_) => panic!("the file was taken, and {words:?} is refused"),
        };
        for word in words {
            assert!(why.contains(word), "{word:?} in {why}");
        }
    }

    /// Each whole file of a sort that the plugin shows its agent is one that
    /// `millpond curate` reads.
    #[test]
    fn each_example_of_the_sort_is_read() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../plugins/boomdrive/tests/examples/curate@2"
        );
        let mut read = 0;
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            if let Err(why) = File::read(&text) {
                panic!("{} is refused: {why}", path.display());
            }
            read += 1;
        }
        assert!(read > 0, "{folder} holds no example");
    }

    #[test]
    fn file_of_another_form_is_refused_by_its_place() {
        let mut lacks: Value = serde_json::from_str(&text(json!({}))).unwrap();
        lacks.as_object_mut().unwrap().remove("others");
        let mut bolt = chore("a#1", "acme/shop");
        bolt["bolt"] = json!("b1");
        let mut long = chore("a#1", "acme/shop");
        long["subject"] = json!("s".repeat(201));
        let claimed = |claim: &str| {
            text(json!({"others": [
                {"signal": "a#1", "move": "answered", "claim": claim, "why": "w"},
            ]}))
        };
        let cases: [(String, &[&str]); 15] = [
            ("[]".into(), &["not one JSON object"]),
            ("{".into(), &["no JSON"]),
            (lacks.to_string(), &["`others`"]),
            (text(json!({"units": []})), &["`units`"]),
            (text(json!({"joins": {}})), &["`joins` is not a list"]),
            (
                text(json!({"chores": [chore("a#1", "acme/shop"), bolt]})),
                &["`chores[1]`", "`bolt`"],
            ),
            (
                text(json!({"chores": [{"signal": "a#1", "questions": []}], "joins": ["a#1"]})),
                &["`chores[0]`", "repository", "`joins[0]`", "not an object"],
            ),
            (text(json!({"chores": [long]})), &["`chores[0]`", "200"]),
            (
                text(json!({"joins": [{"signal": "a#1", "intent": "One page"}]})),
                &["`joins[0]`", "`One page`"],
            ),
            (
                text(json!({"intents": [{"name": "a", "subject": "One\ntwo", "brief": "b"}]})),
                &["`intents[0]`", "more than one line"],
            ),
            (claimed("a"), &["`others[0]`", "`<name>@<version>`"]),
            (claimed("a@fcead2aaae5"), &["`others[0]`", "12 lowercase"]),
            (claimed("a@FCEAD2AAAE5B"), &["`others[0]`", "12 lowercase"]),
            (claimed("a--b@fcead2aaae5b"), &["`others[0]`", "`a--b@"]),
            (claimed("-a@fcead2aaae5b"), &["`others[0]`", "`-a@"]),
        ];
        for (text, words) in cases {
            let why = File::read(&text).expect_err(&text);
            for word in words {
                assert!(why.contains(word), "{word:?} in {why}");
            }
        }
    }

    /// An elaboration and a chore each hold none to three questions, each an
    /// object of one text with words (curation, "No questions given", "Four
    /// questions", "A question with no words").
    #[test]
    fn file_with_wrong_questions_is_refused_by_its_place() {
        let one = json!({"text": "What is the street now?"});
        let cases: [(Value, &[&str]); 5] = [
            (Value::Null, &["missing field `questions`"]),
            (json!([one, one, one, one]), &["`questions`", "more than 3"]),
            (
                json!([one, {"text": ""}]),
                &["`questions[1].text`", "empty"],
            ),
            (
                json!([{"text": "Which?", "guess": "This"}]),
                &["`questions[0]`", "`guess`"],
            ),
            (json!(["Which?"]), &["invalid type"]),
        ];
        for (questions, words) in cases {
            for (list, mut entry) in [
                (CHORES, chore("a#1", "acme/shop")),
                (ELABORATIONS, new_intent(PAGE, "a#1").1),
            ] {
                match &questions {
                    Value::Null => drop(entry.as_object_mut().unwrap().remove("questions")),
                    questions => entry["questions"] = questions.clone(),
                }
                let mut lists = json!({});
                lists[list] = json!([entry]);
                let why = File::read(&text(lists)).expect_err(list);
                assert!(why.contains(&format!("`{list}[0]`")), "{why}");
                for word in words {
                    assert!(why.contains(word), "{word:?} in {why}");
                }
            }
        }
        let mut three = chore("a#1", "acme/shop");
        three["questions"] = json!([one, one, one]);
        let read = file(json!({"chores": [three]}));
        assert_eq!(read.chores[0].questions.len(), 3);
    }

    /// An elaboration and a chore each hold a question in its form, and a
    /// refusal names the entry, the part and the word (curation, "A word that
    /// the form does not know", "Advice in a question").
    #[test]
    fn file_with_a_question_out_of_its_form_is_refused_by_its_place() {
        let side = json!({"id": "show", "label": "Show it", "detail": "From the call"});
        let cases: [(Value, &[&str]); 3] = [
            (
                json!([{"text": "Which?", "answer": "onee", "options": [side]}]),
                &["`questions[0].answer`", "`onee`"],
            ),
            (
                json!([{"text": "How many?", "answer": "number", "options": [side]}]),
                &["`questions[0]`", "`options`", "`number`"],
            ),
            (
                json!([{"text": "Which?", "answer": "one", "options": [side], "advice": {}}]),
                &["`questions[0]`", "`advice`"],
            ),
        ];
        for (questions, words) in cases {
            for (list, mut entry) in [
                (CHORES, chore("a#1", "acme/shop")),
                (ELABORATIONS, new_intent(PAGE, "a#1").1),
            ] {
                entry["questions"] = questions.clone();
                let why = File::read(&text(json!({list: [entry]}))).expect_err(list);
                assert!(why.contains(&format!("`{list}[0]`")), "{why}");
                for word in words {
                    assert!(why.contains(word), "{word:?} in {why}");
                }
            }
        }
    }

    /// An elaboration names the claims that it is about, or none, each at a
    /// version (curation, "An elaboration about two rules", "A rule with no
    /// version").
    #[test]
    fn file_with_an_elaborations_claims_holds_each_at_a_version() {
        let (_, mut elaboration) = new_intent(PAGE, "a#1");
        let read = file(json!({"elaborations": [elaboration]}));
        assert!(read.elaborations[0].claims.is_empty());
        let claims = [
            "a-page-has-one-line@fcead2aaae5b",
            "a-price-is-shown@0123456789ab",
        ];
        elaboration["claims"] = json!(claims);
        let read = file(json!({"elaborations": [elaboration]}));
        assert_eq!(read.elaborations[0].claims, claims);
        elaboration["claims"][1] = json!("a-price-is-shown");
        let why = File::read(&text(json!({"elaborations": [elaboration]}))).unwrap_err();
        for word in ["`elaborations[0]`", "`claims[1]`", "`a-price-is-shown`"] {
            assert!(why.contains(word), "{why}");
        }
    }

    /// An elaboration, and an intent where a file writes it, each hold a
    /// subject of one line of 1 to 80 characters, counted as characters and
    /// not as bytes (curation, "An elaboration with no subject", "A subject
    /// of 80 characters and one of 81", "A subject of two lines").
    #[test]
    fn file_with_a_wrong_subject_is_refused_by_its_place() {
        let cases: [(String, &str); 5] = [
            (String::new(), "`subject` is empty"),
            ("é".repeat(81), "`subject` is longer than 80 characters"),
            ("One\ntwo".into(), "`subject` is more than one line"),
            ("One\rtwo".into(), "`subject` is more than one line"),
            ("One line\n".into(), "`subject` is more than one line"),
        ];
        let (intent, elaboration) = new_intent(PAGE, "a#1");
        for (list, entry) in [(INTENTS, &intent), (ELABORATIONS, &elaboration)] {
            for (subject, said) in &cases {
                let mut entry = entry.clone();
                entry["subject"] = json!(subject);
                let why = File::read(&text(json!({list: [entry]}))).expect_err(list);
                assert!(why.contains(&format!("`{list}[0]`: its {said}")), "{why}");
            }
            for subject in ["s".to_string(), "é".repeat(80)] {
                let mut entry = entry.clone();
                entry["subject"] = json!(subject);
                file(json!({list: [entry]}));
            }
        }
    }

    /// The refusal of an elaboration with no subject says what to write
    /// (curation, "An elaboration with no subject").
    #[test]
    fn file_with_an_elaboration_of_no_subject_is_told_what_to_write() {
        let (_, mut elaboration) = new_intent(PAGE, "a#1");
        elaboration.as_object_mut().unwrap().remove("subject");
        let why = File::read(&text(json!({"elaborations": [elaboration]}))).unwrap_err();
        assert_eq!(
            why,
            "the file is refused whole: `elaborations[0]`: it holds no `subject`: write in one \
             line, of 1 to 80 characters, what this piece of work is about"
        );
    }

    /// An elaboration may read the same as its intent, and the batch holds
    /// each as the file gives it (curation, "A subject that reads as its
    /// intent's").
    #[test]
    fn entry_an_elaborations_subject_may_be_its_intents() {
        let mut lists = joining(&signal(PALETTE));
        let subject = lists["intents"][0]["subject"].clone();
        lists["elaborations"][0]["subject"] = subject.clone();
        let pass = judged(&host(), lists, &[]).unwrap().unwrap();
        assert_eq!(json!(pass.intents[0].subject), subject);
        assert_eq!(json!(pass.elaborations[0].subject), subject);
    }

    /// An elaboration and a chore each hold a why of 1 to 300 characters
    /// (curation, "No reason given", "An empty reason").
    #[test]
    fn file_with_a_wrong_why_is_refused_by_its_place() {
        let cases: [(Value, &[&str]); 3] = [
            (Value::Null, &["missing field `why`"]),
            (json!(""), &["`why` is empty"]),
            (json!("w".repeat(301)), &["`why`", "longer than 300"]),
        ];
        for (why, words) in cases {
            for (list, mut entry) in [
                (CHORES, chore("a#1", "acme/shop")),
                (ELABORATIONS, new_intent(PAGE, "a#1").1),
            ] {
                match &why {
                    Value::Null => drop(entry.as_object_mut().unwrap().remove("why")),
                    why => entry["why"] = why.clone(),
                }
                let mut lists = json!({});
                lists[list] = json!([entry]);
                let said = File::read(&text(lists)).expect_err(list);
                assert!(said.contains(&format!("`{list}[0]`")), "{said}");
                for word in words {
                    assert!(said.contains(word), "{word:?} in {said}");
                }
            }
        }
    }

    #[test]
    fn file_of_six_empty_lists_is_an_empty_run() {
        let judged = judged(&host(), json!({}), &[]).unwrap();
        assert!(judged.is_none());
    }

    #[test]
    fn entry_two_wrong_entries_are_each_named() {
        let lists = json!({
            "joins": [
                {"signal": signal(PALETTE), "intent": PAGE},
                {"signal": "palette/none#1", "intent": PAGE},
            ],
            "chores": [chore(&signal(MCP), "acme/shopp")],
        });
        refused(
            &host(),
            lists,
            &[(PAGE, "proposed")],
            &[
                "`chores[0]`",
                "`acme/shopp`",
                "`joins[1]`",
                "holds no signal `palette/none#1`",
            ],
        );
    }

    #[test]
    fn entry_a_signal_in_two_lists_is_refused() {
        let mut lists = joining(&signal(PALETTE));
        lists["chores"] = json!([chore(&signal(PALETTE), "acme/shop")]);
        let both = format!("`{}` stands in `joins[0]` and `chores[0]`", signal(PALETTE));
        refused(&host(), lists, &[], &[&both]);
    }

    #[test]
    fn entry_a_signal_with_a_standing_move_is_refused() {
        let mut host = host();
        host.pass(
            fixture::pass("2027-01-04-a", &[], &[&signal(PALETTE)], &[]),
            AT,
        );
        let lists = json!({"chores": [chore(&signal(PALETTE), "acme/shop")]});
        let words = [
            &signal(PALETTE),
            "has a standing move",
            "`route` to `acme/shop`",
        ];
        refused(&host, lists, &[], &words);
    }

    #[test]
    fn entry_a_join_into_a_proposed_intent_stands() {
        let lists = json!({"joins": [{"signal": signal(PALETTE), "intent": PAGE}]});
        let judged = judged(&host(), lists, &[(PAGE, "proposed")]).unwrap();
        let pass = judged.unwrap();
        assert_eq!(pass.joins.len(), 1);
        assert!(pass.intents.is_empty());
    }

    #[test]
    fn entry_a_join_into_another_intent_is_refused_by_its_state() {
        let lists = json!({"joins": [{"signal": signal(PALETTE), "intent": PAGE}]});
        let host = host();
        let words = ["`joins[0]`", PAGE, "`in_progress`"];
        refused(&host, lists.clone(), &[(PAGE, "in_progress")], &words);
        refused(&host, lists, &[], &["`joins[0]`", "Boom holds no intent"]);
    }

    #[test]
    fn entry_a_new_intent_that_boom_holds_is_refused() {
        refused(
            &host(),
            joining(&signal(PALETTE)),
            &[(PAGE, "rejected")],
            &["`intents[0]`", PAGE, "`rejected`"],
        );
    }

    #[test]
    fn entry_a_new_intent_that_waits_for_the_tick_is_refused() {
        let mut host = host();
        let first = signal(PALETTE);
        host.pass(
            fixture::pass("2027-01-04-a", &[(&first, PAGE)], &[], &[PAGE]),
            AT,
        );
        let words = ["`intents[0]`", PAGE, "the batch `2027-01-04-a`"];
        refused(&host, joining(&signal(MCP)), &[], &words);
    }

    #[test]
    fn entry_a_new_intent_is_joined_and_in_one_elaboration() {
        let host = host();
        let mut alone = joining(&signal(PALETTE));
        alone["elaborations"] = json!([]);
        refused(&host, alone, &[], &["`intents[0]`", PAGE, "no elaboration"]);

        let mut twice = joining(&signal(PALETTE));
        let one = twice["elaborations"][0].clone();
        twice["elaborations"] = json!([one, one]);
        refused(&host, twice, &[], &["`intents[0]`", "2 places"]);

        let mut unjoined = joining(&signal(PALETTE));
        unjoined["joins"] = json!([]);
        refused(&host, unjoined, &[], &["`intents[0]`", "no join names"]);

        let mut doubled = joining(&signal(PALETTE));
        let one = doubled["intents"][0].clone();
        doubled["intents"] = json!([one, one]);
        refused(&host, doubled, &[], &["`intents[1]`", "`intents[0]` holds"]);

        let mut unknown = joining(&signal(PALETTE));
        unknown["elaborations"][0]["intents"] = json!([PAGE, "another"]);
        refused(&host, unknown, &[], &["`elaborations[0]`", "`another`"]);
    }

    /// An elaboration covers an intent in progress that an attach of the
    /// file names, alone or beside a new intent, and the attach needs none
    /// (curation, "An intent in progress that the batch adds to").
    #[test]
    fn entry_an_elaboration_covers_an_intent_that_an_attach_names() {
        let host = host();
        let held = [("the-shop-is-fast", "in_progress")];
        let attach = json!([{"signal": signal(MCP), "intent": "the-shop-is-fast"}]);
        let (_, mut elaboration) = new_intent("the-shop-is-fast", "");
        elaboration["kind"] = json!("research");

        let alone = json!({"attaches": attach, "elaborations": [elaboration]});
        let pass = judged(&host, alone, &held).unwrap().unwrap();
        assert!(pass.intents.is_empty());
        assert_eq!(pass.elaborations.len(), 1);
        assert_eq!(pass.elaborations[0].intents[0].as_str(), "the-shop-is-fast");

        let mut both = joining(&signal(PALETTE));
        both["attaches"] = attach;
        let bare = judged(&host, both.clone(), &held).unwrap().unwrap();
        assert_eq!(bare.elaborations.len(), 1);
        both["elaborations"][0]["intents"] = json!([PAGE, "the-shop-is-fast"]);
        let pass = judged(&host, both, &held).unwrap().unwrap();
        assert_eq!(pass.elaborations[0].intents.len(), 2);
    }

    /// An intent in progress stands in one elaboration at the most, however
    /// many attaches name it: a second one is refused, and so is one that
    /// names it twice (curation, "An intent in progress in two elaborations").
    #[test]
    fn entry_an_intent_in_progress_stands_in_one_elaboration_at_the_most() {
        let host = host();
        let name = "the-shop-is-fast";
        let held = [(name, "in_progress")];
        let attaches = json!([
            {"signal": signal(MCP), "intent": name},
            {"signal": signal(PALETTE), "intent": name},
        ]);
        let (_, elaboration) = new_intent(name, "");

        let once = json!({"attaches": attaches, "elaborations": [elaboration]});
        let pass = judged(&host, once, &held).unwrap().unwrap();
        assert_eq!(pass.elaborations.len(), 1);

        let two = json!({"attaches": attaches, "elaborations": [elaboration, elaboration]});
        let words = ["`elaborations[1]`", "`elaborations[0]` covers", name];
        refused(&host, two, &held, &words);

        let mut doubled = elaboration;
        doubled["intents"] = json!([name, name]);
        let doubled = json!({"attaches": attaches, "elaborations": [doubled]});
        refused(&host, doubled, &held, &["`elaborations[0]` covers", name]);
    }

    /// An elaboration of an intent that the file adds nothing to, or that a
    /// join adds to while its first yes still waits, is refused (curation,
    /// "An intent that the batch adds nothing to", "A proposed intent that a
    /// join names").
    #[test]
    fn entry_an_elaboration_of_an_intent_with_no_attach_is_refused() {
        let host = host();
        let (_, elaboration) = new_intent(PAGE, "");
        let words = ["`elaborations[0]`", PAGE, "no attach"];
        let alone = json!({"elaborations": [elaboration]});
        refused(&host, alone, &[(PAGE, "in_progress")], &words);
        let joined = json!({
            "joins": [{"signal": signal(PALETTE), "intent": PAGE}],
            "elaborations": [elaboration],
        });
        refused(&host, joined, &[(PAGE, "proposed")], &words);
    }

    /// A new intent's brief quotes each signal joined into it: a brief that
    /// retells the words, one with a quote and no id, one that names another
    /// id with the same start, and one that quotes the first of two signals
    /// are each refused, naming the intent and the signal (curation, "A brief
    /// that retells", "A brief that leaves out one of two signals").
    #[test]
    fn entry_a_brief_that_does_not_quote_a_joined_signal_is_refused() {
        let host = host();
        let first = signal(PALETTE);
        let retold = format!("Someone wants one page, in {first}.\n");
        for brief in [
            retold.as_str(),
            "> One page\n\nmember-7f3a\n",
            &quote(&format!("{first}2")),
        ] {
            let mut lists = joining(&first);
            lists["intents"][0]["brief"] = json!(brief);
            let words = ["`intents[0]`", PAGE, "does not quote", &first];
            refused(&host, lists, &[], &words);
        }

        let mut two = joining(&first);
        let second = json!({"signal": signal(MCP), "intent": PAGE});
        two["joins"].as_array_mut().unwrap().push(second);
        let unquoted = format!("does not quote the signal `{}`", signal(MCP));
        refused(&host, two, &[], &["`intents[0]`", &unquoted]);
    }

    /// An attach onto an intent that is not in progress is refused by its
    /// state, and onto one that Boom does not hold by its name (curation,
    /// "An attach to an intent that is not in progress", "An attach to an
    /// intent that Boom does not hold").
    #[test]
    fn entry_an_attach_to_an_intent_not_in_progress_is_refused_by_its_state() {
        let host = host();
        let lists = json!({"attaches": [{"signal": signal(PALETTE), "intent": PAGE}]});
        for state in ["proposed", "done", "canceled"] {
            let named = format!("`{state}`");
            let words = ["`attaches[0]`", PAGE, &named];
            refused(&host, lists.clone(), &[(PAGE, state)], &words);
        }
        let words = ["`attaches[0]`", "Boom holds no intent", PAGE];
        refused(&host, lists, &[("another", "in_progress")], &words);
    }

    /// Two signals attached to one intent in progress, of which the inbox
    /// has no item, are one batch that proposes nothing and stands once it
    /// is read again, with no word of what is in progress (curation, "Two
    /// captures of one intent in progress").
    #[test]
    fn entry_an_attach_to_an_intent_in_progress_stands() {
        let mut host = host();
        let lists = json!({"attaches": [
            {"signal": signal(PALETTE), "intent": PAGE},
            {"signal": signal(MCP), "intent": PAGE},
        ]});
        let held = [(PAGE, "in_progress"), ("another", "done")];
        let pass = judged(&host, lists, &held).unwrap().unwrap();
        assert_eq!(pass.attaches.len(), 2);
        assert!(pass.intents.is_empty());
        assert_eq!(pass.in_progress, [PAGE]);
        host.pass(pass, AT);
        let read = host.read();
        assert_eq!(read.batches.len(), 1, "{:?}", read.passed_over);
        assert_eq!(read.inbox.item_signals(PAGE).len(), 2);
        assert!(read.inbox.item(PAGE).is_none());
        assert_eq!(read.inbox.unmoved().len(), 1);
    }

    #[test]
    fn entry_a_chore_of_no_registered_repository_is_refused() {
        let lists = json!({"chores": [chore(&signal(PALETTE), "acme/shopp")]});
        let host = host();
        let words = ["`chores[0]`", "`acme/shopp`", "acme/shop, acme/site"];
        refused(&host, lists.clone(), &[], &words);
        let none = Intents::default();
        let at = AT.parse().unwrap();
        let Err(why) = judge(&file(lists), RUN, &host.read(), &none, None, at, AT) else {
            panic!("a chore of no drive's repository was taken");
        };
        assert!(why.contains("gives the drive no repository"), "{why}");
    }

    /// A registered address that the event's form refuses is refused
    /// before the batch is formed (curation, "A registered repository that
    /// a batch cannot name").
    #[test]
    fn entry_a_chore_of_an_address_that_a_batch_takes_none_of_is_refused() {
        let long = format!("acme/{}", "s".repeat(196));
        for address in [
            "acme/shop/web",
            "acme",
            "-acme/shop",
            "acme/the shop",
            &long,
        ] {
            assert!(!is_repository(address), "{address}");
            let mut drive = drive();
            drive.repositories[0].address = address.into();
            let lists = json!({"chores": [chore(&signal(PALETTE), address)]});
            let none = Intents::default();
            let at = AT.parse().unwrap();
            let read = host().read();
            let judged = judge(&file(lists), RUN, &read, &none, Some(&drive), at, AT);
            let Err(why) = judged else {
                panic!("a chore of `{address}` was taken");
            };
            assert!(why.contains("`chores[0]`"), "{why}");
            assert!(why.contains("`owner/name`"), "{why}");
        }
        assert!(is_repository(&long[..200]));
        assert!(is_repository("Acme_1/.shop-web"));
    }

    #[test]
    fn entry_a_chore_names_the_registered_address() {
        for named in ["acme/shop", "Acme/Shop", "acme/store"] {
            let lists = json!({"chores": [chore(&signal(PALETTE), named)]});
            let judged = judged(&host(), lists, &[]).unwrap();
            let chores = judged.unwrap().chores;
            assert_eq!(chores.len(), 1, "{named}");
            assert_eq!(chores[0].repository, "acme/shop", "{named}");
            assert_eq!(chores[0].signal.as_str(), signal(PALETTE));
        }
    }

    #[test]
    fn entry_each_other_move_names_a_claim_as_its_word_asks() {
        let claim = "a-page-has-one-line@fcead2aaae5b";
        let host = host();
        let other = |word: &str, claim: Option<&str>| {
            json!({"others": [{
                "signal": signal(PALETTE), "move": word, "claim": claim, "why": "It is said.",
            }]})
        };
        for (word, claim) in [
            ("drop", None),
            ("answered", Some(claim)),
            ("challenge", Some(claim)),
        ] {
            let judged = judged(&host, other(word, claim), &[]).unwrap();
            assert_eq!(judged.unwrap().others.len(), 1, "{word}");
        }
        for (word, claim) in [
            ("drop", Some(claim)),
            ("answered", None),
            ("challenge", None),
        ] {
            refused(&host, other(word, claim), &[], &["`others[0]`", word]);
        }
    }

    const EMAIL: &str = "visitors-reach-the-shop-by-email";
    const NO_EMAIL: &str = "Nobody should write to the shop by email from the page.";
    const FORM: &str = "The page has a short form there, and no address.";

    /// A host that took each of `said`: a key of the palette, its words and
    /// whether the person marked them as a new intent.
    fn host_of(said: &[(&str, &str, bool)]) -> Host {
        let mut host = Host::new("altair");
        for said in said {
            takes(&mut host, *said);
        }
        host
    }

    fn takes(host: &mut Host, (key, words, marked): (&str, &str, bool)) {
        let mut line: Value = serde_json::from_str(&fixture::capture_line(key, "palette")).unwrap();
        line["capture"]["excerpt"]["text"] = json!(words);
        line["capture"]["facts"] = json!({FACT: marked});
        host.take_line(&line.to_string(), None, "2027-01-04T08:59:00Z");
    }

    /// Of two sentences of one matter, the marked one is not attached to the
    /// intent in progress that the other adds to, and stands in a new intent
    /// of the file (curation, "A marked signal attached to a near intent",
    /// "A marked signal in a new intent").
    #[test]
    fn mark_beside_a_sentence_of_the_same_matter_gets_its_own_intent() {
        let host = host_of(&[("palette/a", NO_EMAIL, false), ("palette/b", FORM, true)]);
        let held = [(EMAIL, "in_progress")];
        let (plain, marked) = (signal("palette/a"), signal("palette/b"));
        let both = json!({"attaches": [
            {"signal": plain, "intent": EMAIL},
            {"signal": marked, "intent": EMAIL},
        ]});
        let why = format!(
            "`attaches[1]`: the signal `{marked}` was captured as a new intent, and no intent \
             was made from the same words: give it a new intent of its own"
        );
        refused(&host, both, &held, &[&why]);

        let mut own = joining(&marked);
        own["attaches"] = json!([{"signal": plain, "intent": EMAIL}]);
        let pass = judged(&host, own, &held).unwrap().unwrap();
        assert_eq!((pass.joins.len(), pass.attaches.len()), (1, 1));
        assert_eq!(pass.intents.len(), 1);
    }

    /// A marked signal joins a proposed intent, and is attached to one in
    /// progress, that was made from the same words but for a capital, a
    /// space and the mark at the end, and from no others (curation, "The
    /// same words twice", "A marked signal joined into a near intent").
    #[test]
    fn mark_has_done_its_work_where_an_intent_has_the_same_words() {
        for (state, list) in [("proposed", "joins"), ("in_progress", "attaches")] {
            let mut host = host_of(&[("palette/a", FORM, true)]);
            let first = signal("palette/a");
            host.pass(
                fixture::pass("2027-01-04-a", &[(&first, PAGE)], &[], &[PAGE]),
                AT,
            );
            let again = "the page has a  short form there, and no address";
            takes(&mut host, ("palette/b", again, true));
            takes(&mut host, ("palette/c", NO_EMAIL, true));
            let held = [(PAGE, state)];
            let same = json!({list: [{"signal": signal("palette/b"), "intent": PAGE}]});
            assert!(judged(&host, same, &held).unwrap().is_some(), "{state}");
            let near = json!({list: [{"signal": signal("palette/c"), "intent": PAGE}]});
            let words = [&signal("palette/c"), "was captured as a new intent"];
            refused(&host, near, &held, &words);
        }
    }

    /// A marked signal is no chore and none of the other moves (curation,
    /// "A marked signal dropped").
    #[test]
    fn mark_is_refused_as_a_chore_and_as_each_other_move() {
        let host = host_of(&[("palette/a", FORM, true)]);
        let marked = signal("palette/a");
        let claim = "a-page-has-one-line@fcead2b1c3d4";
        for (list, entry) in [
            ("chores", chore(&marked, "acme/shop")),
            (
                "others",
                json!({"signal": marked, "move": "drop", "claim": null, "why": "It asks for nothing."}),
            ),
            (
                "others",
                json!({"signal": marked, "move": "answered", "claim": claim, "why": "It holds."}),
            ),
            (
                "others",
                json!({"signal": marked, "move": "challenge", "claim": claim, "why": "It argues."}),
            ),
        ] {
            let place = format!("`{list}[0]`");
            let words = [&place, &marked, "was captured as a new intent"];
            refused(&host, json!({list: [entry]}), &[], &words);
        }
    }

    /// A marked signal that the file leaves out stays in the inbox, and is
    /// no error (curation, "A marked signal left out").
    #[test]
    fn mark_that_the_file_leaves_out_stays_unmoved() {
        let mut host = host_of(&[("palette/a", NO_EMAIL, false), ("palette/b", FORM, true)]);
        let lists = json!({"chores": [chore(&signal("palette/a"), "acme/shop")]});
        let pass = judged(&host, lists, &[]).unwrap().unwrap();
        host.pass(pass, AT);
        let inbox = host.head();
        let left = unmoved(&inbox);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].signal, signal("palette/b"));
        assert!(left[0].new_intent);
    }

    /// A marked signal and one with no mark join one new intent (curation,
    /// "A marked signal in a new intent with another").
    #[test]
    fn mark_shares_a_new_intent_with_an_unmarked_signal() {
        let host = host_of(&[("palette/a", NO_EMAIL, false), ("palette/b", FORM, true)]);
        let (plain, marked) = (signal("palette/a"), signal("palette/b"));
        let mut lists = joining(&marked);
        let joined = json!({"signal": plain, "intent": PAGE});
        lists["joins"].as_array_mut().unwrap().push(joined);
        lists["intents"][0]["brief"] = json!([quote(&marked), quote(&plain)].join("\n"));
        let pass = judged(&host, lists, &[]).unwrap().unwrap();
        assert_eq!((pass.joins.len(), pass.intents.len()), (2, 1));
    }

    /// Two marked signals that are passed over are named together, and the
    /// reason is told once (curation, "Two marked signals passed over").
    #[test]
    fn mark_of_two_signals_is_told_once() {
        let host = host_of(&[("palette/a", NO_EMAIL, true), ("palette/b", FORM, true)]);
        let (first, second) = (signal("palette/a"), signal("palette/b"));
        let lists = json!({
            "attaches": [{"signal": first, "intent": EMAIL}],
            "others": [{"signal": second, "move": "drop", "claim": null, "why": "It asks for nothing."}],
        });
        let why = judged(&host, lists, &[(EMAIL, "in_progress")]).unwrap_err();
        let named = format!("`attaches[0]`, `others[0]`: the signals `{first}`, `{second}` were");
        assert!(why.contains(&named), "{why}");
        assert_eq!(why.matches("captured as a new intent").count(), 1, "{why}");
    }

    /// Every move stands, for a signal of each source, with no settings
    /// recorded (curation, "Signals of two sources", "No settings
    /// recorded").
    #[test]
    fn batch_holds_every_move_of_any_source() {
        let mut lists = joining(&signal(PALETTE));
        let joined = json!({"signal": signal(RELEASE), "intent": PAGE});
        lists["joins"].as_array_mut().unwrap().push(joined);
        let both = [quote(&signal(PALETTE)), quote(&signal(RELEASE))];
        lists["intents"][0]["brief"] = json!(both.join("\n"));
        lists["chores"] = json!([chore(&signal(MCP), "acme/shop")]);
        let host = host();
        assert!(host.read().settings.is_none());
        let pass = judged(&host, lists, &[]).unwrap().unwrap();
        assert_eq!(pass.joins.len(), 2);
        assert_eq!(pass.chores.len(), 1);
        assert_eq!(pass.intents.len(), 1);
        assert_eq!(pass.elaborations.len(), 1);
    }

    /// Two notes that disagree are one intent, whose one elaboration asks
    /// which side holds, each side in the file's order (curation, "Two notes
    /// that disagree").
    #[test]
    fn batch_holds_two_notes_that_disagree_as_one_question() {
        let mut lists = joining(&signal(PALETTE));
        let joined = json!({"signal": signal(MCP), "intent": PAGE});
        lists["joins"].as_array_mut().unwrap().push(joined);
        let both = [quote(&signal(PALETTE)), quote(&signal(MCP))];
        lists["intents"][0]["brief"] = json!(both.join("\n"));
        let question = json!([{
            "id": "cost", "text": "Should the page show the price?", "answer": "one",
            "options": [
                {"id": "show", "label": "Show the price", "detail": "From the call on Monday"},
                {"id": "leave", "label": "Leave it out", "detail": "From the mail on Tuesday"},
            ],
        }]);
        lists["elaborations"][0]["questions"] = question.clone();
        let mut host = host();
        let pass = judged(&host, lists, &[]).unwrap().unwrap();
        assert_eq!((pass.joins.len(), pass.intents.len()), (2, 1));
        assert_eq!(pass.elaborations.len(), 1);
        assert_eq!(json!(pass.elaborations[0].questions), question);
        host.pass(pass, AT);
        assert_eq!(host.read().batches.len(), 1);
    }

    /// A batch names its day and letter, and its run (curation, "The first
    /// two batches of a day").
    #[test]
    fn batch_names_its_run_and_the_next_letter() {
        let mut host = host();
        let lists = json!({"chores": [chore(&signal(PALETTE), "acme/shop")]});
        let first = judged(&host, lists, &[]).unwrap().unwrap();
        assert_eq!(first.batch, "2027-01-04-a");
        assert_eq!(first.run, RUN);
        host.pass(first, AT);
        assert_eq!(
            next_batch(&host.head(), AT.parse().unwrap()),
            "2027-01-04-b"
        );
        let named: Vec<String> = [1, 26, 27, 52, 53, 702, 703].map(letters).into();
        assert_eq!(named, ["a", "z", "aa", "az", "ba", "zz", "aaa"]);
    }
}
