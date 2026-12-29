//! The must-work path, end to end through the binary, over the drive
//! `local`'s store in scratch state and configuration folders: a release
//! lands once, the family's rule gathers it into its item as it lands, and
//! at the first tick after the window closes the item is closed with its
//! brief and sent to a place of the rule's kind through flume's launch;
//! the place's landing is read from sluice's record at a later tick. The
//! settings are recorded with `millpond settings --set`.

use crate::common::{family_settings, release_line, write_notes, World};
use serde_json::Value;

const LANDED_AT: &str = "2026-11-19T10:03:00Z";
const ITEM: &str = "family-20261119T101000Z";

/// A world with the family's rule, and sluice 0.97.0's release landed.
fn landed() -> World {
    let world = World::new("");
    let settings = family_settings("boomdrive-update", &world.path("target-repo"));
    world.set_settings(&settings);
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let line = release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z");
    let report = world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        LANDED_AT,
        &line,
    );
    assert_eq!(
        report["taken"],
        serde_json::json!(["release/github/boomdrivedev/sluice/0.97.0"])
    );
    world
}

#[test]
fn a_release_lands_once_and_its_rule_gathers_it() {
    let world = landed();
    let raw = world.path("raw");
    let line = release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z");
    let again = world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        "2026-11-19T10:04:00Z",
        &line,
    );
    assert_eq!(again["taken"], serde_json::json!([]));
    assert_eq!(again["held"], 1);
    let items = world.json(&["items", "--json"], "2026-11-19T10:04:00Z", "");
    assert_eq!(items["drive"], "local");
    let items = items["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["item"], ITEM);
    assert_eq!(items[0]["rule"], "family");
    assert_eq!(items[0]["priority"], "normal");
    assert_eq!(items[0]["state"], "proposed");
    assert_eq!(
        items[0]["signals"],
        serde_json::json!(["release/github/boomdrivedev/sluice/0.97.0#1"])
    );
    let moves = world.file_in_store("inbox/moves/moves.rec").unwrap();
    assert!(moves.contains("by: rule:family"), "{moves}");
    // The take is the store's one event beside the settings, a
    // `v1.CaptureTaken`, and its capture's record is `weir-capture/2`
    // (drive-store, "A capture's event").
    assert_eq!(world.events(), ["v1.SettingsSet", "v1.CaptureTaken"]);
    let capture = world
        .file_in_store("inbox/captures/release/github/boomdrivedev/sluice/0.97.0/capture.rec")
        .unwrap();
    assert!(capture.starts_with("format: weir-capture/2\n"), "{capture}");
    let banked = world.path(
        "home/data/millpond/local/release/github/boomdrivedev/sluice/0.97.0/release/github/boomdrivedev/sluice/0.97.0/notes.md",
    );
    assert!(banked.exists(), "{}", banked.display());
}

#[test]
fn a_window_not_closed_sends_nothing() {
    let world = landed();
    let tick = world.json(&["tick"], "2026-11-19T10:05:00Z", "");
    assert_eq!(tick["closed"], serde_json::json!([]));
    assert_eq!(tick["sent"], serde_json::json!([]));
    assert!(world.out("flume/calls").is_none());
}

