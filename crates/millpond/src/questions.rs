//! The questions of an elaboration or a chore, in the one form of a
//! question: what curation may write of it, and its words for a person who
//! reads it (a-question-has-one-form-in-each-store-and-on-each-page).
//!
//! [`out_of_form`] and [`wrong`] hold a run's file to the form before an
//! event is written, each word of `answer` and `takes` among it. A reader
//! refuses none: [`said`] gives a question whose words this build does not
//! know as one that is answered in words, and hides no part of it.

use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::events::v1;
use crate::store::read::Batch;

/// The most parts that a question of curation's holds.
const MOST_PARTS: usize = 3;

/// The most characters of a part's or an option's id.
const LONGEST_ID: usize = 64;

/// The fields of a part, of an option, of a suggestion and of an `only_if`.
const PART: &[&str] = &[
    "id",
    "text",
    "answer",
    "optional",
    "options",
    "least",
    "most",
    "takes",
    "long",
    "draft",
    "suggestions",
    "unit",
    "start",
    "only_if",
];
const OPTION: &[&str] = &["id", "label", "detail"];
const SUGGESTION: &[&str] = &["text", "from"];
const ONLY_IF: &[&str] = &["question", "option"];

/// What a question of another tool's can hold and curation's cannot, since
/// nothing is worked out yet.
const NOT_CURATIONS: &[&str] = &["advice", "view", "writes"];

/// Each word of `answer`, with the fields that belong to it.
const ANSWERS: &[(&str, &[&str])] = &[
    (WORDS, &["takes", "long", "draft", "suggestions"]),
    (ONE, &["options"]),
    (SEVERAL, &["options", "least", "most"]),
    (NUMBER, &["least", "most", "unit", "start"]),
];
const WORDS: &str = "words";
const ONE: &str = "one";
const SEVERAL: &str = "several";
const NUMBER: &str = "number";

/// Each word of `takes`, with what it asks of a person.
const TAKES: &[(&str, &str)] = &[
    ("email", "an email address"),
    ("link", "a link"),
    ("date", "a date"),
];

/// What keeps `questions`, as a run's file gives them, from being read: a
/// field that no part has or that curation does not give, one that is
/// missing or of another type, and a list with nothing in it. Each is one
/// text, which names its place.
pub(crate) fn out_of_form(questions: &Value) -> Vec<String> {
    let Some(parts) = questions.as_array() else {
        let why = if questions.get("view").is_some() {
            "its `questions` holds `view`, which curation does not give: it must be a list of parts"
        } else {
            "its `questions` is not a list"
        };
        return vec![why.into()];
    };
    let mut wrong = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let place = format!("questions[{at}]");
        let before = wrong.len();
        unknown(part, &place, PART, &mut wrong);
        for (list, fields) in [("options", OPTION), ("suggestions", SUGGESTION)] {
            let Some(entries) = part.get(list).and_then(Value::as_array) else {
                continue;
            };
            if entries.is_empty() {
                wrong.push(format!("its `{place}.{list}` is empty"));
            }
            for (at, entry) in entries.iter().enumerate() {
                let place = format!("{place}.{list}[{at}]");
                if list == "options" {
                    read::<v1::CurationOption>(entry, &place, fields, &mut wrong);
                } else {
                    read::<v1::Suggestion>(entry, &place, fields, &mut wrong);
                }
            }
        }
        if let Some(only_if) = part.get("only_if") {
            let place = format!("{place}.only_if");
            read::<v1::OnlyIf>(only_if, &place, ONLY_IF, &mut wrong);
        }
        // What is wrong inside the part is told by its own place alone.
        if wrong.len() == before {
            read::<v1::CurationQuestion>(part, &place, PART, &mut wrong);
        }
    }
    wrong
}

/// Adds why `value`, at `place`, is no object of `fields` that reads as `T`.
fn read<T: DeserializeOwned>(value: &Value, place: &str, fields: &[&str], wrong: &mut Vec<String>) {
    let before = wrong.len();
    unknown(value, place, fields, wrong);
    if wrong.len() > before {
        return;
    }
    if let Err(error) = serde_json::from_value::<T>(value.clone()) {
        wrong.push(format!("its `{place}` does not read: {error}"));
    }
}

