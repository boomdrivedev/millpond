# Spec Delta

## ADDED Requirements

### Requirement: A read refuses a drive that the host does not keep

`millpond status`, `millpond items` and `millpond settings` without
`--set` SHALL refuse a drive that has no store on this host and that no
`host.toml` of the host lists, the drive `local` among them. The refusal
SHALL be the same whether or not the text asked is of a drive id's form.
It SHALL give the name asked and list each drive that the host's `host.toml`
files list, by its name and its id, or say that they list none
(`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`).

#### Scenario: A status of an unknown name

- **WHEN** an account's `host.toml` lists the drive `d1` named `work`, the host's own lists the drive `d2` with no name, and `millpond status --drive wrok` is asked
- **THEN** it exits 1, and its refusal gives `wrok`, `work` with `d1`, and `d2`

#### Scenario: Each read is refused

- **WHEN** `millpond items --drive wrok` and `millpond settings --drive wrok` are asked on that host
- **THEN** each exits 1 with the same refusal

#### Scenario: An unknown name of no id's form

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, millpond's state folder does not exist, and `millpond status --drive 'my drive'` is asked
- **THEN** it exits 1, its refusal gives `my drive`, and `Boomdrive Ops` with `d1`, and the state folder still does not exist

#### Scenario: A host that lists no drive

- **WHEN** a host has no `host.toml` and no store, and `millpond status` is asked, naming no drive
- **THEN** it exits 1, and its refusal gives `local` and says that no `host.toml` of the host lists a drive

#### Scenario: A drive with a store that no host.toml lists

- **WHEN** a release was landed to the drive `family`, which no `host.toml` lists, and `millpond status --drive family` is asked
- **THEN** status answers from the store `millpond_family`, counting the release's signal unmoved

### Requirement: A read makes no store and no folder

A read of a drive that has no store on this host SHALL make no store, no
folder and no file, whether it answers or is refused. Where a `host.toml`
of the host lists the drive, the read SHALL answer as for a drive that
holds no event.

#### Scenario: An unknown name leaves the state folder as it was

- **WHEN** a host keeps the store `millpond_local`, and `status`, `items` and `settings` are each asked with `--drive wrok`, which no `host.toml` lists
- **THEN** millpond's state folder holds the same folders and files, with the same bytes, as before

#### Scenario: A host with no state folder

- **WHEN** millpond's state folder does not exist, and `millpond status --drive wrok` is asked
- **THEN** the state folder still does not exist

#### Scenario: A listed drive with no store yet

- **WHEN** an account's `host.toml` lists the drive `d1`, which has no store on this host, and `status`, `items` and `settings` are each asked with `--drive d1`
- **THEN** each answers for the drive `d1`, with no signal, no item and no recorded settings, and millpond's state folder does not exist

#### Scenario: A write makes the store

- **WHEN** a release is landed with `millpond land --drive d3`, and no `host.toml` lists `d3`
- **THEN** the release is taken, and the host keeps the store `millpond_d3`

### Requirement: A read takes a listed drive by its id or its name

A read SHALL take the store that this host keeps of the drive whose id is
the text asked; else the drive that a `host.toml` of the host lists by
that id; else the one that it lists by that name. A text that is not
letters, digits, `-` and `_` SHALL be taken as a name alone, and no path
SHALL be made from it. The answer SHALL name the drive by its id. A name that two listed drives hold SHALL be refused,
naming the id of each.

#### Scenario: A drive asked by its name

- **WHEN** the host's own `host.toml` lists the drive `d1` named `work`, a release was landed with `--drive d1`, and `millpond status --drive work` is asked
- **THEN** status names the drive `d1` and the store `millpond_d1`, and counts the release's signal unmoved

#### Scenario: A drive asked by a name of no id's form

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, a release was landed with `--drive d1`, and `millpond status --drive 'Boomdrive Ops'` is asked
- **THEN** status names the drive `d1` and the store `millpond_d1`, and counts the release's signal unmoved

#### Scenario: A name from the environment

- **WHEN** `MILLPOND_DRIVE` is `Boomdrive Ops` on that host, and `status`, `items` and `settings` are each asked, naming no drive
- **THEN** each answers for the drive `d1`

#### Scenario: A name of two drives

- **WHEN** the host's `host.toml` files list the drives `d1` and `d2`, each named `work`, and `millpond status --drive work` is asked
- **THEN** it is refused naming `work`, `d1` and `d2`

### Requirement: A host.toml that does not read hides no drive

Where a `host.toml` of the host does not read, a read of a drive with no
store on this host, which no file that reads lists, SHALL be refused
naming that file and why it does not read. A read of any other drive SHALL
answer as it does where every file reads.

#### Scenario: An unknown name beside a broken file

- **WHEN** the account `acc-0`'s `host.toml` is not TOML, and `millpond status --drive wrok` is asked
- **THEN** it is refused naming `wrok` and that file, and no folder is made

#### Scenario: A drive with a store beside a broken file

- **WHEN** the account `acc-0`'s `host.toml` is not TOML, the host keeps the store `millpond_local`, and `millpond status` is asked
- **THEN** status answers from the store `millpond_local`

## MODIFIED Requirements

### Requirement: A command names its drive

Each command SHALL reach the drive `--drive` names, else the one
`MILLPOND_DRIVE` names, else `local`, an empty value passed over. Each
command but `status`, `items` and `settings` without `--set` SHALL
refuse, naming it, a drive that is not letters, digits, `-` and `_`,
before it reads or writes anything.

#### Scenario: The drive from the environment

- **WHEN** `MILLPOND_DRIVE` is `7c9e6679-7425-40de-944b-e07fc1f90ae7` and `millpond land` names no drive
- **THEN** it reads and writes the store `millpond_7c9e6679-7425-40de-944b-e07fc1f90ae7`

#### Scenario: A drive of no drive's form

- **WHEN** `millpond land --drive 'my drive'` is asked
- **THEN** it is refused naming `my drive`, and no store is opened

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml`
names its drive, the first account in the order of its folder's name
under `$XDG_CONFIG_HOME/flume/accounts/`, else
`~/.config/flume/accounts/`, whose file reads and names it, and that
file lists `millpond` among the drive's stores; it SHALL have no backend
otherwise, nor for the drive `local` (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: No account names the drive

- **WHEN** the host keeps the store of a drive that no account's `host.toml` names, and a command reaches that drive
- **THEN** status says the store has no backend, and no command opens a connection

#### Scenario: An account names the drive and the cloud does not answer

- **WHEN** an account's `host.toml` names the drive and lists `millpond` among its stores, the host keeps the drive's store, and the cloud does not answer
- **THEN** status names the store's backend, says it is not connected, and gives the count of events waiting on the host's copy

#### Scenario: An account names the drive and lists no store of millpond's

- **WHEN** an account's `host.toml` names the drive and lists the stores `flume` and `sluice` for it
- **THEN** status says the store has no backend, and no command opens a connection