#[test]
fn the_first_tick_after_the_window_launches_the_rules_kind() {
    let world = landed();
    let line = release_line("flume", "0.30.0", "0.29.0", "2026-11-19T10:06:00Z");
    let raw = world.path("raw");
    write_notes(&raw, "flume", "0.30.0");
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        "2026-11-19T10:07:00Z",
        &line,
    );
    let tick = world.json(&["tick"], "2026-11-19T10:10:30Z", "");
    assert_eq!(tick["errors"], serde_json::json!([]), "{tick}");
    assert_eq!(tick["closed"], serde_json::json!([ITEM]));
    let args: Vec<String> = world
        .out("flume/args")
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    let after = |flag: &str| {
        let at = args.iter().position(|arg| arg == flag).unwrap();
        args[at + 1].clone()
    };
    assert_eq!(args[0], "launch");
    assert_eq!(after("--kind"), "boomdrive-update");
    assert_eq!(after("--name"), format!("{ITEM}--1"));
    assert_eq!(
        after("--repository"),
        world.path("target-repo").display().to_string()
    );
    assert_eq!(after("--priority"), "20");
    assert!(after("--mark").contains(ITEM));
    assert!(after("--mark").contains("rule:family"));
    assert_eq!(
        world.out("flume/brief").unwrap(),
        "## sluice v0.97.0\n\n- what changed\n\n\n## flume v0.30.0\n\n- what changed\n"
    );
    let params: Value = serde_json::from_str(&world.out("flume/params").unwrap()).unwrap();
    assert_eq!(params[0]["identity"], "pkg:github/boomdrivedev/sluice");
    assert_eq!(params[0]["version"], "0.97.0");
    assert_eq!(params[0]["pin"], "0.95.1");
    assert_eq!(params[1]["identity"], "pkg:github/boomdrivedev/flume");
    let items = world.json(&["items"], "2026-11-19T10:11:00Z", "");
    let item = &items["items"][0];
    assert_eq!(item["state"], "sent");
    assert_eq!(item["sends"][0]["outcome"], "open");
    // A second tick sends nothing again, since the item has its send, and
    // a later release joins the rule's next item, since a closed item
    // takes no more.
    let again = world.json(&["tick"], "2026-11-19T10:12:00Z", "");
    assert_eq!(again["drive"], "local");
    assert_eq!(again["closed"], serde_json::json!([]));
    assert_eq!(again["sent"], serde_json::json!([]));
    assert_eq!(world.out("flume/calls").unwrap().lines().count(), 1);
    write_notes(&raw, "timber", "0.10.0");
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        "2026-11-19T10:13:00Z",
        &release_line("timber", "0.10.0", "0.9.0", "2026-11-19T10:12:30Z"),
    );
    let items = world.json(&["items"], "2026-11-19T10:14:00Z", "");
    let names: Vec<&str> = items["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["item"].as_str().unwrap())
        .collect();
    assert_eq!(names, [ITEM, "family-20261119T102000Z"]);
}

/// A closed item of a rule that names a kind and no repository is not
/// sent: the tick asks flume nothing for it and records no send, and the
/// item stays closed with no send (rule-sends, "An item of a rule whose
/// kind names no repository is not sent").
#[test]
fn an_item_of_a_rule_naming_no_repository_is_not_sent() {
    let world = World::new("");
    world.set_settings(&format!(
        r#"[policy]
host = "{}"

[priorities]
normal = 20

[[rules]]
name = "acme-patches"
match = {{ identity = {{ contains = "pkg:github/boomdrivedev/" }} }}
kind = "update"
priority = "normal"
window = "*/10 * * * *"
"#,
        crate::common::HOST
    ));
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let mut line: Value = serde_json::from_str(&release_line(
        "sluice",
        "0.97.0",
        "0.95.1",
        "2026-11-19T09:58:00Z",
    ))
    .unwrap();
    line["capture"]["facts"]["offered_to"] = serde_json::json!(["acme/web"]);
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        LANDED_AT,
        &line.to_string(),
    );
    let item = "acme-patches-20261119T101000Z";
    let tick = world.json(&["tick"], "2026-11-19T10:10:30Z", "");
    assert_eq!(tick["errors"], serde_json::json!([]), "{tick}");
    assert_eq!(tick["closed"], serde_json::json!([item]), "{tick}");
    assert_eq!(tick["sent"], serde_json::json!([]), "{tick}");
    assert!(world.out("flume/calls").is_none());
    let events = world.events();
    assert!(
        !events.iter().any(|name| name.ends_with(".WindowSent")),
        "{events:?}"
    );
    let items = world.json(&["items", "--json"], "2026-11-19T10:11:00Z", "");
    let listed = &items["items"][0];
    assert_eq!(listed["item"], item, "{items}");
    assert_eq!(listed["rule"], "acme-patches");
    assert!(listed["closed_at"].is_string(), "{items}");
    assert_eq!(listed["state"], "proposed");
    assert_eq!(listed["sends"], serde_json::json!([]));
}