/// Adds each field of `value`, at `place`, that is none of `fields`, or that
/// it is no object.
fn unknown(value: &Value, place: &str, fields: &[&str], wrong: &mut Vec<String>) {
    let Some(object) = value.as_object() else {
        wrong.push(format!(
            "its `{place}` is of an invalid type: it must be an object"
        ));
        return;
    };
    for key in object.keys().filter(|key| !fields.contains(&key.as_str())) {
        wrong.push(if NOT_CURATIONS.contains(&key.as_str()) {
            format!("its `{place}` holds `{key}`, which curation does not give")
        } else {
            format!("its `{place}` holds `{key}`, which is no field of a question")
        });
    }
}

/// What the form refuses of `parts`, which read: each is one text, which
/// names its part and the word that is wrong.
pub(crate) fn wrong(parts: &[v1::CurationQuestion]) -> Vec<String> {
    let mut wrong = Vec::new();
    if parts.len() > MOST_PARTS {
        wrong.push(format!("its `questions` holds more than {MOST_PARTS}"));
    }
    for (at, part) in parts.iter().enumerate() {
        let place = format!("questions[{at}]");
        wrong_words(part, &place, &mut wrong);
        wrong_answer(part, &place, &mut wrong);
    }
    wrong_ids(parts, &mut wrong);
    wrong_waits(parts, &mut wrong);
    wrong
}

/// Each text of `part` that is empty, and each id that is none.
fn wrong_words(part: &v1::CurationQuestion, place: &str, wrong: &mut Vec<String>) {
    let mut texts = vec![("text".to_string(), &part.text)];
    let mut ids = Vec::new();
    texts.extend(part.draft.iter().map(|draft| ("draft".into(), &draft.0)));
    texts.extend(part.unit.iter().map(|unit| ("unit".into(), &unit.0)));
    ids.extend(part.id.iter().map(|id| ("id".to_string(), &id.0)));
    for (at, option) in part.options.iter().enumerate() {
        ids.push((format!("options[{at}].id"), &option.id.0));
        texts.push((format!("options[{at}].label"), &option.label.0));
        texts.push((format!("options[{at}].detail"), &option.detail.0));
    }
    for (at, suggestion) in part.suggestions.iter().enumerate() {
        texts.push((format!("suggestions[{at}].text"), &suggestion.text.0));
        texts.push((format!("suggestions[{at}].from"), &suggestion.from.0));
    }
    for (field, text) in texts {
        if text.is_empty() {
            wrong.push(format!("its `{place}.{field}` is empty"));
        }
    }
    for (field, id) in ids {
        if !is_id(id) {
            wrong.push(format!(
                "its `{place}.{field}` is `{id}`, not lowercase words and digits joined by `-`, \
                 {LONGEST_ID} characters at the most"
            ));
        }
    }
}

/// Whether `text` is the id of a part or of an option.
fn is_id(text: &str) -> bool {
    let sound = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    text.len() <= LONGEST_ID
        && text
            .split('-')
            .all(|word| !word.is_empty() && word.chars().all(sound))
}

/// How `part` is answered, in the word that it gives, and `words` where it
/// gives none.
fn answer_of(part: &v1::CurationQuestion) -> &str {
    part.answer.as_ref().map_or(WORDS, |answer| &answer.0)
}

/// The words of `known`, for a refusal.
fn listed<T>(known: &[(&str, T)]) -> String {
    let words: Vec<String> = known.iter().map(|(word, _)| format!("`{word}`")).collect();
    words.join(", ")
}

