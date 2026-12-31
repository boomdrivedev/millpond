//! A scratch world for the binary: a host's configuration and folders of
//! its own, the drive `local`'s store among them, a fake flume, a fake
//! sluice and a fake boom, and a clock fixed by `MILLPOND_NOW`. An offer
//! of a member's words, which the cloud writes and millpond never does, is
//! committed to the store by the world itself.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use millpond::events::Event;
use millpond::store::drive::local;
use millpond::store::open::{Accounts, Stores};
use millpond::store::write::Pass;
use serde_json::Value;
use tempfile::TempDir;

pub const HOST: &str = "testhost";

pub struct World {
    pub dir: TempDir,
}

impl World {
    /// A world whose drive `local` holds `settings` as its settings, or
    /// none where `settings` is empty.
    pub fn new(settings: &str) -> World {
        let world = World {
            dir: tempfile::tempdir().unwrap(),
        };
        fs::create_dir_all(world.path("target-repo")).unwrap();
        fs::write(
            world.path("host.toml"),
            format!(
                "host = \"{HOST}\"\nsecrets = \"{}\"\ndeclarations = [\"{}\"]\n",
                world.path("secrets").display(),
                world.path("adapters/adapter.toml").display(),
            ),
        )
        .unwrap();
        // flume, which holds the places it launched, each in
        // `out/flume/places/` as `<repository's folder>@<kind>--<name>` with
        // its brief, its parameters, its entry of `list` and its `status`. It
        // appends the arguments of each launch to `calls`, and of each other
        // act to `asks`. It names a clone where `clones/<owner>/<name>`
        // stands, refuses a launch in a repository that `refuse/` names and
        // one of a place that stands, and fails one `list` where `list.fails`
        // is. Where `end` names a point, it ends its parent, the tick, there
        // once. Where `errs` names a send's number, it makes that place and
        // answers with an error, once.
        world.script(
            "fake/flume",
            r#"#!/bin/sh
out="$FAKE_OUT/flume"
mkdir -p "$out/places"
end_at() {
  if [ -f "$out/end" ] && [ "$(cat "$out/end")" = "$1" ]; then
    rm "$out/end"
    kill -9 "$PPID"
    exit 1
  fi
}
[ "$1" = launch ] || printf '%s\n' "$*" >> "$out/asks"
case "$1" in
  clone)
    folder="$(dirname "$FAKE_OUT")/clones/$2"
    if [ -d "$folder" ]; then folder="\"$folder\""; else folder=null; fi
    printf '{"clone":{"repository":"%s","folder":%s,"fetched":null,"copies":null}}\n' "$2" "$folder"
    exit 0 ;;
  list)
    end_at list
    if [ -f "$out/list.fails" ]; then
      rm "$out/list.fails"
      echo '{"refused":{"refusal":{"reason":"its host did not answer"}}}'
      exit 1
    fi
    places=""
    for place in "$out"/places/*.list; do
      [ -f "$place" ] || continue
      if [ "$2" != --all ] && grep -q tidied "$place"; then continue; fi
      places="$places${places:+,}$(cat "$place")"
    done
    printf '{"list":{"places":[%s]}}\n' "$places"
    exit 0 ;;
  status)
    cat "$2.status"
    exit 0 ;;
esac
printf '%s\n' "$*" >> "$out/calls"
printf '%s\n' "$@" > "$out/args"
while [ $# -gt 0 ]; do
  case "$1" in
    --brief-file) brief="$2" ;;
    --params-file) params="$2" ;;
    --kind) kind="$2" ;;
    --name) name="$2" ;;
    --repository) repository="${2##*/}" ;;
    --mark) mark="$2" ;;
  esac
  shift
done
cp "$brief" "$out/brief"
cp "$params" "$out/params"
place="$out/places/$repository@$kind--$name"
if [ -f "$out/refuse/$repository" ]; then
  echo "$repository takes no place now" >&2
  exit 1
fi
if [ -f "$place.list" ] && ! grep -q tidied "$place.list"; then
  echo "the place $place already stands" >&2
  exit 1
