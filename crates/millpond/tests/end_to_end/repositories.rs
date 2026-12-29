//! A rule that names no repository, end to end through the binary: a
//! version starts one place in each repository that it is offered to, once,
//! whatever one of them refuses and wherever a tick is ended
//! (a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases).

use std::os::unix::process::ExitStatusExt;

use serde_json::{json, Value};

use crate::common::{World, HOST};

const LANDED_AT: &str = "2026-12-24T10:03:00Z";
const FIRST_TICK: &str = "2026-12-24T10:10:30Z";
const SECOND_TICK: &str = "2026-12-24T10:11:30Z";
const THIRD_TICK: &str = "2026-12-24T10:12:30Z";
const ITEM: &str = "acme-patches-20261224T101000Z";
const THREE: [&str; 3] = ["acme/web", "acme/api", "acme/docs"];

/// The settings of the rule `acme-patches`, of kind `update`, over a
/// ten-minute window, which names `repository` where one is given.
fn settings(repository: Option<&str>) -> String {
    let repository = repository.map_or(String::new(), |to| format!("repository = \"{to}\"\n"));
    format!(
        r#"[policy]
host = "{HOST}"

[priorities]
normal = 20

[[rules]]
name = "acme-patches"
match = {{ source = "release" }}
kind = "update"
{repository}priority = "normal"
window = "*/10 * * * *"
"#
    )
}

/// A world whose rule names no repository, with a clone of each of `clones`.
fn world(clones: &[&str]) -> World {
    let world = World::new(&settings(None));
    for clone in clones {
        world.clone_of(clone);
    }
    world
}

/// The release of the npm package `package` at `version`, as headwater
/// states one that `offered_to` are to take, or none where it is empty.
fn line(package: &str, version: &str, event_at: &str, offered_to: &[&str]) -> String {
    let mut line = json!({"capture": {
        "key": format!("release/npm/{package}/{version}"),
        "source": "release",
        "event_at": event_at,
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
        "facts": {"identity": format!("pkg:npm/{package}"), "version": version},
    }});
    if !offered_to.is_empty() {
        line["capture"]["facts"]["offered_to"] = json!(offered_to);
    }
    line.to_string()
}

fn lodash(offered_to: &[&str]) -> String {
    line("lodash", "4.17.21", "2026-12-24T09:00:00Z", offered_to)
}

/// Lands `lines`, each taken.
fn land(world: &World, lines: &[String]) {
    let report = world.json(&["land"], LANDED_AT, &lines.join("\n"));
    let taken = report["taken"].as_array().unwrap().len();
    assert_eq!(taken, lines.len(), "{report}");
}

/// A world where lodash 4.17.21, offered to the three, has landed.
fn landed() -> World {
    let world = world(&THREE);
    land(&world, &[lodash(&THREE)]);
    world
}

fn tick(world: &World, at: &str) -> Value {
    world.json(&["tick"], at, "")
}

/// The target of the nth place in `repository`.
fn target(n: i64, repository: &str) -> String {
    format!("place:update:{ITEM}--{n}:{repository}")
}

/// What a tick's answer says it sent, by target.
fn sent(tick: &Value) -> Vec<String> {
    let sent = tick["sent"].as_array().unwrap();
    let target = |entry: &Value| entry["target"].as_str().unwrap().to_string();
    sent.iter().map(target).collect()
}

/// The number and the target of each `WindowSent` of the store, in its order.
fn sends(world: &World) -> Vec<(i64, String)> {
    world
        .acts()
        .into_iter()
        .filter(|(name, _)| name == "v1.WindowSent")
        .map(|(_, args)| {
            let target = args["target"].as_str().unwrap().to_string();
            (args["send"].as_i64().unwrap(), target)
        })
        .collect()
}

/// The number of each send whose landing the store holds, in its order.
fn landings(world: &World) -> Vec<i64> {
    world
        .acts()
        .into_iter()
        .filter(|(name, _)| name == "v1.SendLanded")
        .map(|(_, args)| args["send"].as_i64().unwrap())
        .collect()
}

/// Has sluice's record in `repository` show the item's nth place landed on
/// main as `revision`.
fn place_landed(world: &World, repository: &str, n: i64, revision: &str) {
    let place = format!("update/{ITEM}--{n}");
    let record = json!([{
        "branch": "main",
        "from": {"head": place, "worktree": place},
        "state": "landed",
        "landed_as": revision,
    }]);
    world.sluice_records_in(&format!("clones/{repository}"), &[("main", record)]);
}

/// The repository of each of the item's sends with its outcome, as `millpond
/// items` lists them.
fn outcomes(world: &World) -> Vec<String> {
    let items = world.json(&["items"], THIRD_TICK, "");
    let sends = items["items"][0]["sends"].as_array().unwrap();
    sends
        .iter()
        .map(|send| {
            let text = |field: &str| send[field].as_str().unwrap();
            let repository = text("target").rsplit(':').next().unwrap();
            format!("{repository} {}", text("outcome"))
        })
        .collect()
}