/// A word of `answer` or `takes` that is not known, a field that does not
/// belong to the answer, a choice with nothing to pick, and bounds that no
/// answer can keep.
fn wrong_answer(part: &v1::CurationQuestion, place: &str, wrong: &mut Vec<String>) {
    if let Some(takes) = &part.takes {
        if !TAKES.iter().any(|(word, _)| word == takes) {
            let known = listed(TAKES);
            wrong.push(format!(
                "its `{place}.takes` is `{takes}`, which is none of {known}"
            ));
        }
    }
    let answer = answer_of(part);
    let Some((_, belongs)) = ANSWERS.iter().find(|(word, _)| *word == answer) else {
        let known = listed(ANSWERS);
        wrong.push(format!(
            "its `{place}.answer` is `{answer}`, which is none of {known}"
        ));
        return;
    };
    let given = [
        ("options", !part.options.is_empty()),
        ("least", part.least.is_some()),
        ("most", part.most.is_some()),
        ("takes", part.takes.is_some()),
        ("long", part.long.is_some()),
        ("draft", part.draft.is_some()),
        ("suggestions", !part.suggestions.is_empty()),
        ("unit", part.unit.is_some()),
        ("start", part.start.is_some()),
    ];
    for (field, _) in given.iter().filter(|(_, given)| *given) {
        if !belongs.contains(field) {
            wrong.push(format!(
                "its `{place}` holds `{field}`, which does not belong to the answer `{answer}`"
            ));
        }
    }
    if belongs.contains(&"options") && part.options.is_empty() {
        wrong.push(format!(
            "its `{place}` has the answer `{answer}` and gives no `options`"
        ));
    }
    if belongs.contains(&"least") {
        wrong_bounds(part, place, answer == SEVERAL, wrong);
    }
}

/// Bounds of `part` that cross, a start outside them and, where they count
/// options, one that is no count, that asks for more than there are or that
/// lets nobody pick one.
fn wrong_bounds(
    part: &v1::CurationQuestion,
    place: &str,
    counts_options: bool,
    wrong: &mut Vec<String>,
) {
    let (least, most) = (part.least, part.most);
    if let (Some(least), Some(most)) = (least, most) {
        if least > most {
            wrong.push(format!(
                "its `{place}.least` is {least}, above its `most`, {most}"
            ));
        }
    }
    if let Some(start) = part.start {
        if least.is_some_and(|least| start < least) || most.is_some_and(|most| start > most) {
            wrong.push(format!(
                "its `{place}.start` is {start}, outside its `least` and `most`"
            ));
        }
    }
    if !counts_options {
        return;
    }
    for (field, count) in [("least", least), ("most", most)] {
        if let Some(count) = count.filter(|count| *count < 0.0 || count.fract() != 0.0) {
            wrong.push(format!(
                "its `{place}.{field}` is {count}, which is no number of options"
            ));
        }
    }
    if most == Some(0.0) {
        wrong.push(format!(
            "its `{place}.most` is 0, and an answer picks one option or more"
        ));
    }
    let options = part.options.len();
    if let Some(least) = least.filter(|least| options > 0 && *least > options as f64) {
        wrong.push(format!(
            "its `{place}.least` is {least}, and it gives {options} options"
        ));
    }
}

/// Each part with no id where another has one, and each id that two parts,
/// or two options of a part, have.
fn wrong_ids(parts: &[v1::CurationQuestion], wrong: &mut Vec<String>) {
    let ids: Vec<Option<&str>> = parts
        .iter()
        .map(|part| part.id.as_ref().map(|id| id.0.as_str()))
        .collect();
    let some = ids.iter().any(Option::is_some);
    for (at, id) in ids.iter().enumerate() {
        let Some(id) = id else {
            if some {
                wrong.push(format!(
                    "its `questions[{at}]` has no `id`, and each part has one or none has"
                ));
            }
            continue;
        };
        if let Some(first) = ids[..at].iter().position(|held| *held == Some(*id)) {
            wrong.push(format!(
                "its `questions[{at}].id` is `{id}`, the id of `questions[{first}]` too"
            ));
        }
    }
    for (at, part) in parts.iter().enumerate() {
        for (place, option) in part.options.iter().enumerate() {
            let id = &option.id.0;
            let first = part.options[..place]
                .iter()
                .position(|held| held.id.0 == *id);
            if let Some(first) = first {
                wrong.push(format!(
                    "its `questions[{at}].options[{place}].id` is `{id}`, the id of \
                     `options[{first}]` too"
                ));
            }
        }
    }
}

/// The place in `parts` of the part that `part` waits on.
fn waits_on(parts: &[v1::CurationQuestion], part: &v1::CurationQuestion) -> Option<usize> {
    let question = &part.only_if.as_ref()?.question.0;
    parts
        .iter()
        .position(|held| held.id.as_ref().is_some_and(|id| id.0 == *question))
}

