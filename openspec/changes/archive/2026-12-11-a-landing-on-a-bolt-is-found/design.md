## Context

See proposal.md for why. The statement holds as written: a landing is
"a branch's work reaching the branch it was submitted to" (its section
3), and sluice's record names "the landing commit it names on the
branch it landed on" (55, 117; C.7). Only millpond's spec and code read
the default branch alone.

What sluice v0.125.0, the version the Boomdrive set pins, gives a
reader:

- `sluice status <branch> --all --json`: every submission the branch has
  had, each its `sluice/submission@1` record, with `branch`, `from.head`,
  `state` and, once landed, `landed_as`. A branch deleted with `sluice
  branch delete` keeps its state and still answers.
- `sluice overview --json` (`sluice/overview@1`): `branches[]`, each
  branch sluice holds state for, gone ones with `gone: true`, in the
  order the default branch's policy names them, and each branch's
  `recent[]`, its last ten `landed`, `blamed` and `conflict` lines.
- `sluice status <id> --json`: one submission by its number, which
  millpond does not know.
- No read of every submission across targets: `sluice status` with no
  branch lists worktrees, and `--all` takes a branch.

## Goals / Non-Goals

**Goals:**

- A send's landing is found on whichever branch sluice landed it,
  `main` or `bolt/<name>`, with that branch and the revision, read from
  sluice's record and never inferred from where a branch stands.
- One sweep of sluice's records in each repository a tick, whatever the
  number of open sends there.

**Non-Goals:**

- One call to sluice a tick. sluice offers no such read (proposal, Out
  of scope).

## Decisions

### 1. The branches are those `sluice overview --json` names

The tick asks `sluice overview --json` once in each repository of an
open send and reads `branches[].branch`. Then it asks `sluice status
<branch> --all --json` of each, in that order. The first landed
submission whose `from.head` ends with `/<place name>` is the send's
landing, `branch` and `landed_as` as it gives them.

Alternatives:

- **The overview's `recent[]` alone**, one call: it holds the last ten
  landings of each branch, so a send whose landing scrolled past ten
  before a tick read it would stay open for good, the fault this change
  mends.
- **git's `bolt/*` branches**: a bolt deleted once it landed into main
  has no branch, though sluice keeps its record, and git says where a
  branch stands, not what sluice landed.
- **`sluice wait` or `sluice submit --status` in the place's
  worktree**: a landing removes the worktree.

### 2. One sweep a repository a tick

`read_landings` keeps each repository's reading for the tick, so two
open sends in one repository cost one sweep. The reading is made with
the store let go, as before
(`a-millpond-command-opens-its-store-only-to-read-or-write-it`).

### 3. An unreadable branch hides no landing

A branch whose `sluice status` fails is kept by its words. A place's
landing found on any branch read stands. Where none is found and a
branch was not read, the send's read is an error naming each such
branch, and the send stays open for the next tick: millpond cannot say
the place has not landed. A failed `sluice overview` fails the whole
repository's reading the same way.

Alternative: treat an unread branch as holding nothing. A send whose
landing is on that branch would then look open with no word of why.

## Risks / Trade-offs

- **Calls grow with branches**: each tick asks sluice once for the
  overview and once for each branch with state, gone bolts among them,
  in each repository of an open send. These are answers from sluice's
  host process's last reading, with nothing fetched. A sluice read of
  every submission across targets would bring it to one call.