#[test]
fn a_tick_records_the_places_landing_from_sluice() {
    let world = landed();
    world.json(&["tick"], "2026-11-19T10:10:30Z", "");
    world.sluice_records(&[(
        "main",
        serde_json::json!([landed_from(&format!("update/{ITEM}--1"), "main", "abc1234")]),
    )]);
    let tick = world.json(&["tick"], "2026-11-19T10:20:30Z", "");
    assert_eq!(tick["landed"][0]["item"], ITEM, "{tick}");
    let items = world.json(&["items"], "2026-11-19T10:21:00Z", "");
    assert_eq!(
        items["items"][0]["sends"][0]["outcome"],
        "landing main abc1234"
    );
    // Read once: the landing closes the send, so the next tick reads
    // nothing more.
    let tick = world.json(&["tick"], "2026-11-19T10:30:30Z", "");
    assert_eq!(tick["landed"], serde_json::json!([]));
}

/// A submission sluice landed, as `sluice status <branch> --all --json`
/// gives it.
fn landed_from(head: &str, branch: &str, revision: &str) -> Value {
    serde_json::json!({
        "branch": branch,
        "from": {"head": head, "worktree": head},
        "state": "landed",
        "landed_as": revision,
    })
}

#[test]
fn a_tick_records_a_landing_on_a_bolts_branch() {
    let world = landed();
    world.json(&["tick"], "2026-11-19T10:10:30Z", "");
    let bolt = "bolt/the-set-takes-sluice-0-97";
    world.sluice_records(&[
        (
            "main",
            serde_json::json!([landed_from("fix/main--another-place", "main", "1111111")]),
        ),
        (
            bolt,
            serde_json::json!([landed_from(&format!("update/{ITEM}--1"), bolt, "def5678")]),
        ),
    ]);
    let tick = world.json(&["tick"], "2026-11-19T10:20:30Z", "");
    assert_eq!(tick["errors"], serde_json::json!([]), "{tick}");
    assert_eq!(
        tick["landed"],
        serde_json::json!([{"item": ITEM, "onto": bolt, "revision": "def5678"}])
    );
    let items = world.json(&["items"], "2026-11-19T10:21:00Z", "");
    assert_eq!(
        items["items"][0]["sends"][0]["outcome"],
        format!("landing {bolt} def5678")
    );
    // One read of sluice's branches, then each branch's record once.
    let calls = world.out("sluice/calls").unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            "overview --json",
            "status main --all --json",
            &format!("status {bolt} --all --json"),
        ]
    );
}

#[test]
fn a_branch_sluice_cannot_read_hides_no_landing_on_another() {
    let world = landed();
    world.json(&["tick"], "2026-11-19T10:10:30Z", "");
    let bolt = "bolt/the-set-takes-sluice-0-97";
    world.sluice_records(&[
        ("main", serde_json::json!([])),
        (bolt, serde_json::json!([])),
    ]);
    world.sluice_unreadable("main");
    // Nothing landed where sluice could read, and main unread: the send
    // stays open and the tick says why.
    let tick = world.json(&["tick"], "2026-11-19T10:20:30Z", "");
    assert_eq!(tick["landed"], serde_json::json!([]), "{tick}");
    let errors = tick["errors"].to_string();
    assert!(
        errors.contains("main's state could not be read"),
        "{errors}"
    );
    world.sluice_records(&[
        ("main", serde_json::json!([])),
        (
            bolt,
            serde_json::json!([landed_from(&format!("update/{ITEM}--1"), bolt, "def5678")]),
        ),
    ]);
    let tick = world.json(&["tick"], "2026-11-19T10:30:30Z", "");
    assert_eq!(tick["errors"], serde_json::json!([]), "{tick}");
    assert_eq!(tick["landed"][0]["onto"], bolt, "{tick}");
}

#[test]
fn a_level_with_no_number_refuses_the_policy() {
    let world = World::new("");
    let settings = family_settings("boomdrive-update", &world.path("target-repo"))
        .replace("normal = 20\n", "");
    world.set_settings(&settings);
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        LANDED_AT,
        &release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z"),
    );
    let status = world.json(&["status", "--json"], LANDED_AT, "");
    let why = status["policy"]["refused"].as_str().unwrap();
    assert!(why.contains("rules[0].priority"), "{why}");
    assert_eq!(status["unmoved"]["release"]["count"], 1);
    assert_eq!(
        world.json(&["items"], LANDED_AT, ""),
        serde_json::json!({"drive": "local", "items": [], "new_intents": []})
    );
}