/// Each `only_if` that names no part or no option of it, or that leads back
/// to its own part, which nobody would then be asked.
fn wrong_waits(parts: &[v1::CurationQuestion], wrong: &mut Vec<String>) {
    for (at, part) in parts.iter().enumerate() {
        let Some(only_if) = &part.only_if else {
            continue;
        };
        let (question, option) = (&only_if.question.0, &only_if.option.0);
        let Some(first) = waits_on(parts, part) else {
            wrong.push(format!(
                "its `questions[{at}].only_if` names the part `{question}`, and no part has that \
                 id"
            ));
            continue;
        };
        if !parts[first].options.iter().any(|held| held.id.0 == *option) {
            wrong.push(format!(
                "its `questions[{at}].only_if` names the option `{option}`, which the part \
                 `{question}` does not give"
            ));
        }
        let mut next = Some(first);
        for _ in 0..parts.len() {
            if next == Some(at) {
                wrong.push(format!(
                    "its `questions[{at}].only_if` names `{question}`, which waits on this part \
                     itself"
                ));
                break;
            }
            next = next.and_then(|on| waits_on(parts, &parts[on]));
        }
    }
}

/// Each entry of `elaborations` and of `chores`, of the batch `batch`, that
/// asks something: the entry, what it is about, and for each part of its
/// question the lines of [`said`].
pub(crate) fn asked(
    batch: &str,
    elaborations: &[v1::Elaboration],
    chores: &[v1::Chore],
) -> Vec<Value> {
    let of_elaborations = elaborations.iter().enumerate().map(|(at, elaboration)| {
        let intents = elaboration.intents.iter().map(|name| name.0.as_str());
        let about: Vec<&str> = intents.collect();
        (format!("elaborations[{at}]"), about, &elaboration.questions)
    });
    let of_chores = chores.iter().enumerate().map(|(at, chore)| {
        let about = vec![chore.signal.0.as_str()];
        (format!("chores[{at}]"), about, &chore.questions)
    });
    of_elaborations
        .chain(of_chores)
        .filter(|(_, _, questions)| !questions.is_empty())
        .map(|(entry, about, questions)| {
            json!({
                "batch": batch,
                "entry": entry,
                "about": about,
                "asks": said(questions),
            })
        })
        .collect()
}

/// What each of `batches` asks, as [`asked`] gives it, in their order.
pub(crate) fn asked_by(batches: &[Batch]) -> Vec<Value> {
    batches
        .iter()
        .map(|batch| &batch.passed)
        .flat_map(|passed| asked(&passed.batch.0, &passed.elaborations, &passed.chores))
        .collect()
}

/// Each of `parts` in plain words, one list of lines for each: what it asks,
/// when it is asked, how a person answers it, and each option, suggestion
/// and draft. A word of `answer` or `takes` that this build does not know
/// takes words, its options stand to be read, and no part is left out.
pub(crate) fn said(parts: &[v1::CurationQuestion]) -> Vec<Vec<String>> {
    parts.iter().map(|part| said_of(parts, part)).collect()
}

fn said_of(parts: &[v1::CurationQuestion], part: &v1::CurationQuestion) -> Vec<String> {
    let mut lines = vec![part.text.clone()];
    lines.extend(waits_for(parts, part));
    let answer = answer_of(part);
    lines.push(match answer {
        ONE if !part.options.is_empty() => {
            "Pick one of these, or answer in your own words:".to_string()
        }
        SEVERAL if !part.options.is_empty() => {
            let many = between(part.least, part.most).unwrap_or_else(|| "any".into());
            format!("Pick {many} of these, or answer in your own words:")
        }
        NUMBER => {
            let bounds = between(part.least, part.most);
            let bounds = bounds.map_or(String::new(), |bounds| format!(", {bounds}"));
            let unit = part.unit.as_ref();
            let unit = unit.map_or(String::new(), |unit| format!(", in {}", unit.0));
            format!("Answer with a number{bounds}{unit}.")
        }
        _ => {
            let takes = part.takes.as_deref();
            let takes = takes.and_then(|takes| TAKES.iter().find(|(word, _)| *word == takes));
            match takes {
                Some((_, what)) => format!("Answer with {what}."),
                None => "Answer in words.".to_string(),
            }
        }
    });
    for option in &part.options {
        lines.push(format!("- {}: {}", option.label.0, option.detail.0));
    }
    if let Some(start) = part.start {
        lines.push(format!(
            "It starts at {start}, which is no answer until you set it."
        ));
    }
    if part.long == Some(true) {
        lines.push("The answer can take more than one line.".into());
    }
    for suggestion in &part.suggestions {
        let (text, from) = (&suggestion.text.0, &suggestion.from.0);
        lines.push(format!("Suggested: {text} (found in: {from})"));
    }
    if let Some(draft) = &part.draft {
        lines.push(format!("A draft to change: {}", draft.0));
    }
    if part.optional == Some(true) {
        lines.push("It can stay empty.".into());
    }
    lines
}

