# Proposal

## Why

`millpond status --drive <name>` with a mistyped name makes a new, empty
store for that name and answers as if the drive were the host's. The
person reads an empty inbox in place of a refusal, and the host keeps a
store of a drive that does not exist. Source:
`signals/2026-12-22-boomdrive-ops-9ecddbbd/01-millpond-status-makes-a-store-for-an-unknown-name`.

A host's `host.toml` files list every drive that it keeps, and weir gives
every tool one reading of them
(`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`,
`a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`).
So millpond can tell a drive that the host keeps from a name that it does
not know.

## What Changes

- A read is `millpond status`, `millpond items`, or `millpond settings`
  without `--set`.
- A read of a drive with no store on this host, which no `host.toml`
  lists, is refused. The refusal gives the name asked and lists each
  drive that the host keeps, by name and id. The drive `local` is refused
  in the same way, also where the command names no drive.
- A read makes no store and no folder. A drive that a `host.toml` lists
  and that has no store yet reads as empty.
- A read takes a drive that a `host.toml` lists by its id or by its name,
  also a name that is not of an id's form, as `Boomdrive Ops`. So each
  name that the refusal lists can be asked, and a read refuses no text for
  its form.
- A drive that has a store on this host reads as before, whether or not a
  `host.toml` lists it.
- millpond lists the host's drives, and finds the account that names a
  drive, through weir's one reading, in place of its own walk of the
  accounts' folders.
- A write goes on as before: `land`, `run`, `tick` and `settings --set`
  make the store of the drive that they name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: a read refuses a drive that the host does not keep, makes
  no store and no folder, and takes a listed drive by its id or its name.
- `command-line`: status says where the host keeps no store of the drive
  yet.

## Out of scope

- A write that names a drive the host does not keep. It makes the store
  as before, and takes the name as the drive's id. This waits on the
  change that gives writes the rest of
  `millpond-takes-the-named-drive-else-its-repositorys-else-the-default@d024661b81ee`,
  as does the drive of a command that names none.
- The folder of the `host.toml` files. millpond reads flume's
  configuration folder, where the attach writes them today. The move to
  weir's folder (`a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`)
  waits on the change that moves the attach.
- The removal of stores that earlier reads made for unknown names. millpond
  removes no store, and such a store still reads.

## Impact

- `crates/millpond/src/store/open.rs`: the accounts read through
  `weir_attach::read_host_drives`.
- `crates/millpond/src/store/kept.rs`, new: the drive that a read takes,
  and the refusal.
- `crates/millpond/src/store/drive.rs`: the text that names a read's drive.
- `crates/millpond/src/main.rs`, `status.rs`, `items.rs`: the three reads.
- `crates/millpond/tests/end_to_end/`: a new file of tests, `reads.rs`, and
  two tests that read `local` before any store of it stood.
- `site/src/content/docs/how-it-works.mdx` and `README.md`.
- No dependency changes: the pinned weir, `d9d6029e`, holds the reading.
- A script that reads a drive before anything was written to it, with no
  `host.toml` that lists it, now gets a refusal and exit 1.
