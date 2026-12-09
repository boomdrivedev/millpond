# Design

## Context

A version of a store's schema goes from the tool's main, to
boomdrive-cloud's pin, to the cloud's mark of it as spoken, to the
tool's release (`the-cloud-leads-each-stores-schema`,
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
A spoken version keeps its tree. The cloud's pin of millpond marks
version 1 spoken at `4a42ca35`, the tree of `f94caf8`, and `6dc5d5e`
added `SendRead` to that folder. weir's `Spoken`, which millpond gives at
each opening, makes weir refuse an event of a version not listed before
it commits it (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

## Decisions

### 1. Version 2 holds `SendRead` alone

`schema/v2/` holds `SendRead.schema.json` and a `shared.schema.json` of
the three definitions it uses. Version 1's six events stay in version 1
and keep their names. This is how each later version of sluice's and
flume's stores is laid out: sluice's `schema/v2/` to `schema/v4/` and
flume's `crates/flume-events/schema/v2/` to `v4/` each hold their new
events and their own shared definitions alone.

The other path, copying version 1's six events into version 2 beside
`SendRead`, makes weir's generator write each of them again as
`V2<Name>`, so one event has two shapes in the crate and a store's log
holds both. It changes nothing that the cloud checks.

### 2. Version 1 returns to its spoken tree

`schema/v1/` is the text of `f94caf8` again, tree `4a42ca35`, and
`events/v1.rs` the generator's text of it, as before `316e875`.

### 3. A send waits on the cloud's mark of version 2

`SPOKEN` lists version 1 alone until the cloud's pin on main marks
version 2 spoken. A tick asks boom as before, and weir refuses the
send's commit at its `v2.SendRead`. The path the read already takes for
a refused commit does the rest: the tick's errors name the send and
weir's words, which name `millpond_local`, `v2.SendRead` and version 2;
what was banked for its notes goes; the position stays, so the next
tick asks from it again. sluice's host does the same with an outcome
while sluice speaks no version 4 (sluice's change
`version-4-stays-unspoken`).

The other path, a tick that asks boom nothing while version 2 is
unspoken, is a branch that the later change removes, and the tick's
answer would say less about why no send is read.

### 4. Tests speak what they commit

`Stores` carries the `Spoken` each store opens with, `open::spoken()`
from `SPOKEN` in every build. `Stores::speaking` gives another, and is
compiled only for the crate's unit tests, as sluice's `Stores::speaking`
is. `store::SPEAKS_1_AND_2` is that other value: the unit tests that
commit a `v2.SendRead`, through `Scratch::speaking` or the store tests'
`opened`, speak it. `Scratch::new()` speaks what a build speaks, and
`a_send_while_version_2_is_unspoken_commits_nothing` and
`a_commit_of_an_unspoken_version_commits_nothing` use it.

The binary has no such value, so a test through the binary reads no
send. Each one that needs a send read comes back, from `3555390`, with
the change that lists version 2 in `SPOKEN`.

## Risks

- A host that ran a build of main between `6dc5d5e` and this change may
  hold a `v1.SendRead` in a store, an event this build's schema does not
  name. No release writes it, so no host that runs releases holds one.
