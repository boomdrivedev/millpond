# Design

## Context

See proposal.md for the motivation. `Settings::read` (`crates/millpond/src/settings/mod.rs:115`) reads the settings' own keys and hands the whole text to weir's `Policy::read` (`:206`), so a rule's condition is weir's to read already. `lock_stale` is read here, as a TOML integer of seconds (`:141`).

Two plans of weir come first, both for its bolt `every-tool-reads-a-condition-and-a-time-in-one-form`, and both were read whole:

- `each-condition-is-written-under-match` (`4eb0c759`): `Policy::read` reads `match` alone and refuses `when`, `fact`, `is` and `in` with the words to write.
- `weir-reads-a-length-of-time-for-every-tool` (`7ee36d4c`): the crate `weir-duration`, with `parse_duration` and `DurationOptions`.

Neither is built. millpond pins every weir crate at `d9d6029e`, and weir's main stood at `3577fc4c`, about 180 commits later.

Claims this design relies on:

- `every-condition-is-a-match-in-one-form@ec5a9547e673` and `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628`.
- `millponds-settings-are-the-newest-settingsset-of-its-store@2bd17dea6729`: a refused policy is recorded, and settings refused whole are not.
- `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a`: the refusal of a renamed key names the new one.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: no code reads an old form.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: millpond keeps no reader of its own for either form.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: the table `settings/wrong/`.

## Goals / Non-Goals

**Goals:**

- Each refusal can be acted on without a reference page.
- The pin of weir moves with no new behaviour but the readers and what weir's own words say.

**Non-Goals:**

- A translation of recorded settings, or a reading of an older `SettingsSet` where the newest is refused.
- Help for a misspelled top-level key of the settings beyond what stands. weir's help for a rule's keys comes with its reader.
- The key `refused` inside answers that succeed: `settings/mod.rs:286` and `:316`, `status.rs:85` and `:89`, and `tick.rs:53`. It says that the drive's policy or settings are refused, and the command that says so did not fail. It is not the `error` of `every-tool-prints-an-error-in-one-json-form@964c1dff6018`, and it stays as it is.
- The signature of a save. The accepted decision asks an owner for a touch at each save, and `record` (`settings/mod.rs:327`) takes none today. `v1.SettingsSet` is closed and has no field for one, so that waits on the cloud's schema.

## Decisions

### 1. The pin of weir moves once, and is a step of its own

Every weir crate in `Cargo.toml:20-38` moves to one revision of weir's main that holds both plans, and `weir-duration` joins them. All move together, since `weir-capture` hands `weir-policy`'s types on. LiveStore's crates (`:44-46`, `fc59ceea`) move to the revision that weir names there, `edeedc8a` at `3577fc4c`.

The breaking commits of weir between the two revisions that reach millpond:

| weir | What it asks of millpond |
|---|---|
| `b946f57c`, `4f7c2766` | `src/events/` is written again. `Spoken` holds the events' names in place of versions, so `store::SPOKEN` (`store/mod.rs:29`) becomes `SPEAKS`, each event of versions 1 and 5 by its type's `NAME`. A refused commit says that the event's name is none that the cloud speaks |
| `01d7ebdf`, `7837af73`, `3fc88bc6`, `cac9dbb6`, `1ec544c4` | The host's key is read through its caller's child call, which `HostCredentials` and `Accounts` follow (`store/open.rs:86-134`), and so does the test's `NoKey` (`store/write.rs:310-330`) |
| `961eaabe`, `cd29595e` | `Declaration::invocation` takes a third argument, the number of a trigger's event. millpond gives `None` (`run.rs:151-153`), and takes `CAPTURE_TRIGGER` out of the environment of the adapter that it starts, as weir's contract asks of a run with no number |
| `f335e3ec` | The report is `weir-report/2`, which lists what a run did not take |
| `730a8f64` | The host's calls go to `/host/v4/`. The cloud's main holds versions 1 to 7 of those calls |

The specs of `drive-store`, `note-intake`, `intake` and `adapter-runs` change for this alone.

Two other planned changes of millpond carry the same step: `a-line-of-news-runs-each-source-that-waits-for-it` (task 1.1) and `millpond-host-runs-each-source-when-news-of-it-comes` (task 1.1). Whichever is built first does it. If the pin of the bolt has moved already:

- To a revision with both readers: task 1.1 adds `weir-duration` alone, and tasks 1.3 and 1.4 are checks.
- To an earlier one: the pin moves on from there, and only what is new is followed.
- In both cases, the deltas of `drive-store`, `note-intake`, `intake` and `adapter-runs` that the specs hold already are taken out of this change. The first of the two plans renames the requirement of `drive-store` that this one changes, so that delta would not archive.

Not taken: move `weir-policy` alone, which puts two copies of its types in one build. Not taken: a pin of the bolt's branch in weir, since a revision that main does not hold can go away.

