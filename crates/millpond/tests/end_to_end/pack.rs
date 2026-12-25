//! millpond held to weir's conformance pack at weir's `d9d6029` as a host,
//! whose captures' records are `weir-capture/2`: each host case of the
//! pack run against the binary through the pack's seam,
//! `millpond land --drive local --limit <bytes>` and the step's flags, in
//! a state folder of its own, its starting captures committed first
//! through the crate's store, each one `v5.CaptureTaken` with no join, no
//! wait and no answer; its printed report, and the inbox read from the
//! store, compared by weir-pack.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use millpond::events::{v5, Event};
use millpond::store::drive::local;
use millpond::store::open::{Accounts, Stores};
use time::OffsetDateTime;
use weir_pack::{
    compare_report, compare_tip, read_host_case, Case, HostCase, Invocation, Machine, Pack, Shape,
};
use weir_signals::{InboxAt, Place};

const HOST: &str = "packhost";

/// The stores of the case's scratch folder `scratch`, as the binary run
/// there opens them, on `runtime`.
fn stores(scratch: &Path, runtime: &tokio::runtime::Runtime) -> Stores {
    Stores::at(
        &scratch.join("state/millpond"),
        Accounts::at(
            &scratch.join("config/flume"),
            &scratch.join("state/millpond"),
        ),
        runtime.handle().clone(),
    )
}

/// Commits the case's starting captures to the drive `local`'s store, each
/// capture and its signals one `v5.CaptureTaken` of the host that took it,
/// with no join, no wait and no answer.
fn seed(stores: &Stores, start: &BTreeMap<String, Vec<u8>>) {
    if start.is_empty() {
        return;
    }
    let files: BTreeMap<String, String> = start
        .iter()
        .map(|(path, bytes)| (path.clone(), String::from_utf8(bytes.clone()).unwrap()))
        .collect();
    let inbox = InboxAt::read(&files).unwrap();
    let held = stores.hold(&local()).unwrap();
    for key in inbox.keys() {
        let capture = inbox.capture(key).unwrap();
        let records = [Place::Capture(key.clone()), Place::Signals(key.clone())]
            .iter()
            .filter_map(|place| {
                let text = files.get(&place.path())?;
                Some(v5::RecordsItem {
                    place: place.path(),
                    text: text.clone(),
                })
            })
            .collect();
        let event = Event::V5CaptureTaken(v5::CaptureTaken {
            adapter: None,
            answers: None,
            at: v5::At(capture.taken_at.clone()),
            host: v5::Host(capture.machine.clone()),
            join: None,
            key: v5::Key(key.to_string()),
            records: v5::Records(records),
            wait: None,
        });
        held.commit(event).unwrap();
    }
    let laid = held.read().unwrap();
    assert_eq!(
        laid.inbox.files(),
        &files,
        "the start is not what the store lays"
    );
    held.shut();
}

fn declaration(scratch: &Path, name: &str, script: &Path) -> PathBuf {
    fs::write(scratch.join("config.schema.json"), "{}\n").unwrap();
    let path = scratch.join("adapter.toml");
    fs::write(
        &path,
        format!(
            "[adapter.{name:?}]\ncommand = [{:?}]\nconfig = \"config.schema.json\"\nsecrets = []\n",
            script.to_string_lossy()
        ),
    )
    .unwrap();
    path
}

fn read_place(path: &str) -> Result<Vec<Vec<u8>>, String> {
    fn walk(path: &Path, found: &mut Vec<Vec<u8>>) -> io::Result<()> {
        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                walk(&entry?.path(), found)?;
            }
        } else {
            found.push(fs::read(path)?);
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(Path::new(path), &mut found).map_err(|error| error.to_string())?;
    Ok(found)
}

fn run_step(case: &HostCase, invocation: &Invocation, case_dir: &Path, scratch: &Path) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_millpond"));
    command
        .args([
            "land",
            "--drive",
            "local",
            "--limit",
            &case.limit.to_string(),
        ])
        .env("MILLPOND_CONFIG", scratch.join("host.toml"))
        .env_remove("MILLPOND_DRIVE")
        .env("HOME", scratch.join("home"))
        .env("XDG_CONFIG_HOME", scratch.join("config"))
        .env("XDG_DATA_HOME", scratch.join("data"))
        .env("XDG_STATE_HOME", scratch.join("state"))
        .env("XDG_CACHE_HOME", scratch.join("cache"));
    let input = match invocation {
        Invocation::Intake { lines, raw } => {
            if let Some(raw) = raw {
                command.arg("--raw-dir").arg(case_dir.join(raw));
            }
            Some(case_dir.join(lines))
        }
        Invocation::Run { adapter, .. } => {
            let declared = declaration(scratch, &case.name, &case_dir.join(adapter));
            command.arg("--run").arg(declared);
            None
        }
        Invocation::Import { lines } => {
            command.arg("--import");
            Some(case_dir.join(lines))
        }
    };
    command.stdin(match input {
        Some(path) => Stdio::from(File::open(path).unwrap()),
        None => Stdio::null(),
    });
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            format!(
                "no report: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )
        })
}

fn run_case(case: &HostCase) -> Vec<String> {
    let scratch = tempfile::tempdir().unwrap();
    fs::write(
        scratch.path().join("host.toml"),
        format!("host = \"{HOST}\"\n"),
    )
    .unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let stores = stores(scratch.path(), &runtime);
    seed(&stores, &case.start);
    let case_dir = scratch.path().join("case");
    Case {
        shape: Shape::Host,
        name: case.name.clone(),
        files: case.files.clone(),
    }
    .write_to(&case_dir)
    .unwrap();
    let mut said = Vec::new();
    let began = OffsetDateTime::now_utc();
    for (n, step) in (1..).zip(&case.steps) {
        let printed = run_step(case, &step.invocation, &case_dir, scratch.path());
        said.extend(
            compare_report(&step.expected, &printed)
                .into_iter()
                .map(|difference| format!("step {n}: {difference}")),
        );
    }
    let ended = OffsetDateTime::now_utc();
    let read = stores.read(&local()).unwrap();
    let tip: BTreeMap<String, Vec<u8>> = read
        .inbox
        .files()
        .iter()
        .map(|(path, text)| (path.clone(), text.clone().into_bytes()))
        .collect();
    said.extend(compare_tip(
        case,
        &tip,
        &Machine {
            hostname: HOST,
            began,
            ended,
            read: &read_place,
        },
    ));
    said
}

#[test]
fn millpond_passes_every_host_case_of_the_pack() {
    let pack = Pack::embedded();
    let cases = pack.cases(Shape::Host);
    assert!(!cases.is_empty());
    let failures: Vec<String> = cases
        .iter()
        .flat_map(|case| {
            let host_case = read_host_case(case).unwrap();
            run_case(&host_case)
                .into_iter()
                .map(move |difference| format!("{}: {difference}", case.name))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
