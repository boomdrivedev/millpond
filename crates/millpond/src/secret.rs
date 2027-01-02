//! The one look for a secret in what would become a capture, which each way
//! in calls before anything is banked or written: the intake, a run, an
//! import, an offer of a member's words, a note of Boom's and a line of
//! millpond's own.
//!
//! The forms are weir's, and millpond has no pattern of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it). What
//! millpond adds is the place, in the shape in which Boom's module gives it,
//! so a page reads both alike: the field, the line, the letters and the
//! form's name. Nothing here gives any part of what it found
//! (no-tool-repeats-a-secret-or-a-private-name).

use std::ops::Range;

use serde_json::{json, Value};
use weir_capture::{read_import_line, read_line, Key, Line};
use weir_words::{clean, first_secret, first_secret_in_written, Known, SecretForm};

/// The forms that a known opening tells, which no identifier has.
const KNOWN: [SecretForm; 2] = [SecretForm::PrivateKey, SecretForm::Token];

/// The field of an offer that names its raw files. A file's name can be a
/// long identifier, and no record holds it, so a mixed run passes there.
const RAW: &str = "raw";

/// Where what came in holds a secret, and the secret's form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The JSON Pointer of the text that holds it. A key of an object that
    /// holds one is named by the object alone, for its own place repeats it.
    pub field: String,
    /// The line of the text on which it opens, counted from 1.
    pub line: usize,
    /// Where the words that hold it begin in the text, and where they end, in
    /// UTF-16 code units from 0, the end not among them, as a JavaScript
    /// string counts its letters.
    pub letters: Range<usize>,
    pub form: SecretForm,
}

impl Found {
    /// The place as a refusal's `secret` gives it.
    pub fn json(&self) -> Value {
        json!({
            "field": self.field,
            "line": self.line,
            "from": self.letters.start,
            "to": self.letters.end,
            "form": self.form.to_string(),
        })
    }

    /// Why `what`, which holds the secret, is refused.
    pub fn why(&self, what: &str) -> String {
        format!(
            "{what} holds a secret in the field `{}`, on line {}: {}. Take it out, and replace the \
             secret where it is in use",
            self.field, self.line, self.form
        )
    }
}

/// A line that holds a secret: where, with the key and the source of its
/// capture, each only where it holds none itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldBack {
    pub key: Option<String>,
    pub source: Option<String>,
    pub found: Found,
}

impl HeldBack {
    /// Why the line is refused.
    pub fn why(&self) -> String {
        match &self.source {
            Some(source) => self
                .found
                .why(&format!("the capture of the source `{source}`")),
            None => self.found.why("the capture"),
        }
    }

    /// `line`, whose capture is at `capture`, where it holds a secret.
    fn of(line: &Value, capture: &str) -> Option<HeldBack> {
        let found = first_in(line)?;
        let named = |field: &str| {
            let text = line.pointer(&format!("{capture}/{field}"))?.as_str()?;
            first_secret_in_written(text)
                .is_none()
                .then(|| text.to_string())
        };
        Some(HeldBack {
            key: named("key"),
            source: named("source"),
            found,
        })
    }
}

/// `text`, a capture-contract line, where it holds a secret. Of an offer only
/// what weir reads counts, since nothing keeps another field, and an offer
/// whose key `holds` answers for is passed over, since nothing of it is
/// written. A line that weir refuses is looked at whole, since weir's words
/// can repeat a value.
pub fn in_line(text: &str, holds: impl Fn(&Key) -> bool) -> Option<HeldBack> {
    let line = match read_line(text) {
        Ok(Line::Offer(offer)) if holds(&offer.key) => return None,
        Ok(Line::Offer(offer)) => serde_json::to_value(Line::Offer(offer)).ok()?,
        Ok(Line::Cursor(_) | Line::Done(_)) => return None,
        // Of a text that is no JSON weir's words repeat nothing.
        Err(_) => serde_json::from_str(text).ok()?,
    };
    HeldBack::of(&line, "/capture")
}