### 2. `lock_stale` is read by weir's reader

```rust
const LOCK_STALE_FORM: DurationOptions =
    DurationOptions::new().min(Duration::from_secs(1)).suggest_seconds();
```

A text goes to `parse_duration` with it. An integer hands over its digits, and the refusal ends `, in quotes`. Any other value has a refusal of millpond's own. The least time is one second, since a number above nought was asked for before: with `0s` each run would break the lock of another that runs. There is no greatest time, as today.

| Written | Refusal |
|---|---|
| `lock_stale = 3600` | `` the settings: `lock_stale`: `3600` has no unit: write `3600s`, in quotes `` |
| `lock_stale = "1h30m"` | `` the settings: `lock_stale`: `1h30m` has more than one part: write `90m` `` |
| `lock_stale = "0s"` | `` the settings: `lock_stale`: `0s` is under the least time, `1s`: write `1s` or more `` |
| `lock_stale = true` | `` the settings: `lock_stale` is not a length of time: write a whole number and one unit in quotes, such as `"1h"` `` |

All but the last are weir's words after millpond's `` the settings: `lock_stale`:  ``. `Settings::lock_stale` stays a `Duration`, and `LOCK_STALE` stays one hour, so `run.rs:89` and `main.rs:197` do not change.

The accepted rule names `lock_stale = 3600` as what breaks it, and no rule renames the key. Not taken: `lock_stale_after`, which the first reading of the formats offered.

It is the only length of time among millpond's own keys. `limit` counts bytes, `schedule` and `window` are cron lines, and the host's `config.toml` (`host/mod.rs:18-29`) holds none. `[adapters.<name>.config]` is the adapter's own, which its schema checks.

### 3. The answer says seconds in the field's name

`summary` (`settings/mod.rs:291`) gives `lock_stale_seconds`, by the accepted rule's line on JSON. It gives no `lock_stale` beside it. No program of ours reads the field: a search for `lock_stale` in every repository of ours found it in millpond alone.

Not taken: the text `"1h"` in the answer. The text as recorded is in `recorded.text` already.

### 4. A rule's condition needs no code here

`FIELDS` keeps `rules`, and weir's refusal comes through `keeper` (`:206`) as today, after `the policy is refused: `. millpond adds no check for `when`, so the two tools that read a rule say the same thing. A refused policy is recorded and runs no rule, as the accepted decision says. The one line that a person sees:

`` the policy is refused: `rules[0].when` is not a key of a rule: write the condition under `match`, such as `match = { level = "patch" }` ``

The table `settings/wrong/` gets one case, a rule of the old form, which proves that weir's words arrive whole. weir's own tests hold the rest.

### 5. A drive whose settings are in an old form

Nothing translates them and nothing falls back. What the drive sees, and does:

- **`lock_stale` as a number.** The settings are refused whole. `millpond tick`, `run` and `land` fail and name the field and the form to write. No adapter runs. Offers and sends wait in their stores, and no capture is lost.
- **A rule under `when`.** The policy alone is refused. Captures land, adapters run, and signals stay unmoved, which `millpond status` says.
- **The way out, for both.** An owner runs `millpond settings --drive <id> --json`, copies `recorded.text` into a file, changes the lines that the refusal names, and runs `millpond settings --drive <id> --set <file>`. `record` reads the new text alone, so refused settings never stop a save. A signal that landed while the policy was refused stays unmoved for curation: no rule goes back over it.

What was found on 2026-12-24:

| Where | Found |
|---|---|
| `deneb` | Two stores, `millpond_local` and the store of the drive `boomdrive`. Each event log holds no event, so no `SettingsSet` |
| `swancloud-srv` | No millpond, and no state folder of it in the login's home |
| `mac-studio` and `MacBook-Pro` | **Not read.** Their login needs a person's approval in the key agent |
| staging | **Its live stores were not read.** Its test drives are made from boomdrive-cloud's `workers/control-plane/test-drives/`. One of the six files records settings, `busy.json:1431`, whose text is `limit = 4096`, which is right in the new form |
| production | **Not read.** A synced drive's store there can hold a save that no local copy above shows |

So whoever switches the computers reads what was not read here, before the set reaches a computer: on each computer attached to production, and on one attached to staging, `millpond settings --drive <id> --json` for each drive that its `host.toml` files list, once `millpond status` shows the copy caught up. Where one answers a recorded text in an old form, its owner saves it again as the new millpond arrives, never before it: the old millpond refuses the new form.

## Who writes and who reads the form

Read at each repository's `origin/main` on 2026-12-24.