#[test]
fn a_configured_adapter_runs_and_keeps_its_cursor() {
    let world = World::new("");
    let script = world.script(
        "adapters/releases.sh",
        &format!(
            "#!/bin/sh\necho \"${{CAPTURE_TRIGGER-none}}\" > \"$FAKE_OUT/trigger\"\nraw=\"$2\"\nmkdir -p \"$raw/release/github/boomdrivedev/sluice/0.97.0\"\nprintf '## sluice v0.97.0\\n\\n- what changed\\n' > \"$raw/release/github/boomdrivedev/sluice/0.97.0/notes.md\"\ncat <<'LINES'\n{}\n{{\"cursor\": \"2026-11-19\"}}\n{{\"done\": {{\"listed\": 1, \"failed\": []}}}}\nLINES\n",
            release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z")
        ),
    );
    std::fs::write(
        world.path("adapters/adapter.toml"),
        format!(
            "[adapter.releases]\ncommand = [\"{}\"]\nconfig = \"config.schema.json\"\nsecrets = []\n",
            script.display()
        ),
    )
    .unwrap();
    std::fs::write(world.path("adapters/config.schema.json"), "{}\n").unwrap();
    let mut settings = family_settings("boomdrive-update", &world.path("target-repo"));
    settings.push_str(&format!(
        "\n[adapters.releases]\nhost = \"{}\"\nschedule = \"*/5 * * * *\"\n",
        crate::common::HOST
    ));
    world.set_settings(&settings);
    let tick = world.json(&["tick"], LANDED_AT, "");
    assert_eq!(tick["ran"][0]["adapter"], "releases", "{tick}");
    assert_eq!(tick["ran"][0]["report"]["complete"], true, "{tick}");
    let status = world.json(&["status"], LANDED_AT, "");
    assert_eq!(status["adapters"]["releases"]["cursor"], "2026-11-19");
    let kept = world.path("home/state/millpond/adapters/local/releases.json");
    assert!(kept.exists(), "{}", kept.display());
    // Not due again until 10:05; then the same release, offered again, is
    // held, and nothing is written.
    let tick = world.json(&["tick"], "2026-11-19T10:04:00Z", "");
    assert_eq!(tick["ran"], serde_json::json!([]));
    // No trigger started the run, so the adapter is given no number of one,
    // though millpond's own environment holds one.
    let report = world.json_with(
        &["run", "releases"],
        "2026-11-19T10:06:00Z",
        "",
        &[("CAPTURE_TRIGGER", Some("7"))],
    );
    assert_eq!(report["held"], 1);
    assert_eq!(world.out("trigger").as_deref(), Some("none\n"));
}

#[test]
fn a_landed_release_reads_back_in_items_and_status() {
    let world = World::new("");
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        LANDED_AT,
        &release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z"),
    );
    let store = world.path("home/state/millpond/stores/millpond_local");
    assert!(store.is_dir(), "{}", store.display());
    assert_eq!(
        world.json(&["items", "--json"], LANDED_AT, ""),
        serde_json::json!({"drive": "local", "items": [], "new_intents": []})
    );
    let status = world.json(&["status", "--json"], LANDED_AT, "");
    assert_eq!(status["drive"], "local");
    assert_eq!(status["store"], "millpond_local");
    assert_eq!(status["sync"], serde_json::json!({"backend": null}));
    assert_eq!(status["unmoved"]["release"]["count"], 1);
    assert_eq!(status["passed_over"], serde_json::json!([]));
}

#[test]
fn the_newest_settings_stand_and_set_the_limit() {
    let world = World::new("limit = 4096\n");
    world.set_settings("limit = 2048\n");
    let settings = world.json(&["settings", "--json"], LANDED_AT, "");
    assert_eq!(settings["drive"], "local");
    assert_eq!(settings["recorded"]["text"], "limit = 2048\n");
    assert_eq!(settings["recorded"]["host"], crate::common::HOST);
    assert_eq!(settings["settings"]["limit"], 2048);
    let refused = world.millpond(
        &[
            "settings",
            "--set",
            world.path("missing.toml").to_str().unwrap(),
        ],
        LANDED_AT,
        "",
    );
    assert!(!refused.status.success());
    // An excerpt of 3000 bytes is cut under the limit of 2048 the settings
    // give, and its whole text is banked beside the raw files.
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let mut line: Value = serde_json::from_str(&release_line(
        "sluice",
        "0.97.0",
        "0.95.1",
        "2026-11-19T09:58:00Z",
    ))
    .unwrap();
    line["capture"]["excerpt"]["text"] = Value::String(format!("{}\n", "x".repeat(3000)));
    world.json(
        &["land", "--raw-dir", raw.to_str().unwrap()],
        LANDED_AT,
        &line.to_string(),
    );
    let whole =
        world.path("home/data/millpond/local/release/github/boomdrivedev/sluice/0.97.0/_excerpt");
    assert!(whole.exists(), "{}", whole.display());
}