/// `text`, an import line, where it holds a secret, as [`in_line`] looks.
pub fn in_import_line(text: &str) -> Option<HeldBack> {
    let line = match read_import_line(text) {
        Ok(line) => serde_json::from_str(&line.to_json()),
        Err(_) => serde_json::from_str(text),
    };
    HeldBack::of(&line.ok()?, "/import/capture")
}

/// The first text of `value` that holds a secret.
pub fn first_in(value: &Value) -> Option<Found> {
    in_place(value, &mut String::new(), false)
}

/// `words` for an answer that quotes them, or none where they hold a secret.
pub fn shown(words: &str) -> Option<&str> {
    first_secret_in_written(words).is_none().then_some(words)
}

/// `words`, which an adapter said, with the name of its form in place of each
/// secret that a known opening tells. A long run of mixed characters stays,
/// since the identifier of a record looks like one.
pub fn masked(words: &str) -> String {
    let look = |words: &str| first_secret(words, &KNOWN);
    let mut left = words.to_string();
    while let Some(found) = look(&left) {
        let held = span(&left, found, look);
        left.replace_range(held, &format!("[{}]", found.1));
    }
    left
}

/// The first text of `value`, which stands at `place`, that holds a secret;
/// a mixed run is none where `runs` says that they pass.
fn in_place(value: &Value, place: &mut String, runs: bool) -> Option<Found> {
    let look = |words: &str| {
        if runs {
            first_secret(words, &KNOWN)
        } else {
            first_secret_in_written(words)
        }
    };
    let found = |place: &str, words: &str| {
        let (line, form) = look(words)?;
        let held = span(words, (line, form), look);
        let units = |to: usize| words[..to].encode_utf16().count();
        Some(Found {
            field: place.to_owned(),
            line,
            letters: units(held.start)..units(held.end),
            form,
        })
    };
    match value {
        Value::String(words) => found(place, words),
        Value::Array(values) => values.iter().enumerate().find_map(|(number, value)| {
            under(place, &number.to_string(), |place| {
                in_place(value, place, runs)
            })
        }),
        Value::Object(values) => values.iter().find_map(|(key, value)| {
            found(place, key).or_else(|| {
                let runs = runs || (place == "/capture" && key == RAW);
                under(place, key, |place| in_place(value, place, runs))
            })
        }),
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

/// What `then` gives at the place `step` under `place`, which it leaves as it
/// was.
fn under<T>(place: &mut String, step: &str, then: impl FnOnce(&mut String) -> T) -> T {
    let above = place.len();
    place.push('/');
    place.push_str(&step.replace('~', "~0").replace('/', "~1"));
    let given = then(place);
    place.truncate(above);
    given
}

/// The bytes of `words` that hold `found`, what `look` finds in them: the
/// whole words, parted by white space, so that no part of the secret stands
/// outside. weir gives a secret's line and not its end, and none of its forms
/// but a private key goes past the white space behind it, so the first words
/// up to which `look` finds it end with it.
fn span(
    words: &str,
    found: (usize, SecretForm),
    look: impl Fn(&str) -> Option<(usize, SecretForm)>,
) -> Range<usize> {
    let mut parts: Vec<Range<usize>> = Vec::new();
    for part in words.split_whitespace() {
        let from = part.as_ptr() as usize - words.as_ptr() as usize;
        parts.push(from..from + part.len());
    }
    let last = parts.partition_point(|part| look(&words[..part.end]) != Some(found));
    let Some(opened) = parts.get(last).map(|part| part.end) else {
        return 0..words.len();
    };
    let first = parts[..=last].partition_point(|part| {
        look(&words[part.start..opened]).is_some_and(|(_, form)| form == found.1)
    });
    let from = parts[first.saturating_sub(1)].start;
    if found.1 != SecretForm::PrivateKey {
        return from..opened;
    }
    // A private key's block goes on while it takes in what stands behind it.
    let goes_on = |part: &Range<usize>| {
        let more = format!("{} x", &words[from..part.end]);
        !clean(&more, &Known::default()).words.ends_with(" x")
    };
    let rest = &parts[last..];
    let closed = rest.partition_point(goes_on);
    from..rest.get(closed).map_or(words.len(), |part| part.end)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // Made up, and joined here so that no file of the tree holds a secret's
    // form.
    pub(crate) fn token() -> String {
        ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].concat()
    }

    fn run_of_40() -> String {
        ["aB3dE5fG7hJ9kL2mN4pQ", "6rS8tU1vW3xY5zA7bC9d"].concat()
    }

    fn private_key() -> String {
        let line = |word: &str| format!("-----{word} PRIVATE {}-----", "KEY");
        format!("{}\nbm90IGEga2V5\nbm9uZQ==\n{}", line("BEGIN"), line("END"))
    }

    fn offered(field: &str, words: &str) -> Value {
        let mut line = json!({"capture": {
            "key": "mail/1",
            "source": "mail",
            "event_at": "2026-11-19T09:58:00Z",
        }});
        line["capture"][field] = json!(words);
        line
    }

    /// The letters that a place names are the whole secret and no more
    /// (intake, "The refusal for a secret names its place").
    #[test]
    fn each_form_is_marked_whole() {
        let cases = [
            (token(), SecretForm::Token),
            (format!("Bearer {}", "abc123/".repeat(4)), SecretForm::Token),
            (run_of_40(), SecretForm::MixedRun),
            (private_key(), SecretForm::PrivateKey),
        ];
        for (secret, form) in cases {
            for (before, after) in [
                ("", ""),
                ("Für 🛒:\n\n", " and so on.\nThe end."),
                ("a  ", "\n"),
            ] {
                let words = format!("{before}{secret}{after}");
                let found = first_in(&json!({ "words": words })).unwrap();
                let units: Vec<u16> = words.encode_utf16().collect();
                let held = String::from_utf16(&units[found.letters.clone()]).unwrap();
                let line = 1 + before.matches('\n').count();
                assert_eq!((found.field.as_str(), found.line), ("/words", line));
                assert_eq!((held, found.form), (secret.clone(), form));
            }
        }
    }

    /// A key of an object is named by the object, whose place repeats none.
    #[test]
    fn the_place_names_no_key_that_holds_one() {
        let mut line = offered("title", "A mail");
        line["capture"]["facts"] = json!({ token(): "x" });
        let found = in_line(&line.to_string(), |_| false).unwrap().found;
        assert_eq!(found.field, "/capture/facts");
    }

    /// What no record keeps does not count, and neither does a held key; a
    /// raw file's name can be a long identifier, and no token.
    #[test]
    fn what_a_line_is_not_refused_for() {
        let held = |line: &Value| in_line(&line.to_string(), |_| false).is_some();
        assert!(!held(&offered("not_a_field", &token())));
        assert!(held(&offered("title", &token())));
        let line = offered("title", &token()).to_string();
        assert_eq!(in_line(&line, |key| key.as_str() == "mail/1"), None);
        let mut raw = offered("title", "A mail");
        raw["capture"]["raw"] = json!([run_of_40()]);
        assert!(!held(&raw));
        raw["capture"]["raw"] = json!([token()]);
        assert!(held(&raw));
        assert_eq!(in_line("no JSON", |_| false), None);
    }

    /// Each secret that a known opening tells goes from an adapter's words,
    /// and the rest of them stays.
    #[test]
    fn masked_words_name_the_form_alone() {
        let words = format!(
            "{} and Bearer {}\n{} of {}",
            token(),
            "abc123/".repeat(4),
            private_key(),
            run_of_40()
        );
        assert_eq!(
            masked(&words),
            format!(
                "[a token with a known opening] and [a token with a known opening]\n\
                 [a private key] of {}",
                run_of_40()
            )
        );
    }
}
