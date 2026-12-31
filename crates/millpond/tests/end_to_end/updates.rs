//! The updates that start by themselves, through the binary: a drive whose
//! repositories take two in a day, each tick a process of its own, so what
//! one tick knows of another it reads from the drive's store. Past the
//! number each update waits as one line of the Inbox, and an advisory's
//! starts
//! (instant-updates-have-brakes-alerts-and-an-off-switch).

use std::process::Command;

use millpond::host::{HostConfig, Inbox, CONFIG};
use millpond::run;
use millpond::store::drive::local;
use millpond::store::open::Stores;
use millpond::take::Taker;
use serde_json::{json, Value};

use crate::common::{World, HOST};

/// A world whose rules launch an update of `~/Code/web` for each npm
/// package's release and one of `~/Code/api` for each PyPI package's, at
/// `number` updates in a day.
fn world(number: u64) -> World {
    let world = World::new(&format!(
        r#"updates_a_day = {number}

[policy]
host = "{HOST}"

[priorities]
normal = 20

[[rules]]
name = "web-bumps"
match = {{ identity = {{ contains = "pkg:npm/" }} }}
kind = "update"
repository = "~/Code/web"
priority = "normal"

[[rules]]
name = "api-bumps"
match = {{ identity = {{ contains = "pkg:pypi/" }} }}
kind = "update"
repository = "~/Code/api"
priority = "normal"
"#
    ));
    for repository in ["web", "api"] {
        std::fs::create_dir_all(world.path("home/Code").join(repository)).unwrap();
    }
    world
}

/// The release of `package`, `<type>/<name>`, at `version`, at `now`, stating
/// the advisory `advisory` where there is one, and else `none`.
fn release(package: &str, version: &str, advisory: Option<&str>, now: &str) -> String {
    let advisories = advisory.map_or(json!("none"), |advisory| json!([advisory]));
    json!({"capture": {
        "key": format!("release/{package}/{version}"),
        "source": "release",
        "event_at": now,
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
            "identity": format!("pkg:{package}"),
            "version": version,
            "advisories": advisories,
        },
    }})
    .to_string()
}

/// Lands the [`release`] of these.
fn land(world: &World, package: &str, version: &str, advisory: Option<&str>, now: &str) {
    let line = release(package, version, advisory, now);
    let report = world.json(&["land"], now, &line);
    assert_eq!(report["taken"].as_array().unwrap().len(), 1, "{report}");
}

/// A [`world`] whose settings name the adapter `headwater` on this host, due
/// at a new year alone once it ran, and trust it for advisories. It offers
/// what [`offers`] wrote.
fn trusting(number: u64) -> World {
    let world = world(number);
    let script = world.script(
        "adapters/headwater.sh",
        "#!/bin/sh\ncat offered\necho '{\"done\": {\"listed\": 1, \"failed\": []}}'\n",
    );
    std::fs::write(world.path("adapters/offered"), "").unwrap();
    std::fs::write(
        world.path("adapters/adapter.toml"),
        format!(
            "[adapter.headwater]\ncommand = [\"{}\"]\nconfig = \"config.schema.json\"\nsecrets = []\n",
            script.display()
        ),
    )
    .unwrap();
    std::fs::write(world.path("adapters/config.schema.json"), "{}\n").unwrap();
    let settings = std::fs::read_to_string(world.path("settings.toml")).unwrap();
    world.set_settings(&format!(
        "{settings}\n[adapters.headwater]\nhost = \"{HOST}\"\nschedule = \"0 0 1 1 *\"\nadvisories = true\n"
    ));
    world
}

/// Has `headwater` offer the [`release`] of these at its next run.
fn offered(world: &World, package: &str, version: &str, advisory: Option<&str>, now: &str) {
    let line = release(package, version, advisory, now);
    std::fs::write(world.path("adapters/offered"), format!("{line}\n")).unwrap();
}

/// Has `headwater` offer the [`release`] of these, and runs it with
/// [`run_with_trust`].
fn offers(world: &World, package: &str, version: &str, advisory: Option<&str>, now: &str) {
    offered(world, package, version, advisory, now);
    run_with_trust(world, now, &[]);
}

/// Runs `headwater`, which offers one release, as the host's own settings do,
/// with `envs` as [`World::millpond_with`] takes them. The binary takes those
/// settings only from the home folder of the account that runs it, which no
/// test writes, so [`headwater_runs_by_the_hosts_own_settings`] runs it in a
/// process of its own, at the world's clock.
fn run_with_trust(world: &World, now: &str, envs: &[(&str, Option<&str>)]) {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args([
        "--ignored",
        "--exact",
        "updates::headwater_runs_by_the_hosts_own_settings",
    ]);
    let output = world.placed(command, now, envs).output().unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
}