/// The event's arguments `args` with `now` in place of each `was`, one or
/// more.
fn written_again(args: &Value, was: &str, now: &str) -> Value {
    let text = args.to_string();
    assert!(text.contains(was), "{text}");
    serde_json::from_str(&text.replace(was, now)).unwrap()
}

/// The three sends, by number.
fn three_sends() -> Vec<(i64, String)> {
    (1..)
        .zip(THREE)
        .map(|(n, repository)| (n, target(n, repository)))
        .collect()
}

/// The places that flume made for the three, each the update's by its number.
fn three_places() -> Vec<String> {
    let mut places: Vec<String> = (1..)
        .zip(["web", "api", "docs"])
        .map(|(n, repository)| format!("{repository}@update--{ITEM}--{n}"))
        .collect();
    places.sort();
    places
}

/// rule-sends, "A version that three repositories use".
#[test]
fn each_one_that_uses_the_version_gets_one_place() {
    let world = landed();
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(first["closed"], json!([ITEM]));
    let targets: Vec<String> = three_sends().into_iter().map(|(_, to)| to).collect();
    assert_eq!(sent(&first), targets);
    assert_eq!(world.flume_places(), three_places());
    assert_eq!(sends(&world), three_sends());
    let launches = world.out("flume/calls").unwrap();
    let launches: Vec<&str> = launches.lines().collect();
    assert_eq!(launches.len(), 3, "{launches:?}");
    for (n, repository) in (1..).zip(THREE) {
        let folder = world.path("clones").join(repository);
        let launch = launches[n - 1];
        for part in [
            "launch --json --kind update".to_string(),
            format!("--name {ITEM}--{n} --repository {}", folder.display()),
            "--priority 20".to_string(),
            format!(
                "--mark millpond local {ITEM} send {n} asked by rule:acme-patches in {repository}"
            ),
        ] {
            assert!(launch.contains(&part), "{part}: {launch}");
        }
    }
    let items = world.json(&["items"], SECOND_TICK, "");
    let listed = items["items"][0]["sends"].as_array().unwrap();
    let open: Vec<&str> = listed
        .iter()
        .map(|send| send["outcome"].as_str().unwrap())
        .collect();
    assert_eq!(open, ["open"; 3]);
    // The next tick has nothing to start, and asks flume for no places.
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["sent"], json!([]));
    let asks = world.out("flume/asks").unwrap();
    let lists = asks.lines().filter(|ask| ask.starts_with("list"));
    assert_eq!(lists.collect::<Vec<_>>(), ["list --all --json"]);
}

/// rule-sends, "The same version read again".
#[test]
fn the_same_version_read_again_starts_nothing() {
    let world = landed();
    tick(&world, FIRST_TICK);
    let events = world.events();
    let again = world.json(&["land"], "2026-12-24T10:11:00Z", &lodash(&THREE));
    assert_eq!(again["held"], 1, "{again}");
    let second = tick(&world, "2026-12-24T10:20:30Z");
    assert_eq!(second["sent"], json!([]), "{second}");
    assert_eq!(second["closed"], json!([]));
    assert_eq!(world.out("flume/calls").unwrap().lines().count(), 3);
    assert_eq!(world.events(), events);
}

/// rule-sends, "Two versions of one window".
#[test]
fn two_versions_go_each_to_its_own() {
    let world = world(&["acme/web", "acme/api"]);
    land(
        &world,
        &[
            lodash(&["acme/web", "acme/api"]),
            line("zod", "3.23.10", "2026-12-24T09:30:00Z", &["acme/web"]),
        ],
    );
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(sent(&first), [target(1, "acme/web"), target(2, "acme/api")]);
    let held = |place: &str| {
        let place = format!("flume/places/{place}");
        let params: Value =
            serde_json::from_str(&world.out(&format!("{place}.params")).unwrap()).unwrap();
        let identities: Vec<String> = params
            .as_array()
            .unwrap()
            .iter()
            .map(|facts| facts["identity"].as_str().unwrap().to_string())
            .collect();
        (world.out(&format!("{place}.brief")).unwrap(), identities)
    };
    let (brief, identities) = held(&format!("web@update--{ITEM}--1"));
    assert_eq!(brief, "## lodash v4.17.21\n\n\n## zod v3.23.10\n");
    assert_eq!(identities, ["pkg:npm/lodash", "pkg:npm/zod"]);
    let (brief, identities) = held(&format!("api@update--{ITEM}--2"));
    assert_eq!(brief, "## lodash v4.17.21\n");
    assert_eq!(identities, ["pkg:npm/lodash"]);
}

/// rule-sends, "One launch refused".
#[test]
fn a_refused_launch_holds_up_no_other() {
    let world = landed();
    world.flume_refuses("acme/api", true);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(
        sent(&first),
        [target(1, "acme/web"), target(3, "acme/docs")]
    );
    assert_eq!(
        first["errors"],
        json!([format!(
            "{ITEM} in acme/api: flume refused the launch of {ITEM}--2: api takes no place now"
        )])
    );
    world.flume_refuses("acme/api", false);
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sent(&second), [target(2, "acme/api")]);
    assert_eq!(world.flume_places(), three_places());
}

