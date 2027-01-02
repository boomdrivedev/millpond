//! A capture that holds a secret is refused where it comes in, through the
//! binary: by the intake, by a run of an adapter and by an import. The
//! refusal names the place, and no part of the value stands in an answer, on
//! standard error or in any file of the host (intake, "A capture that holds a
//! secret is refused before anything is kept", "The refusal for a secret
//! names its place"; adapter-runs, "A run names what it could not take for a
//! secret"; no-tool-repeats-a-secret-or-a-private-name). Each secret is made
//! up, and joined here so that no file of the tree holds a secret's form.

use std::process::Output;

use serde_json::{json, Value};

use crate::common::{release_line, write_notes, World, HOST};

const NOW: &str = "2026-11-19T10:03:00Z";

/// The key of the capture that holds no secret.
const CLEAN: &str = "release/github/boomdrivedev/flume/0.97.0";

fn token() -> String {
    ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].concat()
}

fn run_of_40() -> String {
    ["aB3dE5fG7hJ9kL2mN4pQ", "6rS8tU1vW3xY5zA7bC9d"].concat()
}

fn private_key() -> String {
    let line = |word: &str| format!("-----{word} PRIVATE {}-----", "KEY");
    let body = ["bm90IGEga2V5", "IG9mIGFueW9uZQ"].concat();
    format!("{}\n{body}\n{}", line("BEGIN"), line("END"))
}

/// A mail as an adapter offers it, with the raw file `mail.txt`.
fn mail(n: usize) -> Value {
    json!({"capture": {
        "key": format!("mail/{n}"),
        "source": "mail",
        "event_at": "2026-11-19T09:58:00Z",
        "title": "A mail",
        "url": "https://mail.example/1",
        "raw": ["mail.txt"],
        "excerpt": {
            "text": "Hello",
            "kind": "ask",
            "asserted_by": "ada",
            "assertion": "Ada asks this.",
            "subjects": ["mail"],
            "argues_with": [],
            "position": "body",
        },
    }})
}

/// The mail `n` with `words` at `field`.
fn mail_with(n: usize, field: &str, words: &str) -> String {
    let mut mail = mail(n);
    *mail.pointer_mut(field).unwrap() = json!(words);
    mail.to_string()
}

/// Asserts that no eight letters in a row of a line of `secret` stand in
/// `text`, which `what` names.
fn holds_no_part(what: &str, text: &str, secret: &str) {
    for line in secret.lines().filter(|line| !line.starts_with('-')) {
        for from in 0..=line.len() - 8 {
            assert!(
                !text.contains(&line[from..from + 8]),
                "{what} holds a part of the secret"
            );
        }
    }
}

/// Asserts that no part of `secret` stands in `output` or in a file or a
/// name under the world's home, where the host keeps its store, its bank, its
/// log and each adapter's status.
fn kept_nowhere(world: &World, output: &Output, secret: &str) {
    let said = [
        ("standard output", &output.stdout),
        ("standard error", &output.stderr),
    ];
    for (what, bytes) in said {
        holds_no_part(what, &String::from_utf8_lossy(bytes), secret);
    }
    for (path, bytes) in world.tree("home") {
        let name = path.display().to_string();
        holds_no_part("a file's name", &name, secret);
        let text = String::from_utf8_lossy(bytes.as_deref().unwrap_or_default()).into_owned();
        holds_no_part(&name, &text, secret);
    }
}