fi
end_at "before ${name##*--}"
cp "$brief" "$place.brief"
cp "$params" "$place.params"
printf '{"place":"%s","name":"%s"}' "$place" "$kind--$name" > "$place.list"
printf '{"status":{"places":[{"place":"%s","mark":"%s"}]}}' "$place" "$mark" > "$place.status"
end_at "after ${name##*--}"
if [ -f "$out/errs" ] && [ "$(cat "$out/errs")" = "${name##*--}" ]; then
  rm "$out/errs"
  echo "its host stopped answering" >&2
  exit 1
fi
echo '{"place":"made"}'
"#,
        );
        // sluice's records, as [`World::sluice_records`] wrote them: each
        // call's arguments appended to `out/sluice/calls`; `overview
        // --json` printing `out/sluice/overview.json`, else no branch; and
        // `status <branch> --all --json` printing that branch's record,
        // else no submission, or failing where the test marked the branch
        // unreadable. Where the folder that it runs in holds records of its
        // own, as [`World::sluice_records_in`] wrote them, it prints those.
        world.script(
            "fake/sluice",
            r#"#!/bin/sh
out="$FAKE_OUT/sluice"
mkdir -p "$out"
printf '%s\n' "$*" >> "$out/calls"
[ -d .fake-sluice ] && out=.fake-sluice
case "$1" in
  overview)
    if [ -f "$out/overview.json" ]; then cat "$out/overview.json"
    else echo '{"schema":"sluice/overview@1","branches":[]}'; fi ;;
  status)
    if [ -f "$out/status/$2.unreadable" ]; then echo "$2's state could not be read" >&2; exit 1
    elif [ -f "$out/status/$2.json" ]; then cat "$out/status/$2.json"
    else echo '{"submissions":[]}'; fi ;;
  *) echo "fake sluice: no $1" >&2; exit 2 ;;