/// The keys of the lines of refused work and of their answers, in the store's
/// order.
fn refused_lines(world: &World) -> Vec<String> {
    let acts = world.acts().into_iter();
    acts.filter_map(|(_, args)| args["key"].as_str().map(str::to_string))
        .filter(|key| key.starts_with("updates/"))
        .collect()
}

/// How many launches flume was asked for.
fn launches(world: &World) -> usize {
    world
        .out("flume/calls")
        .map_or(0, |calls| calls.lines().count())
}

/// flume refuses two of three repositories for a while: each start is tried a
/// minute later, then two, then four, and no tick between asks flume or says
/// an error. One line of each repository says why, once, and is answered as
/// the work there starts (rule-sends, "A refusal that lasts").
#[test]
fn a_refusal_that_lasts_is_tried_at_growing_distances_and_said_once() {
    let world = landed();
    world.flume_refuses("acme/api", true);
    world.flume_refuses("acme/docs", true);
    let line = |n: &str| format!("updates/refused/20261224T101030Z/{ITEM}{n}");
    let lines = [line(""), line("-2")];
    for (at, asked) in [
        ("2026-12-24T10:10:30Z", true),
        ("2026-12-24T10:11:29Z", false),
        ("2026-12-24T10:11:30Z", true),
        ("2026-12-24T10:12:30Z", false),
        ("2026-12-24T10:13:29Z", false),
        ("2026-12-24T10:13:30Z", true),
        ("2026-12-24T10:16:30Z", false),
    ] {
        let before = launches(&world);
        let tick = tick(&world, at);
        let errors = tick["errors"].as_array().unwrap().len();
        assert_eq!(errors, if asked { 2 } else { 0 }, "{at}: {tick}");
        assert_eq!(launches(&world) > before, asked, "{at}: {tick}");
        assert_eq!(refused_lines(&world), lines, "{at}");
    }
    let shown = world
        .file_in_store(&format!("inbox/captures/{}/capture.rec", lines[0]))
        .unwrap();
    assert!(
        shown.contains("title: Work in acme/api does not start\n"),
        "{shown}"
    );
    let signals = world
        .file_in_store(&format!("inbox/captures/{}/signals.rec", lines[0]))
        .unwrap();
    assert!(signals.contains("api takes no place now"), "{signals}");
    let unmoved = |at: &str| world.json(&["status"], at, "")["unmoved"]["millpond"].clone();
    assert_eq!(unmoved("2026-12-24T10:16:40Z")["count"], 2);

    world.flume_refuses("acme/api", false);
    let taken = tick(&world, "2026-12-24T10:17:30Z");
    assert_eq!(sent(&taken).len(), 1, "{taken}");
    let answered = lines[0].replace("updates/refused/", "updates/resumed/");
    let all = [lines[0].clone(), lines[1].clone(), answered];
    assert_eq!(refused_lines(&world), all);
    assert_eq!(unmoved("2026-12-24T10:17:40Z")["count"], 1);

    // The rule leaves docs out, so nothing there stands refused.
    world.set_settings(&settings(Some("acme/web")));
    let left_out = tick(&world, "2026-12-24T10:18:30Z");
    assert_eq!(left_out["errors"], json!([]), "{left_out}");
    assert_eq!(refused_lines(&world).len(), 4);
    assert_eq!(unmoved("2026-12-24T10:18:40Z"), Value::Null);
    let events = world.events();
    tick(&world, "2026-12-24T10:19:30Z");
    assert_eq!(world.events(), events);
}

/// A repository whose clone is gone while its start stands refused keeps its
/// line, since no tick can tell yet, and a host whose state is lost tries at
/// once.
#[test]
fn a_line_stays_while_a_tick_cannot_tell() {
    let world = landed();
    world.flume_refuses("acme/api", true);
    tick(&world, FIRST_TICK);
    assert_eq!(refused_lines(&world).len(), 1);
    let kept = world.path("home/state/millpond/adapters/local/.refused");
    std::fs::remove_file(kept).unwrap();
    std::fs::remove_dir_all(world.path("clones/acme/api")).unwrap();
    tick(&world, SECOND_TICK);
    assert_eq!(refused_lines(&world).len(), 1);
    world.clone_of("acme/api");
    let again = tick(&world, "2026-12-24T10:11:31Z");
    assert_eq!(again["errors"].as_array().unwrap().len(), 1, "{again}");
    assert_eq!(refused_lines(&world).len(), 1);
}

/// rule-sends, "No clone on this host".
#[test]
fn one_with_no_clone_is_passed_over_and_said_once() {
    let world = world(&["acme/web", "acme/api"]);
    land(&world, &[lodash(&THREE)]);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(sent(&first), [target(1, "acme/web"), target(2, "acme/api")]);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(first["passed_over"], json!([no_clone("acme/docs")]));
    let second = tick(&world, SECOND_TICK);
    for field in ["errors", "passed_over", "sent"] {
        assert_eq!(second[field], json!([]), "{second}");
    }
    world.clone_of("acme/docs");
    let third = tick(&world, THIRD_TICK);
    assert_eq!(sent(&third), [target(3, "acme/docs")], "{third}");
}

