# millpond

**Designed, not built.** The design is settled in
[agentplot/blueprints](https://github.com/agentplot/blueprints); no code
exists yet.

millpond is the inbox for events that should change a repository's work:
a release of something it depends on, a decision in a meeting, a file
someone sends. Adapters report what happened, and millpond lands each
event once in the drive's inbox and keeps the raw material on the host
that took it. A Claude session proposes what to do with each signal, and
one item of work goes to one worktree, where
[sluice](https://github.com/agentplot/sluice) lands it.

<p align="center"><img src="docs/diagrams/millpond.svg" alt="Three adapters print captures; millpond lands each once by key in the drive's store and banks the raw files on the host; a curation batch joins three signals into an item; the item goes to one worktree and sluice lands it." width="900"></p>

- **The site:** https://millpond.boomdrive.dev
- **The design book:** https://agentplot.github.io/blueprints/millpond/
- **The statement**, millpond's invariants as numbered clauses, comes
  next, as `design/millpond/requirements.md` in agentplot/blueprints.

## What it does

- **Lands each event once.** An adapter keys every event it reports, and
  millpond takes a key once, from any host and any run.
- **Keeps raw material on its host.** A drive's inbox is millpond's
  store for the drive, small records synced through the cloud; a
  transcript or a full set of release notes stays on the host behind a
  pointer.
- **Works a backlog in batches.** A Claude session picks one move for
  each signal, and one write records the batch, which stands from then on.
- **Sends one item to one worktree.** Curation joins signals into items.
  millpond starts an agent on an item's brief and records sluice's
  landing against the item. An item that asks a question goes to a
  sounding, and the conclusion you accept becomes the item's record.

millpond is one of a family. headwater reports releases, eddy lists
meetings, sounding works one question to a conclusion and sluice lands
changes. Boom keeps the claims a design rests on, and millpond takes
each note a person sends there on a version no elaboration made. crew
runs teams and calls millpond as it calls sluice, and Boomdrive is
built later on the same crates and reads the same inboxes. millpond
takes each offer of a member's words from the drive's palette or from
the cloud's MCP server, as the cloud writes it into the drive's store.
It gives curation each capture that a member marked as a new intent as
one intent to propose.

## A drive's inbox

A drive's inbox is millpond's store for the drive, `millpond_<drive>`,
in `stores/` of millpond's state folder. A command names its drive with
`--drive`, else `MILLPOND_DRIVE`, else `local`. The store syncs through
the cloud while an account's `host.toml` names the drive, and the drive
`local` stays on its host. On a synced drive, `tick` and `run` first
wait, up to 30 seconds, for the host's copy to hold what the cloud
holds, and fail where it does not.

```sh
millpond land --drive family < captures.jsonl   # each capture, one event
MILLPOND_DRIVE=family millpond status --json     # the drive, its store and its sync
millpond settings --drive family --set settings.toml
millpond signals --unmoved --drive family --json  # each signal with no move, the oldest first
millpond signals --unmoved --take --drive family --json  # a sort's reading: take what waits first
millpond curate batch.json --drive family --run <place>  # a curation run's moves, one batch
millpond host                                    # runs until ended: syncs each drive of the computer, and ticks it when due
millpond updates --drive family                  # what each repository started today, and what waits
millpond updates --drive family --take '~/Code/web'
```

`status`, `items`, `signals`, `curate`, `updates` without `--take` and
`settings` without `--set` refuse a drive that the host does not keep: one
with no store on the host that no `host.toml` of the host lists. The
refusal lists the host's drives. The reads make no store, and a listed
drive with no store reads as empty. Only `signals --take` makes one, for a
drive that syncs.

`curate` refuses a file with a wrong entry whole, and names each wrong
entry. Else it writes the file's moves as one batch, which always stands:
no batch waits for a yes. Each new intent, each elaboration and each chore
waits for a member's yes before any work starts.

A repository takes at most 50 updates in a day that no person started,
and each later one waits as one line of the drive's Inbox. `--take`
starts all that waits of a repository. A version that answers a security
advisory never waits, where an adapter that the settings trust says so.

The settings are the inbox's, recorded whole, and the newest stand:

```toml
limit = 4096
lock_stale = "1h"
updates_a_day = 50

[adapters.releases]
host = "deneb"
schedule = "0 * * * *"
```

`advisories = true` in an adapter's table makes its word for a security
advisory count. No adapter is trusted unless its table says so, and no
command's word counts.

`lock_stale`, the age at which a run takes over a lock that another run
left, is a whole number and one unit in quotes: `s`, `m`, `h`, `d` or
`w`.

A rule in the settings can start work for a new version. A rule that names
no repository starts it once in each repository that uses the version, such
as `acme/web` and `acme/api`, up to the day's number there. It starts work for
versions that arrive after millpond began to on that computer. What lay in the
inbox before stays where it is. `millpond items` lists each closed item, with
each repository where work is still to start under `owed`.

## Releases

A version of millpond is the name that git-cliff gives a landing of
main in timber's publish, and timber tags the commit that main landed.
No file of the tree carries a version: the manifests name none, and
`cliff.toml` is only the template of the notes. `millpond --version`
names the revision the binary was built from and the build that made
it, never a version.

`.config/timber.toml` declares millpond to timber as one component of
no output. A landing makes a version of millpond where it changes what
millpond's flake builds its package from: its Rust's pin, the Cargo
workspace and the flake. It makes one too where it changes the Boomdrive
plugin, `plugins/boomdrive/`, which the same tag holds. The version takes
the prefix `v` and the bump that the file gives. A landing of the site,
the specs, the models or the docs alone makes none.

The workflow `release`, at each push to main, publishes the landing
through timber's own GitHub Action, and then follows each version that
the publish named. `v0.2.2` is the newest release until timber's first
publish of millpond. A machine installs a release from the flake at its
tag:

```sh
nix profile install github:boomdrivedev/millpond/v0.2.2
millpond --version   # millpond revision <commit>, built by <rustc> for <target>
```

## This repository

| path | what |
|---|---|
| `site/` | the site, Astro with Starlight; its diagrams are drawn at build time (`site/README.md`) |
| `plugins/boomdrive/` | millpond's Boomdrive plugin: the package of the kind `millpond/curate`, whose agent can search and read the web, and its tests |
| `docs/diagrams/` | the README's diagram, generated from the site's |
| `devenv.nix` | the shell: moon through proto, Vale, OpenSpec and `check-openspec`, bun, and Playwright with its Chromium |
| `cliff.toml` | the template of millpond's notes, which timber's publish renders under it, and the rule `root:commits` holds each commit's message to |
| `.config/timber.toml` | timber's policy for millpond: the component `millpond`, of no output, over `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`, `flake.lock`, `flake.nix` and `plugins/boomdrive/**`, the plugin that the same tag holds, with the prefix `v`; the component `site`, one archive with the prefix `site-v`; their bump; and the site's Worker, which follows beta |
| `.config/sluice.toml` | sluice's gate: `#check-static`, `#check-openspec` and the site's archive, on the pool, on every branch. While nobody uses millpond, a merge checks format, lint, types and specs, and the tests, `#check-fast`, run by hand |
| `.github/workflows/` | sluice's pool, `sluice.yml` and `sluice-pr.yml`, by sluice's action, and timber's one workflow, `timber.yml`, which `timber init actions` writes: at each push to main timber's publish and follow, and each apply the cloud dispatches, by one step of `boomdrivedev/timber-action` |
| `deny.toml` | `root:licenses`, which the gate runs: cargo-deny fails a crate of millpond's build with no license, or one off its list |

```sh
devenv shell -- site-build   # the site, through moon
devenv shell -- prose        # the prose, through Vale
```

## License

millpond is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