/// A capture that states a fact under a word of a condition is refused,
/// and the refusal names its key and the fact, so it is never lost in
/// silence: in `millpond land`'s report, in the tick's report of an
/// adapter's run and in the run's status, while the capture beside it is
/// taken and the refused one leaves no signal
/// (every-condition-is-a-match-in-one-form, a-run-is-recorded-whole).
#[test]
fn a_capture_with_a_fact_named_by_a_word_of_a_condition_is_refused_by_name() {
    let world = World::new("");
    let line = |name: &str, fact: Option<&str>| {
        let line = release_line(name, "0.97.0", "0.95.1", "2026-11-19T09:58:00Z");
        let mut line: serde_json::Value = serde_json::from_str(&line).unwrap();
        line["capture"]["raw"] = serde_json::json!([]);
        if let Some(fact) = fact {
            line["capture"]["facts"][fact] = serde_json::json!("x");
        }
        line.to_string()
    };
    let refused_alone = |report: &serde_json::Value, name: &str, fact: &str| {
        let refused = report["refused"].as_array().unwrap();
        assert_eq!(refused.len(), 1, "{report}");
        assert_eq!(
            refused[0]["key"],
            format!("release/github/boomdrivedev/{name}/0.97.0"),
            "{report}"
        );
        let why = refused[0]["reason"].as_str().unwrap();
        assert!(why.contains(&format!("`facts.{fact}`")), "{why}");
        assert!(why.contains("give the fact another name"), "{why}");
    };

    let lines = format!("{}\n{}\n", line("sluice", None), line("boom", Some("any")));
    let report = world.json(&["land"], LANDED_AT, &lines);
    assert_eq!(
        report["taken"],
        serde_json::json!(["release/github/boomdrivedev/sluice/0.97.0"])
    );
    refused_alone(&report, "boom", "any");

    let script = world.script(
        "adapters/releases.sh",
        &format!(
            "#!/bin/sh\ncat <<'LINES'\n{}\n{}\n{{\"done\": {{\"listed\": 2, \"failed\": []}}}}\nLINES\n",
            line("flume", None),
            line("weir", Some("soak_time"))
        ),
    );
    std::fs::write(
        world.path("adapters/adapter.toml"),
        format!(
            "[adapter.releases]\ncommand = [\"{}\"]\nconfig = \"config.schema.json\"\nsecrets = []\n",
            script.display()
        ),
    )
    .unwrap();
    std::fs::write(world.path("adapters/config.schema.json"), "{}\n").unwrap();
    world.set_settings(&format!(
        "[adapters.releases]\nhost = \"{}\"\nschedule = \"*/5 * * * *\"\n",
        crate::common::HOST
    ));
    let tick = world.json(&["tick"], LANDED_AT, "");
    let report = &tick["ran"][0]["report"];
    assert_eq!(
        report["taken"],
        serde_json::json!(["release/github/boomdrivedev/flume/0.97.0"]),
        "{tick}"
    );
    refused_alone(report, "weir", "soak_time");
    let status = world.json(&["status"], LANDED_AT, "");
    let report = &status["adapters"]["releases"]["status"]["report"];
    refused_alone(report, "weir", "soak_time");
    assert_eq!(status["unmoved"]["release"]["count"], 2, "{status}");
}

#[test]
fn an_inbox_named_on_the_command_line_is_refused() {
    let world = World::new("");
    let output = world.millpond(
        &["land", "--inbox", "~/inbox.git", "--branch", "inbox"],
        LANDED_AT,
        &release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z"),
    );
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("--inbox"), "{said}");
    // Nothing was taken: the host keeps no store of `local`.
    let status = world.millpond(&["status", "--json"], LANDED_AT, "");
    assert_eq!(status.status.code(), Some(1));
    let said = String::from_utf8_lossy(&status.stderr);
    assert!(said.contains("`local`"), "{said}");
    assert!(!world.path("home/state/millpond").exists());
}