/// What a tick says once of `repository`, which this host has no clone of.
fn no_clone(repository: &str) -> String {
    format!(
        "work in {repository} is passed over: this host has no clone of {repository}, \
         read as <owner>/<name>; write a folder as ~/Code/web or /srv/web"
    )
}

/// Loses the time when this host began to start the drive's work, as before
/// the first run of a millpond that keeps one.
fn has_not_begun(world: &World) {
    let kept = world.path("home/state/millpond/adapters/local/.began");
    std::fs::remove_file(kept).unwrap();
}

/// Lands zod 3.23.10, offered to `acme/web`, after the first ticks, and
/// holds that it alone starts.
fn zod_alone_starts(world: &World) {
    let zod = line("zod", "3.23.10", "2026-12-24T10:13:00Z", &["acme/web"]);
    let taken = world.json(&["land"], "2026-12-24T10:14:00Z", &zod);
    assert_eq!(taken["taken"].as_array().unwrap().len(), 1, "{taken}");
    let next = tick(world, "2026-12-24T10:20:30Z");
    let place = "place:update:acme-patches-20261224T102000Z--1:acme/web";
    assert_eq!(sent(&next), [place], "{next}");
}

/// rule-sends, "The first run after an update".
#[test]
fn what_lay_in_the_inbox_before_starts_nothing() {
    let world = landed();
    world.flume_fails_to_list();
    let closed = tick(&world, FIRST_TICK);
    assert_eq!(closed["closed"], json!([ITEM]), "{closed}");
    has_not_begun(&world);
    let first = tick(&world, SECOND_TICK);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(first["sent"], json!([]), "{first}");
    assert_eq!(to_come(&world), (json!(THREE), json!([])));
    zod_alone_starts(&world);
}

/// rule-sends, "A rule that did not start work before".
#[test]
fn what_a_rule_gathered_before_it_started_work_starts_nothing() {
    let world = world(&THREE);
    let person = settings(None).replace("kind = \"update\"", "person = \"look at it\"");
    world.set_settings(&person);
    land(&world, &[lodash(&THREE)]);
    assert_eq!(tick(&world, FIRST_TICK)["closed"], json!([ITEM]));
    world.set_settings(&settings(None));
    let first = tick(&world, SECOND_TICK);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(first["sent"], json!([]), "{first}");
    zod_alone_starts(&world);
}

/// rule-sends, "A computer whose state is lost".
#[test]
fn work_that_had_begun_goes_on_where_the_state_is_lost() {
    let world = landed();
    world.flume_refuses("acme/api", true);
    assert_eq!(sent(&tick(&world, FIRST_TICK)).len(), 2);
    world.flume_refuses("acme/api", false);
    has_not_begun(&world);
    let second = tick(&world, SECOND_TICK);
    assert_eq!(sent(&second), [target(2, "acme/api")], "{second}");
}

/// keeper-policy, "A version that no repository uses".
#[test]
fn a_version_that_none_uses_stays_with_no_work() {
    let world = world(&THREE);
    land(&world, &[lodash(&[])]);
    for at in [FIRST_TICK, SECOND_TICK] {
        let tick = tick(&world, at);
        assert_eq!(tick["errors"], json!([]), "{tick}");
        assert_eq!(tick["closed"], json!([]));
        assert_eq!(tick["sent"], json!([]));
    }
    let status = world.json(&["status", "--json"], THIRD_TICK, "");
    assert_eq!(status["unmoved"]["release"]["count"], 1, "{status}");
    let items = world.json(&["items", "--json"], THIRD_TICK, "");
    assert_eq!(items["items"], json!([]));
    assert_eq!(world.out("flume/calls"), None);
}

/// A tick ended at each point of the work, by a flume that kills it, is
/// taken up by the next: each repository gets one place and one send, and
/// the tick after that starts nothing (rule-sends, "A restart in the
/// middle"). `list` falls after the close and before any launch, `before n`
/// after the sends before n are recorded and before n's place is made, and
/// `after n` once n's place is made and before its send is recorded.
#[test]
fn a_restart_at_any_point_starts_each_once() {
    for (point, recorded, found) in [
        ("list", 0, None),
        ("before 1", 0, None),
        ("after 1", 0, Some(1)),
        ("before 2", 1, None),
        ("after 2", 1, Some(2)),
        ("before 3", 2, None),
        ("after 3", 2, Some(3)),
    ] {
        let world = landed();
        world.flume_ends_the_tick(point);
        let ended = world.millpond(&["tick"], FIRST_TICK, "");
        assert_eq!(ended.status.signal(), Some(9), "{point}: {ended:?}");
        assert_eq!(sends(&world), three_sends()[..recorded], "{point}");
        let second = tick(&world, SECOND_TICK);
        assert_eq!(second["errors"], json!([]), "{point}: {second}");
        let entries = second["sent"].as_array().unwrap();
        assert_eq!(entries.len(), 3 - recorded, "{point}: {second}");
        for (n, entry) in (recorded as i64 + 1..).zip(entries) {
            let was_found = found == Some(n);
            assert_eq!(entry["found"].is_string(), was_found, "{point}: {entry}");
            assert_eq!(entry["launch"].is_array(), !was_found, "{point}: {entry}");
        }
        assert_eq!(world.flume_places(), three_places(), "{point}");
        assert_eq!(sends(&world), three_sends(), "{point}");
        let third = tick(&world, THIRD_TICK);
        assert_eq!(third["errors"], json!([]), "{point}: {third}");
        assert_eq!(third["sent"], json!([]), "{point}: {third}");
        assert_eq!(world.flume_places(), three_places(), "{point}");
        assert_eq!(sends(&world), three_sends(), "{point}");
    }
}

