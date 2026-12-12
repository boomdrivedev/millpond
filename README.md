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

- **The site:** https://agentplot.github.io/millpond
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
- **Works a backlog in batches.** A Claude session proposes one move for
  each of fifty signals through millpond's MCP tools; you change the rows
  you disagree with, and one write records the batch.
- **Sends one item to one worktree.** Curation joins signals into items.
  millpond starts an agent on an item's brief and records sluice's
  landing against the item. An item that asks a question goes to a
  sounding, and the conclusion you accept becomes the item's record.

millpond is one of a family. headwater reports releases, eddy lists
meetings, sounding works one question to a conclusion and sluice lands
changes. Boom keeps the claims a design rests on, and millpond takes
each note a person sends there on a version no elaboration made. crew
runs teams and calls millpond as it calls sluice, and Boomdrive is
built later on the same crates and reads the same inboxes.

## A drive's inbox

A drive's inbox is millpond's store for the drive, `millpond_<drive>`,
in `stores/` of millpond's state folder. A command names its drive with
`--drive`, else `MILLPOND_DRIVE`, else `local`. The store syncs through
the cloud while an account's `host.toml` names the drive, and the drive
`local` stays on its host.

```sh
millpond land --drive family < captures.jsonl   # each capture, one event
MILLPOND_DRIVE=family millpond status --json     # the drive, its store and its sync
millpond settings --drive family --set settings.toml
```

The settings are the inbox's, recorded whole, and the newest stand:

```toml
limit = 4096

[adapters.releases]
host = "deneb"
schedule = "0 * * * *"
```

## Releases

Each landing on main with a new version is a release. Its tag names a
release commit that writes the version, and its GitHub release holds a
binary for x86_64 and aarch64 Linux and for aarch64 macOS, which needs
no Nix. A machine installs a release from the flake at its tag, or
takes the binary:

```sh
nix profile install github:boomdrivedev/millpond/v0.2.0
millpond --version   # millpond revision <commit>, built by <rustc> for <target>
```

The binary names the commit it was built from, never its version.

## This repository

| path | what |
|---|---|
| `site/` | the site, Astro with Starlight; its diagrams are drawn at build time (`site/README.md`) |
| `docs/diagrams/` | the README's diagram, generated from the site's |
| `devenv.nix` | the shell: moon through proto, Vale, bun, and Playwright with its Chromium |
| `.github/workflows/release.yml` | the release of each landing with a new version, by `cliff.toml` and `set-version.sh` |
| `check-versions.sh`, `check-release.sh` | `root:versions` and `root:release`, which hold main to `0.0.0` and the workflow to its steps |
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