fn answer(output: &Output) -> Value {
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// A secret of each form, in the words, the title, the link and the note of a
/// capture, is refused with its place, and the line beside it is taken.
#[test]
fn the_intake_refuses_a_secret_and_names_its_place() {
    let world = World::new("");
    let raw = world.path("raw");
    write_notes(&raw, "flume", "0.97.0");
    std::fs::write(raw.join("mail.txt"), "a mail\n").unwrap();
    let cases = [
        (
            "/capture/excerpt/text",
            token(),
            "a token with a known opening",
        ),
        (
            "/capture/title",
            run_of_40(),
            "a long run of mixed characters",
        ),
        ("/capture/url", token(), "a token with a known opening"),
        ("/capture/excerpt/assertion", private_key(), "a private key"),
    ];
    for (n, (field, secret, form)) in cases.iter().enumerate() {
        // Letters of two UTF-16 units stand before it.
        let words = format!("Für 🛒:\nsee {secret} there");
        let lines = [
            mail_with(n, field, &words),
            release_line("flume", "0.97.0", "0.95.1", "2026-11-19T09:59:00Z"),
        ];
        let args = ["land", "--raw-dir", raw.to_str().unwrap()];
        let output = world.millpond(&args, NOW, &lines.join("\n"));
        let report = answer(&output);
        let refused = report["refused"].as_array().unwrap();
        assert_eq!(refused.len(), 1, "{field}");
        assert_eq!(refused[0]["line"], 1, "{field}");
        assert_eq!(refused[0]["key"], format!("mail/{n}"));
        let place = &refused[0]["secret"];
        assert_eq!(place["field"], *field);
        assert_eq!(place["line"], 2, "{field}");
        assert_eq!(place["form"], *form, "{field}");
        let units: Vec<u16> = words.encode_utf16().collect();
        let at = |name: &str| usize::try_from(place[name].as_u64().unwrap()).unwrap();
        let held = String::from_utf16(&units[at("from")..at("to")]).unwrap();
        assert_eq!(held, *secret, "{field}");
        kept_nowhere(&world, &output, secret);
        assert!(
            world.tree("home/data/millpond/local/mail").is_empty(),
            "{field}"
        );
    }
    assert_eq!(world.events(), ["v1.CaptureTaken"]);
}

/// A secret past the limit that cuts an excerpt is found too.
#[test]
fn a_secret_behind_the_cut_is_found() {
    let world = World::new("");
    let mut line = mail(0);
    line["capture"]["raw"] = json!([]);
    line["capture"]["excerpt"]["text"] = json!(format!("{}\n{}", "word ".repeat(400), token()));
    let output = world.millpond(&["land", "--limit", "512"], NOW, &line.to_string());
    let report = answer(&output);
    assert_eq!(report["refused"][0]["secret"]["line"], 2, "{report}");
    kept_nowhere(&world, &output, &token());
}

/// A key or a source that holds a secret is not repeated to name the capture,
/// and neither is a value of a line that weir cannot read.
#[test]
fn a_refusal_repeats_no_key_no_source_and_no_value() {
    let world = World::new("");
    let lines = [
        mail_with(0, "/capture/key", &format!("mail/{}", token())),
        mail_with(1, "/capture/source", &token()),
        mail_with(2, "/capture/event_at", &token()),
        mail_with(3, "/capture/excerpt/kind", &token()),
    ];
    let output = world.millpond(&["land"], NOW, &lines.join("\n"));
    let report = answer(&output);
    let refused = report["refused"].as_array().unwrap();
    let fields: Vec<&str> = refused
        .iter()
        .map(|refused| refused["secret"]["field"].as_str().unwrap())
        .collect();
    assert_eq!(
        fields,
        [
            "/capture/key",
            "/capture/source",
            "/capture/event_at",
            "/capture/excerpt/kind"
        ]
    );
    assert_eq!(refused[0].get("key"), None);
    assert_eq!(refused[1]["key"], "mail/1");
    kept_nowhere(&world, &output, &token());
}

/// A run whose adapter brings a mail with a secret takes the rest, moves its
/// cursor, and names the mail by its source, its key and the place, in its
/// answer and in the status that the host keeps.
#[test]
fn a_run_names_the_record_that_holds_a_secret() {
    let world = World::new("");
    let mut clean = mail(1);
    clean["capture"]["raw"] = json!([]);
    let mut held = mail(0);
    held["capture"]["raw"] = json!([]);
    held["capture"]["excerpt"]["text"] = json!(format!("the key is {}", token()));
    let failed = json!({"done": {"listed": 3, "failed": [
        {"what": "mail/2", "why": format!("{} is no address", token())},
    ]}});
    let lines = [
        clean.to_string(),
        held.to_string(),
        json!({"cursor": "2"}).to_string(),
        failed.to_string(),
    ];
    std::fs::create_dir_all(world.path("adapters")).unwrap();
    std::fs::write(world.path("adapters/lines"), lines.join("\n")).unwrap();
    let script = world.script("adapters/mail", "#!/bin/sh\ncat lines\n");
    std::fs::write(
        world.path("adapters/adapter.toml"),
        format!(
            "[adapter.mail]\ncommand = [\"{}\"]\nconfig = \"config.schema.json\"\nsecrets = []\n",
            script.display()
        ),
    )
    .unwrap();
    std::fs::write(world.path("adapters/config.schema.json"), "{}\n").unwrap();
    world.set_settings(&format!(
        "[adapters.mail]\nhost = \"{HOST}\"\nschedule = \"*/5 * * * *\"\n"
    ));
    let output = world.millpond(&["tick"], NOW, "");
    let tick = answer(&output);
    let status = world.millpond(&["status"], NOW, "");
    let kept = &answer(&status)["adapters"]["mail"];
    assert_eq!(kept["cursor"], "2");
    for report in [&tick["ran"][0]["report"], &kept["status"]["report"]] {
        assert_eq!(report["taken"], json!(["mail/1"]));
        assert_eq!(report["complete"], true);
        let refused = &report["refused"][0];
        assert_eq!(refused["key"], "mail/0");
        assert_eq!(refused["secret"]["field"], "/capture/excerpt/text");
        let why = refused["reason"].as_str().unwrap();
        assert!(why.contains("source `mail`"), "{why}");
        assert_eq!(report["failed"][0]["what"], "mail/2");
    }
    kept_nowhere(&world, &output, &token());
    kept_nowhere(&world, &status, &token());
}

/// An import refuses the line that holds a secret and writes the other.
#[test]
fn an_import_refuses_a_secret_by_its_line() {
    let world = World::new("");
    let line = |key: &str, title: &str| {
        json!({"import": {
            "capture": {"key": key, "source": "mail", "event_at": "2026-11-19T09:58:00Z", "title": title},
            "came_in": "import:partition-x",
            "signals": [],
            "moves": [],
        }})
        .to_string()
    };
    let lines = [line("mail/0", &token()), line("mail/1", "A mail")];
    let output = world.millpond(&["land", "--import"], NOW, &lines.join("\n"));
    let report = answer(&output);
    assert_eq!(report["taken"], json!(["mail/1"]), "{report}");
    assert_eq!(report["refused"][0]["line"], 1);
    assert_eq!(
        report["refused"][0]["secret"]["field"],
        "/import/capture/title"
    );
    kept_nowhere(&world, &output, &token());
    assert_eq!(world.events(), ["v1.CapturesImported"]);
}

/// Words that only look like a secret are kept whole, as weir's own examples
/// of both kinds say.
#[test]
fn words_that_only_look_like_a_secret_are_kept() {
    let world = World::new("");
    let words = [
        "The commit 0f3c9a7be1d24c5a8b6e7f9012c4d3a5e6b7f801 broke it",
        "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
        "See https://shop.example/orders/2026/11/19/the-export-of-each-order?page=2#rows",
        "On fix/Acme-the-notes-of-a-long-day-2026-0f3c9a7 it works",
        "The id is 3f9c2a7e-5b1d-4c8a-9e0f-6b2d7a4c1e85",
        "the-patches-of-acme-20261119T101000Z",
        CLEAN,
    ];
    let lines: Vec<String> = (0..)
        .zip(words)
        .map(|(n, words)| {
            let mut line = mail(n);
            line["capture"]["raw"] = json!([]);
            line["capture"]["excerpt"]["text"] = json!(words);
            line.to_string()
        })
        .collect();
    let report = world.json(&["land"], NOW, &lines.join("\n"));
    assert_eq!(report["refused"], json!([]), "{report}");
    assert_eq!(report["taken"].as_array().unwrap().len(), words.len());
}