/// Another drive's place of the same name, in another repository, bears
/// that drive's mark, and is none of this drive's starts.
#[test]
fn a_restart_leaves_another_drives_place_alone() {
    let world = world(&["acme/web"]);
    land(&world, &[lodash(&["acme/web"])]);
    let mark = format!("millpond d2 {ITEM} send 1 asked by rule:acme-patches in acme/jobs");
    world.flume_holds("jobs", &format!("update--{ITEM}--1"), &mark);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["errors"], json!([]), "{first}");
    assert_eq!(sent(&first), [target(1, "acme/web")]);
    assert_eq!(first["sent"][0]["found"], Value::Null);
    assert_eq!(
        world.flume_places(),
        [
            format!("jobs@update--{ITEM}--1"),
            format!("web@update--{ITEM}--1")
        ]
    );
}

/// A place that flume tidied before the next tick was started, though flume
/// would make another of its name.
#[test]
fn a_restart_finds_a_tidied_place() {
    let world = landed();
    world.flume_ends_the_tick("after 2");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    world.flume_tidies(&format!("api@update--{ITEM}--2"));
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert!(second["sent"][0]["found"].is_string(), "{second}");
    assert_eq!(sends(&world), three_sends());
    let launched = world.out("flume/calls").unwrap();
    assert_eq!(launched.lines().count(), 3, "{launched}");
}

/// rule-sends, "flume does not answer".
#[test]
fn flume_that_lists_nothing_starts_nothing() {
    let world = landed();
    world.flume_fails_to_list();
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["sent"], json!([]), "{first}");
    assert_eq!(
        first["errors"],
        json!(["no place is started: flume could not list its places: its host did not answer"])
    );
    assert_eq!(world.out("flume/calls"), None);
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(world.flume_places(), three_places());
    assert_eq!(sends(&world), three_sends());
}

/// The sends are recorded as 1, 3 and 2, and the third place lands first:
/// its landing is its own send's (rule-sends, "The third place lands
/// first").
#[test]
fn the_third_place_lands_first() {
    let world = landed();
    world.flume_refuses("acme/api", true);
    tick(&world, FIRST_TICK);
    world.flume_refuses("acme/api", false);
    tick(&world, SECOND_TICK);
    let numbers: Vec<i64> = sends(&world).into_iter().map(|(n, _)| n).collect();
    assert_eq!(numbers, [1, 3, 2]);
    place_landed(&world, "acme/docs", 3, "abc1234");
    let third = tick(&world, THIRD_TICK);
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(
        third["landed"],
        json!([{"item": ITEM, "onto": "main", "revision": "abc1234"}])
    );
    assert_eq!(landings(&world), [3]);
    assert_eq!(
        outcomes(&world),
        [
            "acme/web open",
            "acme/docs landing main abc1234",
            "acme/api open",
        ]
    );
}

/// Ticks five times a minute apart, and gives what each tick said landed.
fn five_ticks(world: &World) -> Vec<Value> {
    (11..16)
        .map(|minute| {
            let tick = tick(world, &format!("2026-12-24T10:{minute}:30Z"));
            assert_eq!(tick["errors"], json!([]), "{tick}");
            tick["landed"].clone()
        })
        .collect()
}

/// Two hosts that did not see each other each recorded a send of the number
/// 1, each to its own repository. Each landing is laid on its own send, and
/// is written once (rule-sends, "Two sends of one number that both landed").
#[test]
fn two_sends_of_one_number_each_land_once() {
    let world = world(&["acme/web", "acme/api"]);
    land(&world, &[lodash(&["acme/web", "acme/api"])]);
    tick(&world, FIRST_TICK);
    let mut acts = world.acts();
    let (name, args) = acts.pop().unwrap();
    let mut args = written_again(&args, &format!("{ITEM}--2"), &format!("{ITEM}--1"));
    args["send"] = json!(1);
    acts.push((name, args));
    world.lay_again(&acts);
    assert_eq!(
        sends(&world),
        [(1, target(1, "acme/web")), (1, target(1, "acme/api"))]
    );
    place_landed(&world, "acme/web", 1, "abc1234");
    place_landed(&world, "acme/api", 1, "def5678");
    let landed = five_ticks(&world);
    let none = json!([]);
    assert_eq!(landed[0].as_array().unwrap().len(), 2, "{landed:?}");
    assert!(
        landed[1..].iter().all(|landed| *landed == none),
        "{landed:?}"
    );
    assert_eq!(landings(&world), [1, 1]);
    assert_eq!(
        outcomes(&world),
        [
            "acme/web landing main abc1234",
            "acme/api landing main def5678"
        ]
    );
}

