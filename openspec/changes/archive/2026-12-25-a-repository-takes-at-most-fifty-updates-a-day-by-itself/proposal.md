# Proposal

## Why

A rule starts an update at each version that it matches, and nothing bounds how
many. A fault, or two repositories that bump each other, can start updates of
one repository without end, and the first that a person hears of it is the cost
(`instant-updates-have-brakes-alerts-and-an-off-switch@588bc2826709`, point 2).

## What Changes

- A repository takes at most 50 updates in a day, by UTC, that no person
  started. An update is one start of a rule's work on a version.
- The count is read from the store's own events, so a restart changes nothing,
  and each computer that keeps the drive counts the same.
- Each later update waits. The drive's Inbox shows one line for the repository,
  however many wait, and the page needs no change for it.
- `millpond updates` lists what waits. `millpond updates --take <repository>`
  starts it all with one act, on any computer that keeps the drive. What a
  person takes counts for nothing.
- What waits stays waiting at the day's turn. So does each update that comes
  while the line stands, so no day begins with a burst.
- A version that answers a known security advisory does not wait, and the
  tick's answer says so.
- The settings' new field `updates_a_day` changes the number. 0 lets no update
  start by itself.
- No adapter and no caller of `millpond land` can write a capture under
  `updates/`, where millpond keeps the lines and the acts.

What works already and stays: a rule's match, its item, its window and its
close, the launch through flume, one send for each item, and the landing. Work
that a rule starts for anything but a version is neither counted nor held.

Out of scope, each with what it waits on:

- A button for the act on the drive's page. It waits on the cloud, which has no
  event for a member's request in millpond's store: `v6.SendRequested` is
  designed and not defined (`a-member-sends-a-window-of-a-persons-turn-to-a-place@cf455f066fab`).
- Work of a rule that names no repository. Such a rule starts nothing today. It
  waits on `millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`,
  whose starts pass the same limit.
- The bound of 100 moves in a day, the alerts and the off switch, points 1, 5
  and 6 of the same decision: the cloud's changes.
- One item for each version where a rule has no window
  (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`).
  An item is one start here, however many versions it holds.

## Capabilities

### New Capabilities

- `update-limit`: how many updates of a repository start in a day with no
  person's act, how they are counted, what waits past the number, the line in
  the Inbox, and the act that takes what waits.

### Modified Capabilities

- `rule-sends`: a closed item is sent unless the limit holds it.
- `inbox-settings`: the field `updates_a_day`.
- `intake`: a line keyed under `updates/` is refused.
- `drive-store`: `updates` without `--take` takes a drive by its name, as each
  other read does.
- `command-line`: `updates` takes its drive and names it.

## Impact

- `crates/millpond`: a new module `updates`; `tick`, `take`, `settings` and
  `main` change.
- `site/src/content/docs/how-it-works.mdx` and `README.md`.
- No new event, no new version of the store, no new dependency, and nothing that
  another repository must give first (design 1).
- A millpond of before this change refuses settings that hold `updates_a_day`
  (design, Migration Plan).
