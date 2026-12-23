# Design

## Context

See proposal.md for why. How things stand now:

- `store::drive::command_drive` takes a command's drive from `--drive`,
  else `MILLPOND_DRIVE`, else `local`, as a `DriveId`. It knows nothing of
  the drives that the host keeps.
- `main` reads the inbox of `status` through `status::status`, of `items`
  through `items::items`, and of `settings` through `Stores::read`. Each
  goes to `Stores::hold`, and so to `weir_resident::store::open`, which
  makes the store's folder before it opens it. weir gives no opening that
  makes no folder.
- `land`, `run`, `tick` and `settings --set` go through the same `hold`
  and `read`.
- `Accounts::naming` walks `flume/accounts/` by code of its own to find the
  `host.toml` that attaches a drive.
- The pinned weir, `d9d6029e`, gives `weir_attach::read_host_drives(folder)`:
  every drive of `<folder>/accounts/<account>/host.toml`, the accounts in
  the order of their folders' names, then of `<folder>/host.toml`, each
  with its id, its name and its account's file, and each file that does
  not read. `HostDrives::take_drive` takes a drive from that list by its
  id, else by its name, else gives an unlisted id with `kept: None`.

## Goals / Non-Goals

**Goals:**

- The check stands before the opening, and only the three reads make it.
- One reading of the `host.toml` files, weir's, serves the refusal's list,
  the drive that a read takes, and the account that syncs a store.

**Non-Goals:**

- A change of how a write takes its drive, which `command_drive` gives to
  writes alone, or of the reads inside a write, as a tick's.
- A change of weir.

## Decisions

### 1. `Accounts` holds the configuration folder, and weir reads it

`Accounts::at` and `Accounts::with_keys` take the folder that weir's
reading takes: the one that holds `accounts/` and the host's own
`host.toml`. `accounts_folder()` becomes `configuration_folder()`,
`flume/` under `$XDG_CONFIG_HOME`, else under `~/.config`.
`Accounts::folder()` still gives the accounts' folder, now the
configuration folder joined with `weir_attach::ACCOUNTS`.
`Accounts::drives()` returns `weir_attach::read_host_drives` of the
configuration folder.

`Accounts::naming` finds the drive in that list by its id and gives its
account's `host_toml`. It gives none for `local`, for a drive of the
host's own file, and where the list cannot be read, as today. weir keeps
the first account in the same order and passes over a file that does not
read, so a write's sync does not change. millpond's own `HOST_TOML` goes,
and its users take `weir_attach::HOST_TOML`.

- Not taken: `naming` left as it is, beside weir's reading. One command
  would then read the same files by two rules, which
  `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`
  forbids.
- Not taken: weir's folder, `~/.config/weir`. The attach of today writes
  flume's, so every attached drive would be refused (proposal, Out of
  scope).

### 2. `Stores::kept` gives the drive that a read takes

A new module, `store::kept`, holds:

```rust
/// The drive that a read takes, and whether this host keeps its store.
pub struct Kept { pub drive: DriveId, pub stored: bool }

impl Stores {
    pub fn kept(&self, asked: &str) -> Result<Kept, String>;
    pub fn read_kept(&self, kept: &Kept) -> Result<Read, String>;
}
```

`kept` opens nothing and makes nothing. In order:

| what is found | answer |
|---|---|
| `asked` is of an id's form, and `folder(state, asked)` is a folder | `asked`, stored |
| that cannot be told, for any error but not found | refused, naming the folder and why |
| `Accounts::drives()` fails | refused, with weir's words |
| `take_drive`, `asked` given as `named`, gives a listed drive | its id, stored where its store's folder is there |
| `take_drive` gives `kept: None`, or refuses with `NotADrive` | refused, with the list of decision 3 |
| `take_drive` refuses for any other cause | refused, with weir's words |

The store's folder comes first, before any `host.toml`. A drive with a
store then reads as before whatever the files hold, a broken one among
them. A read also finds what a write to the same text wrote, since a write
takes the text as an id.

weir takes any text as a drive's name, so a text that is not of an id's
form, as `Boomdrive Ops`, goes straight to `take_drive`, and no path is
made from it. Where no file lists it, weir answers `NotADrive`, which is
the same refusal as an unlisted id's: a read has none for the form.

`read_kept` is `Stores::read` where the drive is stored, and
`read::lay(&[])` otherwise: the read of no event, by the read's own code.

- Not taken: `take_drive` first. `millpond status` would refuse `local`
  beside one broken file, and `land --drive work` then
  `status --drive work` would read two stores.
- Not taken: the check inside `Stores::hold` or `Stores::read`. A write
  goes through both.
- Not taken: open the store, then remove a folder that was not there. A
  read would write, and could remove a store that a write made meanwhile.

### 3. The refusal's words

```text
millpond: this host keeps no drive `wrok`: it has no store here, and no host.toml of the host lists it. The host's drives: work (d1), d2
```

Each listed drive is its name with its id in brackets, or its id alone
where its file gives no name, in weir's order. Where the list is empty,
the last sentence is `No host.toml of the host lists a drive.` The list
is what the `host.toml` files hold. A store that no file lists is not in
it, since `host.toml` lists every drive that the host keeps
(`host-toml-lists-every-drive-the-host-keeps@093c6804d7af`).

`local` is refused like any other name, also where the command names no
drive: no drive is special
(`a-drive-is-the-same-with-or-without-the-cloud@e152876ba0ce`), and the
list then shows a person who forgot `--drive` what to name.

- Not taken: an empty answer for `local` with no store. It hides the same
  mistake that this change refuses.

### 4. The three reads

`main` gets `reach_read`, beside `reach_drive`: the host's configuration
and its machine, then `stores.kept` of `drive::read_drive`, then
`Inbox::of(kept.drive)`. `status`, `items` and `settings` without `--set`
call it. `settings` chooses by `--set` before it reaches the drive.
`read_drive` gives the text of `--drive`, else of `MILLPOND_DRIVE`, else
`local`, by the code that `command_drive` takes its text by, and makes no
`DriveId` of it.

- `items::items(stores, &Kept)` reads through `read_kept`.
- `settings` answers from `read_kept`.
- `status` calls `status::status` where the drive is stored. Otherwise it
  calls the new `status::unstored(inbox, machine)`, which is
  `status::answer` over `read::lay(&[])`, `Backend::None` and
  `SyncHealth::NoBackend`, with
  `sync` set to `{"backend": null, "said": "this host keeps no store of the drive yet"}`.

`said` is the word that `millpond settings` uses where none are recorded.
It keeps a drive whose account syncs millpond's store from reading as one
that never syncs.

- Not taken: the account's origin as the backend, with `connected` false.
  No store is open, so nothing connects or waits.

## Risks / Trade-offs

- [A store that an earlier read made for a mistyped name still reads as
  empty] → It has a store on this host, so the brief keeps it. millpond
  removes no store; a person can remove its folder.
- [A fresh host's `millpond status` now exits 1] → The refusal says that no
  `host.toml` lists a drive. A first write makes the store as before.
- [A listed drive with events in the cloud and no store here reads as
  empty] → Status says that the host keeps no store yet. A first write, or
  a tick, makes the store, which then syncs.
- [`land --drive work` still takes `work` as an id, while a read takes it as
  a name] → Reads find the store of that id first, so both agree. A write
  still refuses a name such as `Boomdrive Ops` for its form. The change
  that writes wait on ends the difference (proposal, Out of scope).