/// Two hosts each recorded a send to one repository, and the second its
/// landing too. The read passes over both of the second's, and the next tick
/// writes the landing of the send that the item holds, once (rule-sends, "A
/// landing that the read passed over").
#[test]
fn a_landing_that_the_read_passed_over_is_written_once_more() {
    let world = world(&["acme/web"]);
    land(&world, &[lodash(&["acme/web"])]);
    tick(&world, FIRST_TICK);
    place_landed(&world, "acme/web", 1, "abc1234");
    let mut acts = world.acts();
    let (_, sent) = acts.last().unwrap().clone();
    tick(&world, SECOND_TICK);
    let (_, landed) = world.acts().pop().unwrap();
    let elsewhere = "2026-12-24T10:10:40Z";
    for (name, args) in [("v1.WindowSent", sent), ("v1.SendLanded", landed)] {
        acts.push((name.into(), written_again(&args, FIRST_TICK, elsewhere)));
    }
    world.lay_again(&acts);
    assert_eq!(outcomes(&world), ["acme/web open"]);
    let landed = five_ticks(&world);
    let none = json!([]);
    assert_eq!(landed[0].as_array().unwrap().len(), 1, "{landed:?}");
    assert!(
        landed[1..].iter().all(|landed| *landed == none),
        "{landed:?}"
    );
    assert_eq!(landings(&world), [1, 1]);
    assert_eq!(outcomes(&world), ["acme/web landing main abc1234"]);
}

/// The take of `line` on another host that saw none of this world's events.
fn taken_elsewhere(line: &str) -> (String, Value) {
    let other = world(&[]);
    land(&other, &[line.to_string()]);
    other.acts().pop().unwrap()
}

/// A world where lodash 4.17.21, offered to web and api, was sent to web,
/// and api's place was made and its send not recorded.
fn cut_off_after_api() -> World {
    let world = world(&THREE);
    land(&world, &[lodash(&["acme/web", "acme/api"])]);
    world.flume_ends_the_tick("after 2");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    assert_eq!(sends(&world), three_sends()[..1]);
    world
}

/// Lays `take`, another host's, before the first event named `before`, and
/// holds that the next tick records api's place under its own number and
/// starts docs under one that no other has.
fn docs_gets_its_own_place(world: &World, take: (String, Value), before: &str) {
    let mut acts = world.acts();
    let at = acts.iter().position(|(name, _)| name == before).unwrap();
    acts.insert(at, take);
    world.lay_again(&acts);
    let second = tick(world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(
        sent(&second),
        [target(2, "acme/api"), target(3, "acme/docs")]
    );
    assert!(second["sent"][0]["found"].is_string(), "{second}");
    assert!(second["sent"][1]["launch"].is_array(), "{second}");
    assert_eq!(world.flume_places(), three_places());
    assert_eq!(sends(world), three_sends());
    let third = tick(world, THIRD_TICK);
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(third["sent"], json!([]), "{third}");
}

/// rule-sends, "A version that comes to stand before the close".
#[test]
fn a_number_stands_when_a_version_comes_before_the_close() {
    let world = cut_off_after_api();
    let zod = line("zod", "3.23.10", "2026-12-24T08:00:00Z", &["acme/docs"]);
    docs_gets_its_own_place(&world, taken_elsewhere(&zod), "v1.WindowClosed");
}

/// Another host's take of the same version, with other facts, comes to
/// stand first, and is the one held.
#[test]
fn a_number_stands_when_the_versions_facts_change() {
    let world = cut_off_after_api();
    let other = lodash(&["acme/docs", "acme/web", "acme/api"]);
    docs_gets_its_own_place(&world, taken_elsewhere(&other), "v1.CaptureTaken");
}

/// rule-sends, "A rule whose repository changed before the record".
#[test]
fn a_place_is_recorded_for_the_repository_that_it_runs_in() {
    let world = World::new(&settings(Some("acme/web")));
    world.clone_of("acme/web");
    world.clone_of("acme/api");
    land(&world, &[lodash(&THREE)]);
    world.flume_ends_the_tick("after 1");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    world.set_settings(&settings(Some("acme/api")));
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sent(&second), [target(1, "acme/web")]);
    assert!(second["sent"][0]["found"].is_string(), "{second}");
    let third = tick(&world, THIRD_TICK);
    assert_eq!(third["sent"], json!([]), "{third}");
    assert_eq!(world.flume_places(), [format!("web@update--{ITEM}--1")]);
    assert_eq!(sends(&world), [(1, target(1, "acme/web"))]);
}

