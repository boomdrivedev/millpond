# Proposal

## Why

A rule can leave its repository out, so that a new version updates each
repository of the drive that uses an older one. Today millpond gathers such a
version, closes its item and starts nothing. So the update that the drive's
rules ask for never runs.

## What Changes

- A rule that names no repository starts its work in each repository that the
  version is offered to, once in each. headwater states them as the version's
  fact `offered_to`: each repository that uses an older version and takes the
  package.
- Each place holds only the versions offered to its repository: its brief and
  its parameters name no other.
- Each start is a send of its own on the item, with its own number and its own
  landing. One repository that cannot start holds up no other, and is tried
  again at the next tick.
- A second reading of a version starts nothing. Neither does a restart in the
  middle: before millpond makes a place, it asks flume for each place that it
  made for the item, and records the one that it finds for the repository that
  the place runs in.
- A repository named `<owner>/<name>` is found by asking flume for the host's
  clone of it.
- `millpond items` says where a closed item still starts work: `offered_to`, each
  repository that its versions name, and `owed`, each where the next tick starts.
- A rule with no window makes an item for each version, so two versions that
  come in one run are two updates.
- A version that no repository uses starts nothing. It stays in the Inbox with
  no move, as today. A scenario and a test now hold it.

What works already and stays: the match, the item, its window and its close, a
rule that names its repository, and the settings, which gain no field.

Out of scope, each with the planned piece of work that holds it:

| What | Held by |
|---|---|
| A trigger, and the program that stays up. This change needs neither (design 8) | `millpond-host-runs-each-source-when-news-of-it-comes` |
| The most updates that a repository takes in a day | `a-repository-takes-at-most-fifty-updates-a-day-by-itself`, which counts each start that this change makes |
| The folder of clones in each host's flume configuration. Without it flume names no clone, and the tick says so | `the-set-gives-flume-host-and-sluice-host-one-clone-root`, and for a host that runs crew `a-crew-hosts-clone-root-is-the-runners-repositories-folder` |
| The new spelling of a rule's match and window | `millponds-settings-take-match-and-a-unit-for-each-time` |
| Each send on the drive's page. The cloud's table keeps one send of an item, so the page shows the first repository alone | `the-inbox-keeps-each-repository-that-an-items-work-was-sent-to`, a change in boomdrive-cloud |
| A repository that was renamed, taken under its earlier name (`the-inbox-takes-a-target-under-an-earlier-name-as-the-same-repository@87c91a52b363`) | `millpond-finds-a-renamed-repository-by-its-earlier-name` |
| The events of version 6, such as `v6.WindowSent` (`millponds-version-6-names-a-rules-window-and-curations-batches@f98a88fe7de2`) | `millpond-proposes-each-intent-in-boom-and-keeps-no-item` |

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `rule-sends`: a rule that names no repository sends a place to each
  repository; a start that was cut off is found; a repository's address is the
  host's clone.
- `drive-store`: the read keeps one send of an item for each repository, where
  it kept one for each item, and lays a landing on the send that its records name.
- `command-line`: `millpond items` gives `offered_to` and `owed` of a closed item.
- `keeper-policy`: a rule with no window makes an item for each version, and a
  version offered to no repository moves nothing.

## Impact

- `crates/millpond`: a new module `starts`; `tick`, `send`, `take`, `items` and
  `store/read` and `store/write` change.
- `site/src/content/docs/how-it-works.mdx` and `README.md`.
- No new event, no new version of the store, no new dependency and no new
  setting.
- flume: `flume clone`, `flume list --all` and `flume status`, each of which
  flume has today.
- At the first tick, each closed item that such a rule left unsent starts its
  work (design, Migration Plan).