esac
"#,
        );
        // Boom: each call's arguments appended to `out/boom.args`. Its
        // sends are `fake/boom.json` where a test wrote it, else no send
        // after the position asked. It keeps each intent it was proposed
        // as a folder of `out/boom`, its state, its subject and its brief,
        // and answers `intents` from them, failing or answering from
        // stopped tables where the test asked for it. It refuses to be
        // proposed an intent the test marked refused.
        world.script(
            "fake/boom",
            r#"#!/bin/sh
kept="$FAKE_OUT/boom"
mkdir -p "$kept"
printf '%s\n' "$*" >> "$FAKE_OUT/boom.args"
[ "$1" = --drive ] && shift 2
case "$1" in
  sends)
    after="$3"
    answer="$(dirname "$0")/boom.json"
    if [ -f "$answer" ]; then
      cat "$answer"
    else
      printf '{"format": "boom-sends/1", "after": %s, "head": %s, "sends": []}\n' "$after" "$after"
    fi ;;
  intents)
    stopped=null
    case "$(cat "$FAKE_OUT/boom.intents" 2>/dev/null)" in
      fails) echo 'boom: the fake fails' >&2; exit 1 ;;
      stops) stopped='{"event": "v9.Later"}' ;;
    esac
    listed=
    for state in "$kept"/*/state; do
      [ -f "$state" ] || continue
      name="$(basename "$(dirname "$state")")"
      listed="$listed${listed:+, }{\"name\": \"$name\", \"state\": \"$(cat "$state")\", \"words\": null, \"claims\": []}"
    done
    printf '{"format": "boom-intents/1", "store": "fake", "stopped": %s, "intents": [%s]}\n' "$stopped" "$listed" ;;
  intent)
    shift 2
    while [ $# -gt 0 ]; do
      case "$1" in
        --body) body="$2"; shift 2 ;;
        --provenance) shift 2 ;;
        --json) shift ;;
        --) shift; break ;;
        *) echo "boom: the fake knows no $1" >&2; exit 2 ;;
      esac
    done
    if [ -f "$FAKE_OUT/boom.refuses/$1" ]; then echo 'boom: the fake refuses it' >&2; exit 1; fi
    mkdir -p "$kept/$1"
    printf proposed > "$kept/$1/state"
    printf '%s' "$2" > "$kept/$1/subject"
    cp "$body" "$kept/$1/brief"
    printf '{"name": "%s"}\n' "$1" ;;
  *) echo "boom: the fake knows no $1" >&2; exit 2 ;;
esac
"#,
        );
        if !settings.is_empty() {
            world.set_settings(settings);
        }
        world
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    /// Records `settings` as the drive `local`'s, through
    /// `millpond settings --set`.
    pub fn set_settings(&self, settings: &str) {
        let file = self.path("settings.toml");
        fs::write(&file, settings).unwrap();
        self.json(
            &["settings", "--set", file.to_str().unwrap()],
            "2026-11-19T09:00:00Z",
            "",
        );
    }

    /// Writes the account `account`'s `host.toml`, attaching the host to
    /// the cloud at an origin that refuses every connection for `drives`,
    /// each an id with its name where it has one, and each listing
    /// millpond's store.
    pub fn attach(&self, account: &str, drives: &[(&str, Option<&str>)]) {
        let folder = self.path("home/config/flume/accounts").join(account);
        fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|(id, name)| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: name.map(str::to_string),
                    stores: vec!["millpond".into()],
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(weir_attach::HOST_TOML), &attachment).unwrap();
    }

    /// Writes the host's own `host.toml`, listing `drives`, each an id with
    /// its name where it has one. No account syncs them.
    pub fn own(&self, drives: &[(&str, Option<&str>)]) {
        let folder = self.path("home/config/flume");
        fs::create_dir_all(&folder).unwrap();
        let mut text = format!("format = \"{}\"\n", weir_attach::OWN_FORMAT);
        for (id, name) in drives {
            text.push_str(&format!("\n[[drives]]\nid = \"{id}\"\n"));
            if let Some(name) = name {
                text.push_str(&format!("name = \"{name}\"\n"));
            }
        }
        fs::write(folder.join(weir_attach::HOST_TOML), text).unwrap();
    }

    /// Writes the host's own `host.toml`, listing the drive `local` with
    /// `repositories` registered to it.
    pub fn registers(&self, repositories: &[&str]) {
        let folder = self.path("home/config/flume");
        fs::create_dir_all(&folder).unwrap();
        let text = format!(
            "format = \"{}\"\n\n[[drives]]\nid = \"local\"\nrepositories = {repositories:?}\n",
            weir_attach::OWN_FORMAT
        );
        fs::write(folder.join(weir_attach::HOST_TOML), text).unwrap();
    }

    /// Each folder and file under `rel`, by its path from there: a file
    /// with its bytes, and a folder with none. Empty where nothing is at
    /// `rel`.
    pub fn tree(&self, rel: &str) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let root = self.path(rel);
        let mut found = BTreeMap::new();
        let mut folders = vec![root.clone()];
        while let Some(folder) = folders.pop() {
            if !folder.exists() {
                continue;
            }
            for entry in fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(&root).unwrap().to_path_buf();
                if path.is_dir() {
                    found.insert(name, None);
                    folders.push(path);
                } else {
                    found.insert(name, Some(fs::read(&path).unwrap()));
                }
            }
        }
        found
    }

    pub fn script(&self, rel: &str, text: &str) -> PathBuf {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// The binary run in this world at `now`, `input` on its standard input.
    pub fn millpond(&self, args: &[&str], now: &str, input: &str) -> Output {
        self.millpond_with(args, now, input, &[])
    }

    /// The binary run in this world as [`World::millpond`] runs it, each
    /// of `envs` set to its value, or taken from its environment where it
    /// names none.
    pub fn millpond_with(
        &self,
        args: &[&str],
        now: &str,
        input: &str,
        envs: &[(&str, Option<&str>)],
    ) -> Output {
        let mut child = self.command(args, now, envs).spawn().unwrap();
        {
            use std::io::Write;
            let mut stdin = child.stdin.take().unwrap();
            stdin.write_all(input.as_bytes()).unwrap();
        }
        child.wait_with_output().unwrap()
    }

    /// The command that runs the binary in this world, its input and its
    /// output piped.
    pub fn command(&self, args: &[&str], now: &str, envs: &[(&str, Option<&str>)]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_millpond"));
        command.args(args);
        self.placed(command, now, envs)
    }

    /// `command` with this world's folders, fakes and clock as its
    /// environment, its input and its output piped.
    pub fn placed(
        &self,
        mut command: Command,
        now: &str,
        envs: &[(&str, Option<&str>)],
    ) -> Command {
        command
            .env("MILLPOND_CONFIG", self.path("host.toml"))
            .env("MILLPOND_NOW", now)
            .env("MILLPOND_FLUME", self.path("fake/flume"))
            .env("MILLPOND_SLUICE", self.path("fake/sluice"))
            .env("MILLPOND_BOOM", self.path("fake/boom"))
            .env("FAKE_OUT", self.path("out"))
            .env("TZ", "UTC")
            .env_remove("MILLPOND_DRIVE")
            .env("HOME", self.path("home"))
            .env("XDG_CONFIG_HOME", self.path("home/config"))
            .env("XDG_DATA_HOME", self.path("home/data"))
            .env("XDG_STATE_HOME", self.path("home/state"))
            .env("XDG_CACHE_HOME", self.path("home/cache"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in envs {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        command
    }

    /// The JSON the binary printed last, the run expected to succeed.
    pub fn json(&self, args: &[&str], now: &str, input: &str) -> Value {
        self.json_with(args, now, input, &[])
    }

    /// The JSON the binary printed last, run as [`World::millpond_with`]
    /// runs it and expected to succeed.
    pub fn json_with(
        &self,
        args: &[&str],
        now: &str,
        input: &str,
        envs: &[(&str, Option<&str>)],
    ) -> Value {
        let output = self.millpond_with(args, now, input, envs);
        assert!(
            output.status.success(),
            "millpond {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let last = stdout.lines().last().unwrap_or_default();
        serde_json::from_str(last).unwrap_or_else(|error| panic!("{error}: {stdout}"))
    }

    /// Writes sluice's records for the fake sluice: the overview naming
    /// each branch, in order, and each branch's submissions as `sluice
    /// status <branch> --all --json` gives them. Each write moves every
    /// branch's version, as a write of sluice's moves the branch's.
    pub fn sluice_records(&self, branches: &[(&str, Value)]) {
        self.write_sluice_records(self.path("out/sluice"), branches);
    }

    /// Writes sluice's records as [`World::sluice_records`] does, for the
    /// repository in the folder `rel` alone.
    pub fn sluice_records_in(&self, rel: &str, branches: &[(&str, Value)]) {
        self.write_sluice_records(self.path(rel).join(".fake-sluice"), branches);
    }

    fn write_sluice_records(&self, out: PathBuf, branches: &[(&str, Value)]) {
        fs::create_dir_all(&out).unwrap();
        let before = fs::read_to_string(out.join("version")).unwrap_or_default();
        let version = before.parse::<u64>().unwrap_or_default() + 1;
        fs::write(out.join("version"), version.to_string()).unwrap();
        let listed: Vec<Value> = branches
            .iter()
            .map(|(branch, _)| serde_json::json!({"branch": branch, "version": version}))
            .collect();
        fs::write(
            out.join("overview.json"),
            serde_json::json!({"schema": "sluice/overview@1", "branches": listed}).to_string(),
        )
        .unwrap();
        for (branch, submissions) in branches {
            let file = out.join("status").join(format!("{branch}.json"));
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(
                file,
                serde_json::json!({"branch": branch, "submissions": submissions}).to_string(),
            )
            .unwrap();
        }
    }

    /// Marks `branch` one whose record the fake sluice cannot read.
    pub fn sluice_unreadable(&self, branch: &str) {
        let file = self
            .path("out/sluice/status")
            .join(format!("{branch}.unreadable"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
    }

    /// Makes the host's clone of `address`, which the fake flume names.
    pub fn clone_of(&self, address: &str) {
        fs::create_dir_all(self.path("clones").join(address)).unwrap();
    }

    /// Writes `text` to the file `rel` of the fake flume's folder.
    fn tell_flume(&self, rel: &str, text: &str) {
        let file = self.path("out/flume").join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// Whether the fake flume refuses each launch in `address`.
    pub fn flume_refuses(&self, address: &str, refuses: bool) {
        let rel = format!("refuse/{}", address.rsplit('/').next().unwrap());
        if refuses {
            self.tell_flume(&rel, "");
        } else {
            fs::remove_file(self.path("out/flume").join(rel)).unwrap();
        }
    }

    /// Has the fake flume fail its next `list`.
    pub fn flume_fails_to_list(&self) {
        self.tell_flume("list.fails", "");
    }

    /// Has the fake flume end the tick that runs it, once, at `point`:
    /// `list`, or `before <n>` or `after <n>`, where it makes the place of
    /// the send n.
    pub fn flume_ends_the_tick(&self, point: &str) {
        self.tell_flume("end", point);
    }

    /// Has the fake flume make the next place of the send `n` and answer its
    /// launch with an error, once.
    pub fn flume_makes_and_errs(&self, n: i64) {
        self.tell_flume("errs", &n.to_string());
    }

    /// Gives the fake flume a place that no launch of this world made: in
    /// the repository's folder `folder`, `<kind>--<name>` its name.
    pub fn flume_holds(&self, folder: &str, name: &str, mark: &str) {
        let place = self.path(&format!("out/flume/places/{folder}@{name}"));
        let id = format!("places/{folder}@{name}");
        self.tell_flume(
            &format!("{id}.list"),
            &serde_json::json!({"place": place, "name": name}).to_string(),
        );
        self.tell_flume(
            &format!("{id}.status"),
            &serde_json::json!({"status": {"places": [{"place": place, "mark": mark}]}})
                .to_string(),
        );
    }

    /// Tidies the place `id` of the fake flume, which then lists it with
    /// `--all` alone and takes a launch of its name again.
    pub fn flume_tidies(&self, id: &str) {
        let file = self.path(&format!("out/flume/places/{id}.list"));
        let mut listed: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        listed["kept"] = "tidied".into();
        fs::write(file, listed.to_string()).unwrap();
    }

    /// Each place that the fake flume holds, by name, as
    /// `<repository's folder>@<kind>--<name>`.
    pub fn flume_places(&self) -> Vec<String> {
        let mut places: Vec<String> = self
            .tree("out/flume/places")
            .into_keys()
            .filter_map(|file| Some(file.to_str()?.strip_suffix(".list")?.to_string()))
            .collect();
        places.sort();
        places
    }

    pub fn out(&self, rel: &str) -> Option<String> {
        fs::read_to_string(self.path("out").join(rel)).ok()
    }

    /// What `act` answers of this world's stores, opened on a runtime of
    /// their own.
    fn with_stores<T>(&self, act: impl FnOnce(&Stores) -> T) -> T {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let state = self.path("home/state/millpond");
        let stores = Stores::at(
            &state,
            Accounts::at(&self.path("home/config/flume"), &state),
            runtime.handle().clone(),
        );
        act(&stores)
    }

    /// The text of the file at `path` of the drive `local`'s inbox, as
    /// the store lays it.
    pub fn file_in_store(&self, path: &str) -> Option<String> {
        self.with_stores(|stores| {
            let read = stores.read(&local()).unwrap();
            read.inbox.files().get(path).cloned()
        })
    }

    /// Commits one `v1.CaptureOffered` of `args` to the drive `local`'s
    /// store, as the cloud writes it for the member: a store with no
    /// principal checks no maker.
    pub fn offer(&self, args: Value) {
        self.with_stores(|stores| {
            let held = stores.hold(&local()).unwrap();
            held.commit(Event::read("v1.CaptureOffered", args).unwrap())
                .unwrap();
            held.shut();
        });
    }

    /// Writes the batch `pass` to the drive `local`'s store at `at`, as
    /// millpond's own write forms it on this host.
    pub fn pass(&self, pass: Pass, at: &str) {
        self.pass_from(HOST, pass, at);
    }

    /// Writes the batch `pass` as [`World::pass`] does, as the host `host`.
    pub fn pass_from(&self, host: &str, pass: Pass, at: &str) {
        self.with_stores(|stores| {
            let held = stores.hold(&local()).unwrap();
            held.write(host, at, |head| {
                let formed = pass
                    .clone()
                    .form(&head.inbox, at)
                    .map_err(|refused| refused.to_string())?;
                Ok((Some(formed), ()))
            })
            .unwrap();
            held.shut();
        });
    }

    /// Has the fake boom hold the intent `name` in `state`.
    pub fn boom_holds(&self, name: &str, state: &str) {
        let kept = self.path("out/boom").join(name);
        fs::create_dir_all(&kept).unwrap();
        fs::write(kept.join("state"), state).unwrap();
    }

    /// Has the fake boom refuse to be proposed the intent `name`, or take
    /// it again.
    pub fn boom_refuses(&self, name: &str, refuses: bool) {
        let marks = self.path("out/boom.refuses");
        fs::create_dir_all(&marks).unwrap();
        if refuses {
            fs::write(marks.join(name), "").unwrap();
        } else {
            fs::remove_file(marks.join(name)).unwrap();
        }
    }

    /// How the fake boom answers its intents: `fails`, `stops`, which is
    /// from stopped tables, or, where `how` is empty, whole.
    pub fn boom_answers_intents(&self, how: &str) {
        fs::create_dir_all(self.path("out")).unwrap();
        fs::write(self.path("out/boom.intents"), how).unwrap();
    }

    /// Each event of the drive `local`'s store, in the store's order, by
    /// its name, with its arguments.
    pub fn acts(&self) -> Vec<(String, Value)> {
        self.with_stores(|stores| {
            let held = stores.hold(&local()).unwrap();
            let acts = held.acts().unwrap();
            held.shut();
            acts.into_iter()
                .map(|(_, name, args)| (name, args))
                .collect()
        })
    }

    /// Makes the drive `local`'s store again of `acts`, in that order, as a
    /// host's copy is laid again once another host's events come to stand
    /// among its own.
    pub fn lay_again(&self, acts: &[(String, Value)]) {
        fs::remove_dir_all(self.path("home/state/millpond")).unwrap();
        self.with_stores(|stores| {
            let held = stores.hold(&local()).unwrap();
            for (name, args) in acts {
                held.commit(Event::read(name, args.clone()).unwrap())
                    .unwrap();
            }
            held.shut();
        });
    }

    /// The names of the drive `local`'s events, in the store's order.
    pub fn events(&self) -> Vec<String> {
        self.with_stores(|stores| {
            let held = stores.hold(&local()).unwrap();
            let acts = held.acts().unwrap();
            held.shut();
            acts.into_iter().map(|(_, name, _)| name).collect()
        })
    }
}

/// A capture of a release as headwater offers one: its key from its
/// Package URL, its notes as raw material and its own excerpt, and its
/// facts.
pub fn release_line(name: &str, version: &str, pin: &str, event_at: &str) -> String {
    let key = format!("release/github/boomdrivedev/{name}/{version}");
    serde_json::json!({"capture": {
        "key": key,
        "source": "release",
        "event_at": event_at,
        "title": format!("{name} {version}"),
        "url": format!("https://github.com/boomdrivedev/{name}/releases/tag/v{version}"),
        "raw": [format!("{key}/notes.md")],
        "excerpt": {
            "text": format!("## {name} v{version}\n\n- what changed\n"),
            "kind": "ask",
            "asserted_by": format!("boomdrivedev/{name}"),
            "assertion": format!("{name} {version} is released; the repository pins {pin}."),
            "subjects": ["release", name],
            "argues_with": ["flake.lock"],
            "position": "release notes",
        },
        "facts": {
            "identity": format!("pkg:github/boomdrivedev/{name}"),
            "pin": pin,
            "version": version,
            "level": "minor",
        },
    }})
    .to_string()
}

/// Writes the notes the line names under `raw`.
pub fn write_notes(raw: &Path, name: &str, version: &str) {
    let path = raw.join(format!(
        "release/github/boomdrivedev/{name}/{version}/notes.md"
    ));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("## {name} v{version}\n\n- what changed\n")).unwrap();
}

/// The settings of the family's rule: a release of the family's own tools
/// launches `kind` in `repository` at normal priority over a ten-minute
/// window.
pub fn family_settings(kind: &str, repository: &Path) -> String {
    format!(
        r#"[policy]
host = "{HOST}"

[priorities]
low = 10
normal = 20
elevated = 30
high = 40
urgent = 50

[[rules]]
name = "family"
match = {{ identity = {{ contains = "pkg:github/boomdrivedev/" }} }}
kind = "{kind}"
repository = "{}"
priority = "normal"
window = "*/10 * * * *"
"#,
        repository.display()
    )
}