/// A start whose repository has no clone here does not have flume asked for
/// its places, so a place that a stopped tick left with no send is recorded
/// only once that clone stands (rule-sends, "A rule whose new repository has
/// no clone here").
#[test]
fn a_place_is_recorded_once_its_items_start_has_a_clone() {
    let world = World::new(&settings(Some("acme/web")));
    world.clone_of("acme/web");
    land(&world, &[lodash(&THREE)]);
    world.flume_ends_the_tick("after 1");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    world.set_settings(&settings(Some("acme/api")));
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(second["passed_over"], json!([no_clone("acme/api")]));
    assert_eq!(second["sent"], json!([]));
    assert_eq!(sends(&world), []);
    assert_eq!(to_come(&world), (json!(THREE), json!(["acme/api"])));
    world.clone_of("acme/api");
    let third = tick(&world, THIRD_TICK);
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(sent(&third), [target(1, "acme/web")]);
    assert!(third["sent"][0]["found"].is_string(), "{third}");
    let fourth = tick(&world, "2026-12-24T10:13:30Z");
    assert_eq!(fourth["errors"], json!([]), "{fourth}");
    assert_eq!(fourth["sent"], json!([]), "{fourth}");
    assert_eq!(world.flume_places(), [format!("web@update--{ITEM}--1")]);
    assert_eq!(sends(&world), [(1, target(1, "acme/web"))]);
}

/// A place that a stopped tick left with no send, once the rule leaves
/// nothing of its item to start, is not known: no tick asks flume for its
/// places (rule-sends, "A rule that leaves nothing to start").
#[test]
fn a_place_is_not_known_once_its_rule_leaves_nothing_to_start() {
    let world = world(&["acme/web"]);
    land(&world, &[lodash(&["acme/web"])]);
    world.flume_ends_the_tick("after 1");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    let person = settings(None).replace("kind = \"update\"", "person = \"look at it\"");
    world.set_settings(&person);
    let asked = world.out("flume/asks");
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(second["sent"], json!([]));
    assert_eq!(world.out("flume/asks"), asked);
    assert_eq!(sends(&world), []);
    assert_eq!(world.flume_places(), [format!("web@update--{ITEM}--1")]);
}

/// Two ticks at once can each give one number, each in its own repository.
/// The store takes the first send of the two and refuses the other, whose
/// place the next tick records under a free number, and the place's landing
/// is read under that number (rule-sends, "Two places of one number").
#[test]
fn a_place_whose_number_is_held_is_recorded_under_another() {
    let world = world(&["acme/web", "acme/docs"]);
    land(&world, &[lodash(&["acme/web", "acme/docs"])]);
    world.flume_refuses("acme/docs", true);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(sent(&first), [target(1, "acme/web")]);
    world.flume_refuses("acme/docs", false);
    let mark = format!("millpond local {ITEM} send 1 asked by rule:acme-patches in acme/docs");
    world.flume_holds("docs", &format!("update--{ITEM}--1"), &mark);
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sent(&second), [target(1, "acme/docs")]);
    assert_eq!(
        sends(&world),
        [(1, target(1, "acme/web")), (2, target(1, "acme/docs"))]
    );
    place_landed(&world, "acme/docs", 1, "abc1234");
    let third = tick(&world, THIRD_TICK);
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(third["sent"], json!([]), "{third}");
    assert_eq!(landings(&world), [2]);
    assert_eq!(world.flume_places().len(), 2);
}

/// flume made the place and answered with an error: the tick names the error
/// and gives the number to no other repository, and the next tick finds the
/// place and records it (rule-sends, "flume makes the place and answers with
/// an error").
#[test]
fn a_place_made_under_an_error_is_found() {
    let world = landed();
    world.flume_makes_and_errs(2);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(
        sent(&first),
        [target(1, "acme/web"), target(3, "acme/docs")]
    );
    assert_eq!(
        first["errors"],
        json!([format!(
            "{ITEM} in acme/api: flume refused the launch of {ITEM}--2: its host stopped answering"
        )])
    );
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sent(&second), [target(2, "acme/api")]);
    assert!(second["sent"][0]["found"].is_string(), "{second}");
    assert_eq!(world.flume_places(), three_places());
    assert_eq!(world.out("flume/calls").unwrap().lines().count(), 3);
}

/// While flume does not give the mark of a place that is named for the
/// item, nothing of the item is started, and the tick after it does starts
/// all (rule-sends, "A place whose mark flume does not give").
#[test]
fn a_place_of_an_unknown_mark_holds_its_item() {
    let world = landed();
    let name = format!("update--{ITEM}--4");
    world.flume_holds("jobs", &name, "");
    let status = world.path(&format!("out/flume/places/jobs@{name}.status"));
    let held = std::fs::read(&status).unwrap();
    std::fs::remove_file(&status).unwrap();
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["sent"], json!([]), "{first}");
    let errors = first["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{first}");
    let said = errors[0].as_str().unwrap();
    let asked = format!("{ITEM}: flume could not say who asked for ");
    assert!(said.starts_with(&asked), "{said}");
    assert_eq!(world.out("flume/calls"), None);
    std::fs::write(&status, held).unwrap();
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sends(&world), three_sends());
}

