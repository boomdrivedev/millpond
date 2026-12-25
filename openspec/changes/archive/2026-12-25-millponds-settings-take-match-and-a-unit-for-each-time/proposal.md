# Proposal

## New names

- `match`: the key of a rule that holds its condition, a table of facts and the values they must have.
- `lock_stale_seconds`: the field of `millpond settings`' JSON answer that gives `lock_stale` as a number of seconds.
- `SPEAKS`: the Rust list of the names of the events that millpond commits, which weir now asks for in place of version numbers.

`match` is the accepted rule's name and weir's. `lock_stale` keeps its name and takes a length of time, such as `"1h"`.

## Why

A rule in the settings of a drive's inbox spells its condition in a long form that no other file uses, and `lock_stale = 3600` does not say what it counts. The accepted rules `every-condition-is-a-match-in-one-form@ec5a9547e673` and `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628` give each one form. The settings are recorded in the drive's store, so the form has to settle now, while no outside account has recorded any.

## What Changes

- **BREAKING** A rule writes its condition under `match`, such as `match = { level = ["patch", "minor"] }`. A policy that writes `when` is refused, and the refusal says to write `match`.
- **BREAKING** `lock_stale` is a whole number and one unit, `s`, `m`, `h`, `d` or `w`, in quotes, and at least `1s`. A bare number is refused with the form to write: `3600s` for `3600`. Settings that give none keep one hour.
- **BREAKING** `millpond settings` answers `lock_stale_seconds` in place of `lock_stale`, since a length of time in JSON names its unit in its field.
- A rule's `older` and `soak_time` take `s` and `w` too, and their refusals give the form to write.
- millpond takes the weir that holds the two readers. That weir brings changes of its own: a refused commit names the event and no version, and a run's report is `weir-report/2`.
- The README and the site show both forms.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inbox-settings`: a rule's condition is under `match`, `lock_stale` is a length of time with a unit, each old form is refused with the new one, and the answer names the unit of the lock's age.
- `drive-store`: millpond lists the events that it speaks by name, and a refused commit names the event.
- `note-intake`: the refusal of a send that waits names the event and no version.
- `intake`: the report is `weir-report/2`.
- `adapter-runs`: the report that a run leaves is `weir-report/2`.

## Out of scope

- The other keys of the settings: `limit`, `items`, `[policy] host`, `window`, `person` and `drop` stay. No accepted rule renames them.
- An inbox's `[[gates]]`, which waits on a change of weir and one of millpond that build the gate.
- An owner's signature on a save (`millponds-settings-are-the-newest-settingsset-of-its-store@2bd17dea6729`, point 4), which waits on an event of the cloud's schema that holds one.
- Errors in one JSON form. The key `refused` that stands inside answers that succeed is no error, and stays.
- Any behaviour that newer weir makes possible, such as a source's trigger.

## Impact

- Code: `Cargo.toml`, `Cargo.lock`, `crates/millpond` (`settings` and the code that follows weir's breaking commits), `README.md` and `site/src/content/docs/how-it-works.mdx`.
- Dependencies: every weir crate moves to one revision of weir's main that holds `Match::read` and `weir-duration`, and LiveStore's crates to the revision that weir names.
- Data: a drive whose newest recorded settings hold an old form needs an owner to save them again. The design says how, and what was found.
- Other repositories change after this one. The design names each file and the order.