/// When `part` is asked, where it waits on an option of another part that a
/// person can pick.
fn waits_for(parts: &[v1::CurationQuestion], part: &v1::CurationQuestion) -> Option<String> {
    let on = &parts[waits_on(parts, part)?];
    if ![ONE, SEVERAL].contains(&answer_of(on)) {
        return None;
    }
    let picked = &part.only_if.as_ref()?.option.0;
    let option = on.options.iter().find(|option| option.id.0 == *picked)?;
    Some(format!(
        "Asked only if you pick \"{}\" for \"{}\"",
        option.label.0, on.text
    ))
}

/// The bounds `least` and `most` in words, none where neither is given.
fn between(least: Option<f64>, most: Option<f64>) -> Option<String> {
    match (least, most) {
        (Some(least), Some(most)) if least == most => Some(format!("{least}")),
        (Some(least), Some(most)) => Some(format!("{least} to {most}")),
        (Some(least), None) => Some(format!("{least} or more")),
        (None, Some(most)) => Some(format!("{most} at the most")),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(questions: &Value) -> Vec<v1::CurationQuestion> {
        serde_json::from_value(questions.clone()).unwrap()
    }

    /// What is wrong with `questions`, as a run's file gives them.
    fn refused(questions: &Value) -> Vec<String> {
        let unread = out_of_form(questions);
        if unread.is_empty() {
            wrong(&parts(questions))
        } else {
            unread
        }
    }

    /// The one text of what is wrong with `questions`, which holds each of
    /// `words`.
    fn refuses(questions: Value, words: &[&str]) {
        let why = refused(&questions);
        assert_eq!(why.len(), 1, "{questions}: {why:?}");
        for word in words {
            assert!(why[0].contains(word), "{word:?} in {why:?}");
        }
    }

    fn sides() -> Value {
        json!([
            {"id": "show", "label": "Show the price", "detail": "From the call on Monday"},
            {"id": "leave", "label": "Leave the price out", "detail": "From the mail on Tuesday"},
        ])
    }

    /// Three parts: one of two options, words with a suggestion that wait on
    /// the first, and a number.
    fn three() -> Value {
        json!([
            {"id": "cost", "text": "Should the page show the price?", "answer": "one", "options": sides()},
            {
                "id": "from", "text": "Who answers a question of it?", "answer": "words",
                "takes": "email", "optional": true,
                "suggestions": [{"text": "help@example.com", "from": "The page's footer"}],
                "only_if": {"question": "cost", "option": "show"},
            },
            {
                "id": "limit", "text": "Up to which sum?", "answer": "number",
                "least": 0, "most": 1000, "unit": "pounds", "start": 500,
            },
        ])
    }

    #[test]
    fn each_kind_of_answer_is_taken() {
        let several = json!([{
            "text": "Which?", "answer": "several", "least": 1, "most": 2, "options": sides(),
        }]);
        let words = json!([{"text": "What?", "long": true, "draft": "It is on its way."}]);
        let bare = json!([{"text": "What?"}, {"text": "Where?"}]);
        for questions in [three(), several, words, bare, json!([])] {
            assert_eq!(refused(&questions), Vec::<String>::new(), "{questions}");
        }
    }

    /// Each example that the store's own schema gives of a question of
    /// curation's is taken.
    #[test]
    fn each_example_of_the_form_is_taken() {
        let shared: Value = serde_json::from_str(v1::SCHEMA.shared.unwrap()).unwrap();
        let examples = shared["$defs"]["curation_question"]["examples"].as_array();
        let examples = examples.unwrap();
        assert!(!examples.is_empty());
        for example in examples {
            assert_eq!(refused(&json!([example])), Vec::<String>::new());
        }
    }

    #[test]
    fn an_unknown_word_is_named_with_its_part() {
        refuses(
            json!([{"text": "What?"}, {"text": "Which?", "answer": "onee"}]),
            &["`questions[1].answer`", "`onee`", "`several`"],
        );
        refuses(
            json!([{"text": "Where?", "takes": "mail"}]),
            &["`questions[0].takes`", "`mail`", "`email`"],
        );
    }

    #[test]
    fn a_field_of_another_answer_is_refused() {
        for (answer, field, value) in [
            ("number", "options", sides()),
            ("number", "takes", json!("date")),
            ("words", "options", sides()),
            ("words", "least", json!(1)),
            ("words", "unit", json!("days")),
        ] {
            let mut part = json!({"text": "Which?", "answer": answer});
            part[field] = value;
            let named = [format!("`{field}`"), format!("`{answer}`")];
            refuses(json!([part]), &["`questions[0]`", &named[0], &named[1]]);
        }
        let unnamed = json!([{"text": "Which?", "options": sides()}]);
        refuses(unnamed, &["`options`", "`words`"]);
        let nothing = json!([{"text": "Which?", "answer": "one"}]);
        refuses(nothing, &["`questions[0]`", "no `options`"]);
    }

    #[test]
    fn what_curation_does_not_give_is_refused() {
        for (field, value) in [
            (
                "advice",
                json!({"option": "show", "why": "It is asked for."}),
            ),
            ("writes", json!([])),
            ("view", json!("pages")),
        ] {
            let mut questions = three();
            questions[0][field] = value;
            let named = format!("`{field}`");
            refuses(questions, &["`questions[0]`", &named, "does not give"]);
        }
        let mut questions = three();
        questions[0]["options"][1]["writes"] = json!([]);
        refuses(questions, &["`questions[0].options[1]`", "`writes`"]);
        let set = json!({"questions": three(), "view": "pages"});
        refuses(set, &["`view`", "does not give"]);
    }

    #[test]
    fn a_field_that_does_not_read_is_named_by_its_place() {
        let mut questions = three();
        questions[0]["options"][1] = json!({"id": "leave", "label": "Leave it out"});
        refuses(questions, &["`questions[0].options[1]`", "`detail`"]);
        let mut questions = three();
        questions[1]["suggestions"][0]["from"] = Value::Null;
        refuses(questions, &["`questions[1].suggestions[0]`"]);
        let mut questions = three();
        questions[1]["only_if"] = json!({"question": "cost", "is": "show"});
        refuses(questions, &["`questions[1].only_if`", "`is`"]);
        refuses(json!([{"answer": "words"}]), &["`questions[0]`", "`text`"]);
        refuses(
            json!([{"text": "Which?", "answer": "one", "options": []}]),
            &["`questions[0].options`", "empty"],
        );
    }

    #[test]
    fn ids_are_each_parts_or_no_parts() {
        let mut one_without = three();
        one_without[2].as_object_mut().unwrap().remove("id");
        refuses(one_without, &["`questions[2]`", "no `id`"]);
        let mut twice = three();
        twice[2]["id"] = json!("cost");
        refuses(twice, &["`questions[2].id`", "`cost`", "`questions[0]`"]);
        let mut wrong_form = three();
        wrong_form[2]["id"] = json!("The limit");
        refuses(wrong_form, &["`questions[2].id`", "`The limit`"]);
        let mut options = three();
        options[0]["options"][1]["id"] = json!("show");
        refuses(options, &["`questions[0].options[1].id`", "`show`"]);
    }

    #[test]
    fn an_only_if_names_an_option_that_is_there() {
        let mut no_part = three();
        no_part[1]["only_if"]["question"] = json!("price");
        refuses(no_part, &["`questions[1].only_if`", "`price`"]);
        let mut no_option = three();
        no_option[1]["only_if"]["option"] = json!("hide");
        refuses(no_option, &["`questions[1].only_if`", "`hide`", "`cost`"]);
        let mut itself = three();
        itself[0]["only_if"] = json!({"question": "cost", "option": "show"});
        refuses(itself, &["`questions[0].only_if`", "itself"]);
        let unnamed = json!([
            {"text": "Which?", "answer": "one", "options": sides()},
            {"text": "Who?", "only_if": {"question": "cost", "option": "show"}},
        ]);
        refuses(unnamed, &["`questions[1].only_if`", "`cost`"]);
    }

    #[test]
    fn bounds_that_no_answer_keeps_are_refused() {
        for (least, most, start, word) in [(5, 1, None, "above"), (0, 5, Some(6), "outside")] {
            let mut part = json!({"text": "How many?", "answer": "number"});
            part["least"] = json!(least);
            part["most"] = json!(most);
            if let Some(start) = start {
                part["start"] = json!(start);
            }
            refuses(json!([part]), &["`questions[0].", word]);
        }
        for (least, word) in [(json!(3), "2 options"), (json!(0.5), "no number")] {
            let part = json!({
                "text": "Which?", "answer": "several", "least": least, "options": sides(),
            });
            refuses(json!([part]), &["`questions[0].least`", word]);
        }
        let none = json!([{
            "text": "Which?", "answer": "several", "most": 0, "options": sides(),
        }]);
        refuses(none, &["`questions[0].most`", "is 0"]);
        let up_to_none = json!([{"text": "How many?", "answer": "number", "most": 0}]);
        assert_eq!(refused(&up_to_none), Vec::<String>::new());
    }

    /// Each set of the table that every judge of a question shares is asked
    /// by a run's file or refused, as its `asked` says. The table is a copy,
    /// byte for byte, and is never edited here.
    #[test]
    fn each_case_of_the_shared_table_is_judged_as_it_says() {
        let table: Value = serde_json::from_str(include_str!("questions/cases.json")).unwrap();
        let cases = table["asks"].as_array().unwrap();
        assert!(!cases.is_empty());
        let otherwise: Vec<String> = cases
            .iter()
            .filter_map(|case| {
                let why = refused(&case["set"]["questions"]);
                let asked = case["asked"].as_bool().unwrap();
                (why.is_empty() != asked).then(|| format!("{}: {why:?}", case["case"]))
            })
            .collect();
        assert_eq!(otherwise, Vec::<String>::new());
    }

    #[test]
    fn a_question_is_said_in_plain_words() {
        let said = said(&parts(&three()));
        assert_eq!(
            said[0],
            [
                "Should the page show the price?",
                "Pick one of these, or answer in your own words:",
                "- Show the price: From the call on Monday",
                "- Leave the price out: From the mail on Tuesday",
            ]
        );
        assert_eq!(
            said[1],
            [
                "Who answers a question of it?",
                "Asked only if you pick \"Show the price\" for \"Should the page show the price?\"",
                "Answer with an email address.",
                "Suggested: help@example.com (found in: The page's footer)",
                "It can stay empty.",
            ]
        );
        assert_eq!(
            said[2],
            [
                "Up to which sum?",
                "Answer with a number, 0 to 1000, in pounds.",
                "It starts at 500, which is no answer until you set it.",
            ]
        );
        let bare = super::said(&parts(&json!([{"text": "What is the street now?"}])));
        assert_eq!(bare, [["What is the street now?", "Answer in words."]]);
    }

    /// A word that this build does not know takes words. Its options stand
    /// to be read, and a part that waits on one of them is not hidden.
    #[test]
    fn a_word_that_is_not_known_is_said_as_words() {
        let mut questions = three();
        questions[0]["answer"] = json!("in_order");
        questions[1]["takes"] = json!("phone_number");
        let said = said(&parts(&questions));
        assert_eq!(said.len(), 3);
        assert_eq!(said[0][1], "Answer in words.");
        assert_eq!(said[0][2], "- Show the price: From the call on Monday");
        assert_eq!(said[1][1], "Answer in words.");
    }
}