/// The day's number holds each repository's start by itself, and holds no
/// place that a stopped tick made: that one is recorded, the other two wait
/// on a line each, and the act of one starts its own alone (update-limit,
/// "One version that waits in two repositories").
#[test]
fn each_repository_waits_by_itself() {
    let world = landed();
    world.flume_ends_the_tick("after 1");
    let ended = world.millpond(&["tick"], FIRST_TICK, "");
    assert_eq!(ended.status.signal(), Some(9), "{ended:?}");
    world.set_settings(&format!("updates_a_day = 0\n{}", settings(None)));
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(sent(&second), [target(1, "acme/web")]);
    assert!(second["sent"][0]["found"].is_string(), "{second}");
    let line = format!("updates/waits/20261224T101130Z/{ITEM}");
    let waits = |repository: &str, line: &str| json!({"repository": repository, "line": line, "updates": 1});
    assert_eq!(
        second["waiting"],
        json!([
            waits("acme/api", &line),
            waits("acme/docs", &format!("{line}-2"))
        ])
    );
    world.json(&["updates", "--take", "acme/docs"], THIRD_TICK, "");
    let third = tick(&world, "2026-12-24T10:13:30Z");
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(sent(&third), [target(2, "acme/docs")]);
    assert_eq!(third["waiting"], json!([waits("acme/api", &line)]));
    assert_eq!(world.out("flume/calls").unwrap().lines().count(), 2);
}

/// A repository that has had its number of the day holds its own start and
/// no other's (update-limit, "One version in three repositories").
#[test]
fn one_repository_at_its_number_holds_no_other() {
    let world = world(&THREE);
    world.set_settings(&format!("updates_a_day = 1\n{}", settings(None)));
    let zod = line("zod", "3.23.10", "2026-12-24T08:00:00Z", &["acme/web"]);
    let zod = world.json(&["land"], "2026-12-24T09:53:00Z", &zod);
    assert_eq!(zod["taken"].as_array().unwrap().len(), 1, "{zod}");
    assert_eq!(sent(&tick(&world, "2026-12-24T10:00:30Z")).len(), 1);
    land(&world, &[lodash(&THREE)]);
    let next = tick(&world, FIRST_TICK);
    assert_eq!(next["errors"], json!([]), "{next}");
    assert_eq!(sent(&next), [target(1, "acme/api"), target(2, "acme/docs")]);
    assert_eq!(next["waiting"][0]["repository"], "acme/web", "{next}");
    assert_eq!(next["waiting"].as_array().unwrap().len(), 1, "{next}");
}

/// The rule named `acme/web`, and then names none: the version that was sent
/// there starts in no other repository, and the next one starts in each
/// (rule-sends, "A rule that then names none").
#[test]
fn a_rule_that_then_names_none_starts_nothing_old() {
    let world = World::new(&settings(Some("acme/web")));
    for clone in THREE {
        world.clone_of(clone);
    }
    land(&world, &[lodash(&THREE)]);
    assert_eq!(sent(&tick(&world, FIRST_TICK)), [target(1, "acme/web")]);
    world.set_settings(&settings(None));
    let second = tick(&world, SECOND_TICK);
    assert_eq!(second["errors"], json!([]), "{second}");
    assert_eq!(second["sent"], json!([]), "{second}");
    assert_eq!(to_come(&world), (json!(THREE), json!([])));
    zod_alone_starts(&world);
}

/// The `offered_to` and the `owed` that `millpond items` gives the item.
fn to_come(world: &World) -> (Value, Value) {
    let items = world.json(&["items"], THIRD_TICK, "");
    let item = &items["items"][0];
    assert_eq!(item["item"], ITEM, "{items}");
    (item["offered_to"].clone(), item["owed"].clone())
}

/// command-line, "What a closed item still starts".
#[test]
fn items_say_where_the_next_tick_starts_work() {
    let world = landed();
    assert_eq!(to_come(&world), (Value::Null, Value::Null), "an open item");
    world.flume_fails_to_list();
    tick(&world, FIRST_TICK);
    assert_eq!(to_come(&world), (json!(THREE), json!(THREE)));
    world.flume_refuses("acme/api", true);
    tick(&world, SECOND_TICK);
    assert_eq!(to_come(&world), (json!(THREE), json!(["acme/api"])));
    // The rule leaves api out, which a person chose: no tick says an error,
    // and the listing shows it with neither a send nor a place in `owed`.
    world.set_settings(&settings(Some("acme/web")));
    let third = tick(&world, THIRD_TICK);
    assert_eq!(third["errors"], json!([]), "{third}");
    assert_eq!(third["sent"], json!([]));
    assert_eq!(to_come(&world), (json!(THREE), json!([])));
}

/// An inbox whose items go to a planner starts none, so none is owed.
#[test]
fn items_that_go_to_a_planner_are_owed_no_start() {
    let world = landed();
    let planner = format!("items = \"planner\"\n{}", settings(None));
    world.set_settings(&planner);
    let first = tick(&world, FIRST_TICK);
    assert_eq!(first["closed"], json!([ITEM]));
    assert_eq!(first["sent"], json!([]));
    assert_eq!(to_come(&world), (json!(THREE), json!([])));
}