/// The run that [`run_with_trust`] starts, in the world that its environment names.
#[test]
#[ignore = "run_with_trust starts it in a world"]
fn headwater_runs_by_the_hosts_own_settings() {
    let path = std::path::PathBuf::from(std::env::var_os(CONFIG).unwrap());
    let text = std::fs::read_to_string(&path).unwrap();
    let host = HostConfig {
        own: true,
        ..HostConfig::read(&text, &path).unwrap()
    };
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let stores = Stores::new(runtime.handle().clone());
    let inbox = Inbox::of(local());
    let taker = Taker {
        inbox: &inbox,
        stores: &stores,
        machine: HOST,
        limit: None,
    };
    let settings = taker.settings().unwrap();
    let ran = run::configured(&taker, &host, &settings, "headwater").unwrap();
    assert_eq!(ran.without_trust, None);
    let report: Value = serde_json::from_str(&ran.report.to_json()).unwrap();
    assert_eq!(report["taken"].as_array().unwrap().len(), 1, "{report}");
    assert!(stores.end().is_ok());
}

/// A tick at `now` that ends with no error.
fn tick(world: &World, now: &str) -> Value {
    let tick = world.json(&["tick"], now, "");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    tick
}

/// The items that `tick` sent.
fn sent(tick: &Value) -> Vec<&str> {
    tick["sent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sent| sent["item"].as_str().unwrap())
        .collect()
}

/// The keys of the captures that are millpond's own, in the store's order.
fn own(world: &World) -> Vec<String> {
    world
        .acts()
        .iter()
        .filter_map(|(_, args)| args["key"].as_str())
        .filter(|key| key.starts_with("updates/"))
        .map(str::to_string)
        .collect()
}

/// How many launches flume was asked for.
fn launches(world: &World) -> usize {
    world
        .out("flume/calls")
        .map_or(0, |calls| calls.lines().count())
}

/// The line of a world of [`three_wait`].
const LINE: &str = "updates/waits/20261219T100230Z/web-bumps-20261219T100200Z";

/// A world at two updates in a day where five updates of `~/Code/web`
/// closed on 2026-12-19, a minute apart from 10:00, each by a tick of its
/// own: two are sent and three wait.
fn three_wait() -> World {
    let world = world(2);
    for (n, (package, version)) in [
        ("npm/react", "19.2.4"),
        ("npm/vue", "3.6.1"),
        ("npm/lodash", "4.17.20"),
        ("npm/lodash", "4.17.21"),
        ("npm/zod", "4.2.0"),
    ]
    .into_iter()
    .enumerate()
    {
        land(
            &world,
            package,
            version,
            None,
            &format!("2026-12-19T10:0{n}:00Z"),
        );
        let tick = tick(&world, &format!("2026-12-19T10:0{n}:30Z"));
        assert_eq!(sent(&tick).len(), usize::from(n < 2), "{tick}");
    }
    world
}

/// Five updates close: two are sent, and three wait as one capture of the
/// source `millpond`, which no later tick adds an event to (update-limit,
/// "Three that wait", "Ticks with nothing new", "A tick that holds two").
#[test]
fn the_third_update_of_a_day_waits_as_one_line() {
    let world = three_wait();
    assert_eq!(launches(&world), 2);
    assert_eq!(own(&world), [LINE]);
    let (name, args) = world.acts().pop().unwrap();
    assert_eq!(name, "v1.WindowClosed", "{args}");
    let line = world
        .file_in_store(&format!("inbox/captures/{LINE}/capture.rec"))
        .unwrap();
    assert!(line.contains("source: millpond\n"), "{line}");
    assert!(
        line.contains("title: Updates of ~/Code/web wait for you\n"),
        "{line}"
    );
    let events = world.events();
    for minute in 5..8 {
        let tick = tick(&world, &format!("2026-12-19T10:0{minute}:30Z"));
        assert_eq!(sent(&tick), [""; 0], "{tick}");
        assert_eq!(
            tick["waiting"],
            json!([{"repository": "~/Code/web", "line": LINE, "updates": 3}])
        );
    }
    assert_eq!(world.events(), events);
    let status = world.json(&["status"], "2026-12-19T10:09:00Z", "");
    assert_eq!(status["unmoved"]["millpond"]["count"], 1, "{status}");
}

#[test]
fn another_repository_is_not_held() {
    let world = three_wait();
    land(&world, "pypi/httpx", "1.0.0", None, "2026-12-19T10:10:00Z");
    let tick = tick(&world, "2026-12-19T10:10:30Z");
    assert_eq!(sent(&tick), ["api-bumps-20261219T101000Z"]);
    assert_eq!(tick["waiting"][0]["updates"], 3, "{tick}");
}

/// At one update in a day, a launch that flume refuses records no send and
/// counts for nothing: the next tick asks for it again, and only the
/// update after it waits (update-limit, "A launch that flume refuses").
#[test]
fn a_refused_launch_counts_for_nothing() {
    let world = world(1);
    let flume = std::fs::read_to_string(world.path("fake/flume")).unwrap();
    world.script(
        "fake/flume",
        &flume.replacen(
            "#!/bin/sh\n",
            "#!/bin/sh\nif [ \"$1\" = launch ] && mkdir \"$FAKE_OUT.refused\" 2>/dev/null; then echo 'no room' >&2; exit 1; fi\n",
            1,
        ),
    );
    land(&world, "npm/react", "19.2.4", None, "2026-12-19T10:00:00Z");
    let refused = world.json(&["tick"], "2026-12-19T10:00:30Z", "");
    assert_eq!(sent(&refused), [""; 0], "{refused}");
    assert_eq!(refused["waiting"], json!([]), "{refused}");
    let why = refused["errors"][0].as_str().unwrap();
    assert!(why.contains("no room"), "{why}");
    assert!(!world.events().iter().any(|name| name == "v1.WindowSent"));
    let again = tick(&world, "2026-12-19T10:01:30Z");
    assert_eq!(sent(&again), ["web-bumps-20261219T100000Z"]);
    land(&world, "npm/vue", "3.6.1", None, "2026-12-19T10:02:00Z");
    let next = tick(&world, "2026-12-19T10:02:30Z");
    assert_eq!(sent(&next), [""; 0], "{next}");
    assert_eq!(next["waiting"][0]["updates"], 1, "{next}");
}

/// The day's turn starts nothing that waits, and the next day's update
/// joins the line (update-limit, "The next day").
#[test]
fn the_next_day_starts_nothing_that_waits() {
    let world = three_wait();
    land(&world, "npm/vite", "8.0.0", None, "2026-12-20T09:00:00Z");
    let tick = tick(&world, "2026-12-20T09:00:30Z");
    assert_eq!(sent(&tick), [""; 0], "{tick}");
    assert_eq!(
        tick["waiting"],
        json!([{"repository": "~/Code/web", "line": LINE, "updates": 4}])
    );
    assert_eq!(own(&world), [LINE]);
    assert_eq!(launches(&world), 2);
}

/// A version that answers an advisory is sent past the number, and its
/// entry of `sent` says so; an entry below the number says nothing
/// (update-limit, "Past the number").
#[test]
fn an_advisory_does_not_wait_and_the_tick_says_so() {
    let world = trusting(1);
    let advisory = Some("GHSA-35jh-r3h4-6jhm");
    offers(
        &world,
        "npm/react",
        "19.2.4",
        advisory,
        "2026-12-19T10:00:00Z",
    );
    let first = tick(&world, "2026-12-19T10:00:30Z");
    assert_eq!(sent(&first), ["web-bumps-20261219T100000Z"]);
    assert_eq!(first["sent"][0].get("said"), None, "{first}");
    offers(
        &world,
        "npm/lodash",
        "4.17.21",
        advisory,
        "2026-12-19T10:01:00Z",
    );
    let past = tick(&world, "2026-12-19T10:01:30Z");
    assert_eq!(sent(&past), ["web-bumps-20261219T100100Z"]);
    assert_eq!(
        past["sent"][0]["said"],
        "started past the day's number: it answers GHSA-35jh-r3h4-6jhm"
    );
    assert_eq!(past["waiting"], json!([]));
    assert_eq!(own(&world), [""; 0]);
}

/// No command that a person or a program runs says that a version is a
/// security fix: the intake's word goes by the number, and a declaration that
/// takes the trusted adapter's name is refused. A text of that adapter that
/// names no advisory goes by the number too, and one tick says so
/// (update-limit, "A command's word", "A word that names no advisory").
#[test]
fn a_commands_word_for_an_advisory_waits() {
    let world = trusting(0);
    let advisory = Some("GHSA-35jh-r3h4-6jhm");
    land(
        &world,
        "npm/react",
        "19.2.4",
        advisory,
        "2026-12-19T10:00:00Z",
    );
    let landed = tick(&world, "2026-12-19T10:00:30Z");
    assert_eq!(sent(&landed), [""; 0], "{landed}");
    assert_eq!(landed["passed_over"], json!([]), "{landed}");

    let events = world.events();
    let declared = world.path("adapters/adapter.toml");
    let by_hand = world.millpond(
        &["land", "--run", declared.to_str().unwrap()],
        "2026-12-19T10:01:00Z",
        "",
    );
    assert_eq!(by_hand.status.code(), Some(1));
    let said = String::from_utf8_lossy(&by_hand.stderr);
    assert!(said.contains("`millpond run headwater` alone"), "{said}");
    assert_eq!(world.events(), events);

    offers(
        &world,
        "npm/vue",
        "3.6.1",
        Some("no"),
        "2026-12-19T10:02:00Z",
    );
    let no = tick(&world, "2026-12-19T10:02:30Z");
    assert_eq!(sent(&no), [""; 0], "{no}");
    let said = no["passed_over"].as_array().unwrap();
    assert_eq!(said.len(), 1, "{no}");
    let begins = "`no` of web-bumps-20261219T100200Z is passed over";
    assert!(said[0].as_str().unwrap().starts_with(begins), "{no}");
    let again = tick(&world, "2026-12-19T10:03:30Z");
    assert_eq!(again["passed_over"], json!([]), "{again}");

    offers(&world, "npm/zod", "4.2.0", advisory, "2026-12-19T10:04:00Z");
    let fix = tick(&world, "2026-12-19T10:04:30Z");
    assert_eq!(sent(&fix), ["web-bumps-20261219T100400Z"], "{fix}");
}

/// A run by settings that `MILLPOND_CONFIG` names, which claim the trusted
/// host's name and declare a program as the trusted adapter, takes its
/// captures and says once that it ran without trust. Its word for an advisory
/// goes by the number, by `millpond run` and by a tick (update-limit, "A run by
/// a file that a variable names").
#[test]
fn a_run_by_a_file_that_a_variable_names_has_no_trust() {
    let world = trusting(0);
    let advisory = Some("GHSA-35jh-r3h4-6jhm");
    offered(
        &world,
        "npm/react",
        "19.2.4",
        advisory,
        "2026-12-19T10:00:00Z",
    );
    let first = tick(&world, "2026-12-19T10:00:30Z");
    assert_eq!(sent(&first), [""; 0], "{first}");
    let why = first["ran"][0]["without_trust"].as_str().unwrap();
    assert!(why.contains("which alone give trust"), "{first}");

    offered(&world, "npm/zod", "4.2.0", advisory, "2026-12-19T10:01:00Z");
    let run = world.millpond(&["run", "headwater"], "2026-12-19T10:01:00Z", "");
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{said}");
    assert_eq!(said.matches("ran without trust").count(), 1, "{said}");
    let second = tick(&world, "2026-12-19T10:01:30Z");
    assert_eq!(sent(&second), [""; 0], "{second}");
    let by: Vec<Value> = world
        .acts()
        .into_iter()
        .filter(|(_, args)| {
            let key = args["key"].as_str();
            key.is_some_and(|key| key.starts_with("release/"))
        })
        .map(|(_, args)| args["adapter"].clone())
        .collect();
    assert_eq!(
        by,
        [
            json!("headwater/without-trust"),
            json!("headwater/without-trust")
        ]
    );
}

/// Each adapter's run asks the tool that it names, though the one who started
/// millpond has another program of that name first on PATH, and sees none of
/// their variables but the few. What its declaration names in `pass_env`
/// passes in a trusted adapter's run alone, and the line of another that is
/// not complete names what did not pass. Its secrets reach each run
/// (adapter-runs, "A program of the same name", "A variable that nobody
/// named", "A variable that an adapter without trust names").
#[test]
fn each_adapters_run_gets_a_clean_environment() {
    let world = trusting(0);
    let other = world.script(
        "other/uname",
        "#!/bin/sh\necho ran > \"$(dirname \"$0\")/../other-ran\"\n",
    );
    let script = world.script(
        "adapters/headwater.sh",
        "#!/bin/sh\nuname > /dev/null\nenv > seen\ncat offered\necho '{\"done\": {\"listed\": 1, \"failed\": []}}'\n[ ! -e fails ]\n",
    );
    std::fs::create_dir_all(world.path("secrets")).unwrap();
    std::fs::write(world.path("secrets/ACME_KEY"), "made-up\n").unwrap();
    std::fs::write(
        world.path("adapters/adapter.toml"),
        format!(
            "[adapter.headwater]\ncommand = [\"{}\"]\nconfig = \"config.schema.json\"\nsecrets = [\"ACME_KEY\"]\npass_env = [\"ACME_REGION\"]\nprograms = [\"uname\"]\n",
            script.display()
        ),
    )
    .unwrap();
    let path = format!(
        "{}:{}",
        other.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let envs = [
        ("PATH", Some(path.as_str())),
        ("TMPDIR", world.dir.path().to_str()),
        ("HTTPS_PROXY", Some("http://proxy.acme.example")),
        ("ACME_REGION", Some("west")),
        ("ACME_SITE", Some("east")),
    ];
    let saw = |region: Option<&str>| {
        assert!(
            !world.path("other-ran").exists(),
            "another `uname` answered"
        );
        let seen = std::fs::read_to_string(world.path("adapters/seen")).unwrap();
        std::fs::remove_file(world.path("adapters/seen")).unwrap();
        let value = |name: &str| {
            let mut lines = seen.lines().filter_map(|line| line.split_once('='));
            lines
                .find(|(held, _)| *held == name)
                .map(|(_, value)| value)
        };
        assert_eq!(value("ACME_REGION"), region);
        assert_eq!(value("ACME_KEY"), Some("made-up"));
        assert_eq!(value("HTTPS_PROXY"), Some("http://proxy.acme.example"));
        for held_back in ["ACME_SITE", "MILLPOND_CONFIG", "XDG_STATE_HOME", "FAKE_OUT"] {
            assert_eq!(value(held_back), None, "{held_back}");
        }
        assert!(value("CAPTURE_CONFIG").is_some());
        assert!(value("HOME").is_some());
        assert_ne!(value("HOME"), world.path("home").to_str());
        assert!(value("TMPDIR").is_some());
        assert_ne!(value("TMPDIR"), world.dir.path().to_str());
    };
    let run = |now: &str| {
        let ran = world.millpond_with(&["run", "headwater"], now, "", &envs);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{said}");
    };

    // A trusted adapter's run, by the host's own settings.
    offered(&world, "npm/vue", "3.6.1", None, "2026-12-19T10:00:00Z");
    run_with_trust(&world, "2026-12-19T10:00:00Z", &envs);
    saw(Some("west"));

    // The same adapter by a file that a variable names, which gives no trust.
    run("2026-12-19T10:01:00Z");
    saw(None);

    // An adapter that the settings do not trust, whose run then fails.
    let settings = std::fs::read_to_string(world.path("settings.toml")).unwrap();
    world.set_settings(&settings.replace("advisories = true\n", ""));
    run("2026-12-19T10:02:00Z");
    saw(None);
    std::fs::write(world.path("adapters/fails"), "").unwrap();
    world.millpond_with(&["run", "headwater"], "2026-12-19T10:03:00Z", "", &envs);
    saw(None);
    let status = world.json(&["status"], "2026-12-19T10:03:00Z", "");
    let last = &status["adapters"]["headwater"]["status"]["last_report"];
    let last = last.as_str().unwrap();
    assert!(last.contains("so ACME_REGION did not pass here"), "{last}");
    assert!(!last.contains("west"), "{last}");
}

/// A program that an adapter needs and that is not there is named with what
/// to do, whether the settings trust the adapter or not (adapter-runs, "A
/// program that is not there").
#[test]
fn an_adapter_that_lacks_a_program_is_not_run() {
    let world = trusting(0);
    let declared = world.path("adapters/adapter.toml");
    let text = std::fs::read_to_string(&declared).unwrap();
    std::fs::write(
        &declared,
        format!("{text}programs = [\"no-such-tool-of-acme\"]\n"),
    )
    .unwrap();
    let refused = |now: &str| {
        let ran = world.millpond(&["run", "headwater"], now, "");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(!ran.status.success());
        assert!(
            said.contains("the program `no-such-tool-of-acme`"),
            "{said}"
        );
        assert!(said.contains("install it in one of them"), "{said}");
    };
    refused("2026-12-19T10:00:00Z");
    let settings = std::fs::read_to_string(world.path("settings.toml")).unwrap();
    world.set_settings(&settings.replace("advisories = true\n", ""));
    refused("2026-12-19T10:01:00Z");
}

/// Takes what waits of `repository` at `now` on the host `vega`, whose
/// tick closes and sends nothing of the drive.
fn take(world: &World, repository: &str, now: &str) -> std::process::Output {
    let vega = world.path("vega.toml");
    std::fs::write(&vega, "host = \"vega\"\n").unwrap();
    world.millpond_with(
        &["updates", "--take", repository],
        now,
        "",
        &[("MILLPOND_CONFIG", Some(vega.to_str().unwrap()))],
    )
}

/// Takes what waits of `~/Code/web` at `now`, and gives the act's answer.
fn taken(world: &World, now: &str) -> Value {
    let output = take(world, "~/Code/web", now);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// One act on another host commits one event and asks flume nothing, the
/// ticks of the policy's host send each update that waited, as many in a day
/// as the number, the rest the next day with no other act, and no signal of the source `millpond` waits for a move (update-limit, "Taken
/// on another computer").
#[test]
fn one_act_starts_all_that_waits_by_the_same_number() {
    let world = three_wait();
    let before = world.events().len();
    let waited = [
        "web-bumps-20261219T100200Z",
        "web-bumps-20261219T100300Z",
        "web-bumps-20261219T100400Z",
    ];
    let act = taken(&world, "2026-12-19T10:10:00Z");
    assert_eq!(act["starts"], json!(waited), "{act}");
    assert_eq!(launches(&world), 2);
    let acts = world.acts();
    assert_eq!(acts.len(), before + 1);
    let (name, args) = acts.last().unwrap();
    assert_eq!(name, "v1.CaptureTaken");
    assert_eq!(args["host"], "vega");
    assert_eq!(
        args["key"],
        LINE.replace("updates/waits/", "updates/taken/")
    );
    let tick = tick(&world, "2026-12-19T10:10:30Z");
    assert_eq!(sent(&tick), waited[..2]);
    let later = json!([{"repository": "~/Code/web", "line": null, "updates": 0, "taken": 1}]);
    assert_eq!(tick["waiting"], later);
    let again = self::tick(&world, "2026-12-19T23:59:59Z");
    assert_eq!((sent(&again).len(), &again["waiting"]), (0, &later));
    let next = self::tick(&world, "2026-12-20T00:00:00Z");
    assert_eq!(sent(&next), waited[2..]);
    assert_eq!(next["waiting"], json!([]));
    assert_eq!(launches(&world), 5);
    let status = world.json(&["status"], "2026-12-20T00:01:00Z", "");
    assert_eq!(status["unmoved"].get("millpond"), None, "{status}");
}

/// Four updates are taken on the next day and a fifth closes after that: two
/// of the four are sent that day beside the fifth, and the day's own count is
/// 1; the other two are sent the day after (update-limit, "Taken the next
/// day").
#[test]
fn what_a_person_takes_counts_apart() {
    let world = three_wait();
    land(&world, "npm/vite", "8.0.0", None, "2026-12-20T09:00:00Z");
    assert_eq!(sent(&tick(&world, "2026-12-20T09:00:30Z")), [""; 0]);
    let act = taken(&world, "2026-12-20T09:01:00Z");
    assert_eq!(act["starts"].as_array().unwrap().len(), 4, "{act}");
    land(&world, "npm/astro", "6.0.0", None, "2026-12-20T09:02:00Z");
    let day = tick(&world, "2026-12-20T09:02:30Z");
    assert_eq!(sent(&day).len(), 3, "{day}");
    assert_eq!(day["waiting"][0]["taken"], 2, "{day}");
    let listed = world.json(&["updates", "--json"], "2026-12-20T09:03:00Z", "");
    let of_web = &listed["repositories"][0];
    assert_eq!(of_web["started_today"], 1, "{listed}");
    assert_eq!(of_web["taken"].as_array().unwrap().len(), 2, "{listed}");
    let after = tick(&world, "2026-12-21T00:00:30Z");
    assert_eq!(sent(&after).len(), 2, "{after}");
    let listed = world.json(&["updates", "--json"], "2026-12-20T09:03:00Z", "");
    assert_eq!(
        listed,
        json!({"drive": "local", "updates_a_day": 2, "repositories": [{
            "repository": "~/Code/web",
            "started_today": 1,
            "line": null,
            "since": null,
            "waiting": [],
            "taken": [],
        }]})
    );
}

/// The act on the day of the number leaves the day's count at the number:
/// the next update waits on a second line (update-limit, "More on the day of
/// the act").
#[test]
fn a_second_line_opens_on_the_day_of_the_act() {
    let world = three_wait();
    taken(&world, "2026-12-19T10:10:00Z");
    land(&world, "npm/vite", "8.0.0", None, "2026-12-19T10:11:00Z");
    let tick = tick(&world, "2026-12-19T10:11:30Z");
    assert_eq!(sent(&tick).len(), 2, "{tick}");
    let second = "updates/waits/20261219T101130Z/web-bumps-20261219T101100Z";
    assert_eq!(
        tick["waiting"],
        json!([{"repository": "~/Code/web", "line": second, "updates": 1, "taken": 1}])
    );
    let act = LINE.replace("updates/waits/", "updates/taken/");
    assert_eq!(own(&world), [LINE, &act, second]);
}

/// A take of a repository with no open line exits 1, says so and commits
/// nothing (update-limit, "Nothing waits").
#[test]
fn a_take_of_nothing_exits_1() {
    let world = three_wait();
    let events = world.events();
    let output = take(&world, "~/Code/api", "2026-12-19T10:10:00Z");
    assert_eq!(output.status.code(), Some(1));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("no update of `~/Code/api` waits"), "{said}");
    assert_eq!(world.events(), events);
}

/// The settings of a drive whose rules each update `~/Code/web`, one for
/// each package of `packages`, named `<package>-bumps`, at `number` updates
/// in a day.
fn a_rule_each(number: u64, packages: &[&str]) -> String {
    let mut settings = format!(
        "updates_a_day = {number}\n\n[policy]\nhost = \"{HOST}\"\n\n[priorities]\nnormal = 20\n"
    );
    for package in packages {
        settings.push_str(&format!(
            r#"
[[rules]]
name = "{package}-bumps"
match = {{ identity = "pkg:npm/{package}" }}
kind = "update"
repository = "~/Code/web"
priority = "normal"
"#
        ));
    }
    settings
}

/// A world of the settings `settings`, with the folder of `~/Code/web`.
fn world_of(settings: &str) -> World {
    let world = World::new(settings);
    std::fs::create_dir_all(world.path("home/Code/web")).unwrap();
    world
}

/// Has the fake flume run `first`, a line of sh, at the end of its first
/// launch alone.
fn at_the_first_launch(world: &World, first: &str) {
    let flume = std::fs::read_to_string(world.path("fake/flume")).unwrap();
    world.script(
        "fake/flume",
        &format!("{flume}if mkdir \"$FAKE_OUT/first\" 2>/dev/null; then {first}; fi\n"),
    );
}

/// One update short of the number, five more close in one tick: one starts,
/// four wait, and one line opens. The next day's first tick starts none of
/// them (update-limit, "One tick that passes the number").
#[test]
fn one_tick_with_many_starts_only_up_to_the_number() {
    const MORE: [&str; 5] = ["astro", "lodash", "react", "vue", "zod"];
    let world = world_of(&a_rule_each(3, &[&["one", "two"][..], &MORE[..]].concat()));
    for (package, now) in [
        ("npm/one", "2026-12-19T09:00:00Z"),
        ("npm/two", "2026-12-19T09:01:00Z"),
    ] {
        land(&world, package, "1.0.0", None, now);
        assert_eq!(sent(&tick(&world, now)).len(), 1);
    }
    for package in MORE {
        let package = format!("npm/{package}");
        land(&world, &package, "1.0.0", None, "2026-12-19T23:59:00Z");
    }
    let many = tick(&world, "2026-12-19T23:59:59Z");
    assert_eq!(many["closed"].as_array().unwrap().len(), 5, "{many}");
    assert_eq!(sent(&many), ["astro-bumps-20261219T235900Z"]);
    let line = "updates/waits/20261219T235959Z/lodash-bumps-20261219T235900Z";
    let waiting = json!([{"repository": "~/Code/web", "line": line, "updates": 4}]);
    assert_eq!(many["waiting"], waiting);
    assert_eq!(own(&world), [line]);
    let next = tick(&world, "2026-12-20T00:00:00Z");
    assert_eq!(
        (sent(&next).len(), &next["waiting"]),
        (0, &waiting),
        "{next}"
    );
    assert_eq!(launches(&world), 3);
}

/// With no line open, the number is a new one from the first second of the
/// next day by UTC.
#[test]
fn the_days_turn_by_utc_counts_from_none() {
    let world = world(1);
    for (package, now) in [
        ("npm/react", "2026-12-19T23:59:59Z"),
        ("npm/vue", "2026-12-20T00:00:00Z"),
    ] {
        land(&world, package, "1.0.0", None, now);
        assert_eq!(sent(&tick(&world, now)).len(), 1, "{package}");
    }
}

/// A tick that ends between flume's launch and the commit of its send: the
/// next tick finds that place and records it before it judges any update that
/// closed later, whatever its name, so no second place takes its turn
/// (update-limit, "A stop between the launch and its send").
#[test]
fn a_launch_whose_send_was_not_recorded_goes_first() {
    let world = world_of(&a_rule_each(1, &["zod", "astro"]));
    at_the_first_launch(&world, "kill -9 $PPID");
    land(&world, "npm/zod", "4.2.0", None, "2026-12-19T10:00:00Z");
    let stopped = world.millpond(&["tick"], "2026-12-19T10:00:30Z", "");
    assert!(!stopped.status.success());
    assert_eq!(launches(&world), 1);
    assert!(!world.events().iter().any(|name| name == "v1.WindowSent"));
    land(&world, "npm/astro", "6.0.0", None, "2026-12-19T10:01:00Z");
    let next = tick(&world, "2026-12-19T10:01:30Z");
    assert_eq!(sent(&next), ["zod-bumps-20261219T100000Z"]);
    assert_eq!(next["waiting"][0]["updates"], 1, "{next}");
    assert!(next["sent"][0]["found"].is_string(), "{next}");
    assert_eq!(launches(&world), 1);
}

/// A launch whose send the store refuses has started a place, so it counts
/// for the rest of its tick (update-limit, "A send that the store refuses").
#[test]
fn a_launch_whose_send_is_refused_counts_in_its_tick() {
    let world = world_of(&a_rule_each(1, &["astro", "zod"]));
    let stores = world.path("home/state/millpond/stores");
    at_the_first_launch(
        &world,
        &format!("mv '{0}' '{0}.kept'; : > '{0}'", stores.display()),
    );
    for package in ["npm/astro", "npm/zod"] {
        land(&world, package, "1.0.0", None, "2026-12-19T10:00:00Z");
    }
    world.millpond(&["tick"], "2026-12-19T10:00:30Z", "");
    assert_eq!(launches(&world), 1);
    std::fs::remove_file(&stores).unwrap();
    std::fs::rename(stores.with_extension("kept"), &stores).unwrap();
    let next = tick(&world, "2026-12-19T10:01:30Z");
    assert_eq!(sent(&next), ["astro-bumps-20261219T100000Z"]);
    assert_eq!(next["waiting"][0]["updates"], 1, "{next}");
}

/// An update that closes between the listing and the act is in the act. One
/// that an act named, and one that waited, whose rule is gone by the next
/// tick start nothing and stay in the inbox; once the rule is back the first
/// starts, and the day's count decides of the other (update-limit, "A rule
/// removed after the act").
#[test]
fn no_update_is_lost_around_an_act() {
    let world = world_of(&a_rule_each(0, &["react", "vue", "zod"]));
    land(&world, "npm/react", "1.0.0", None, "2026-12-19T10:00:00Z");
    tick(&world, "2026-12-19T10:00:30Z");
    let listed = world.json(&["updates", "--json"], "2026-12-19T10:01:00Z", "");
    assert_eq!(
        listed["repositories"][0]["waiting"][0]["item"],
        "react-bumps-20261219T100000Z"
    );
    land(&world, "npm/vue", "1.0.0", None, "2026-12-19T10:02:00Z");
    tick(&world, "2026-12-19T10:02:30Z");
    let act = taken(&world, "2026-12-19T10:03:00Z");
    let named = ["react-bumps-20261219T100000Z", "vue-bumps-20261219T100200Z"];
    assert_eq!(act["starts"], json!(named));
    land(&world, "npm/zod", "1.0.0", None, "2026-12-19T10:04:00Z");
    world.set_settings(&a_rule_each(0, &["react", "zod"]));
    let without = tick(&world, "2026-12-19T10:04:30Z");
    assert_eq!(sent(&without), [named[0]]);
    assert_eq!(without["waiting"][0]["updates"], 1, "{without}");
    let items = world.json(&["items"], "2026-12-19T10:05:00Z", "");
    let vue = items["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["item"] == named[1])
        .unwrap();
    assert_eq!(vue["state"], "proposed");
    world.set_settings(&a_rule_each(0, &["react", "vue", "zod"]));
    let back = tick(&world, "2026-12-19T10:06:30Z");
    assert_eq!(sent(&back), [named[1]]);
    assert_eq!(back["waiting"][0]["updates"], 1, "{back}");
}