| Repository | What | Reads or writes | Lines that change with it |
|---|---|---|---|
| millpond (`4ee73b8`) | the reader of the settings | reads | `settings/mod.rs:31`, `:141-149`, `:266-269` and `:291`, under `crates/millpond/src/` |
| millpond | rules in tests | writes | under `crates/millpond/src/`: `items.rs:254`, `notes.rs:696`, `offers.rs:451`, `take.rs:256-259`, `store/fixture.rs:39`, `settings/mod.rs:424`, `settings/wrong/a-refused-policy.toml:3`, `settings/wrong/settings-that-read.toml:13`, `settings/wrong/a-lock-stale-of-no-seconds.toml:1`; under `crates/millpond/tests/end_to_end/`: `common.rs:433`, `flow.rs:171`, `offers.rs:474` |
| millpond | the README and the site, which show settings with neither form | writes | `README.md:68-76`, `site/src/content/docs/how-it-works.mdx:93-108`, and `:172` for weir's new words |
| weir (`3577fc4c`) | `weir-policy`, `weir-duration` | reads | its two plans |
| headwater (`53b67217`) | the plugin's rules, which a person copies into a drive's settings | writes, and a test reads them | `plugins/boomdrive/rules.toml:12`, `:33`, `:53`, `:67`, `:82`; `plugins/boomdrive/tests/rules.rs:83`; `site/src/content/docs/how-it-fits.mdx:177` and `:187`; `Cargo.toml:56`. Its own change, `headwaters-rules-take-match-and-a-unit-for-each-time` |
| boomdrive-cloud | an example of the settings, kept as text that the cloud never reads | writes | `packages/store-tables/src/millpond-examples.ts:94` |
| boomdrive-cloud | the test drive `busy.json` and the example of `v1.SettingsSet` | writes | none: each text is `limit = 4096` |
| boomdrive (`ae5227a35`) | the set's pins | neither | `flake.nix:347-358`, the tag and its comment; `flake.lock:138-158`; `nix/packages/millpond-git-crates.nix:11-17`, both revisions and hashes, and in its list a line for each new weir crate that millpond's `Cargo.lock` names, `weir-duration-0.0.0` among them |
| boomdrive | the Nix module `nix/modules/millpond.nix` | writes the host's `config.toml`, never the settings | none |
| blueprints | the older statement of weir | shows the old form | `design/weir/requirements.md:1579`, `:1584` and `:1592`. millpond's statement gives `lock_stale` no form. Boom wins over both |

flume reads a launch's priority and parameters, never the settings. sluice, timber, rollway, boom and crew read none of it, and no action or other plugin holds one.

## The order

1. **weir's main** holds both readers. A Rust tool needs no more published than that. Nothing that runs changes.
2. **millpond**, this change: the pin, its own rules and its reader, in one landing. timber then names its version. Nothing that runs changes until the set takes it.
3. **headwater**, its own change. Its new rules read only under a millpond of step 2.
4. **The stores that were not read** are read (decision 5).
5. **boomdrive's set** takes both versions in one change. A computer never then holds new rules beside a millpond that refuses them.
6. **Each owner whose drive holds an old form** saves its settings again, as that set reaches the drive's computers. Computers of one drive switch together, since they read one text: an old millpond refuses the policy of the new form, and a new one that of the old.

boomdrive-cloud's example can change at any time. The event `v1.SettingsSet` does not change, since the settings are one text inside it, so the usual order of a record, the cloud first, asks for nothing here. The cloud that serves the calls of the new pin has to be in production before step 5.

To go back, the set returns to the earlier millpond. A drive that has saved the new form then saves the old text again.

## Risks / Trade-offs

- [A store that was not read holds an old form] → step 4, and a refusal that says what to write. Until it is saved again no work starts from it, and nothing is lost.
- [The pin brings about 180 commits of weir] → tasks 1.1 to 1.4 follow them one part at a time, each with the tests of that part, before the settings change.
- [Another planned change moves the pin first, or renames the requirement of `drive-store`] → decision 1 says what to take out.
- [`a-repository-takes-at-most-fifty-updates-a-day-by-itself` adds a key to the same `FIELDS` and `summary`] → it adds a requirement and changes none of these. The second one built keeps both.

## What a builder checks again

- That weir's main holds `Match::read` and `weir-duration` with `DurationOptions::suggest_seconds`. Where it does not, stop short.
- The names and the words of both plans as they were built, since neither was at this reading. The snapshots take weir's words as they are.
- Whether the bolt's `Cargo.toml` still pins `d9d6029e` (decision 1), and which of weir's breaking commits came after `3577fc4c`.
- LiveStore's revision in weir's own `Cargo.toml` at the pin.
- That the published schemas pinned in `devenv.yaml:17`, `ac3cdcf1`, still hold `src/events/` as weir's generator writes it at the new pin.
- That production serves the version of the host's calls that the new `weir-attach` speaks.
- Each line of `crates/millpond` in the table above, and that `git grep -nE 'when = \{|fact = '` finds no other rule outside the archive of changes.
- That still no repository but this one names `lock_stale`, and that `busy.json` is still the one test drive that records settings.
- The stores of `mac-studio`, `MacBook-Pro`, staging and production.
