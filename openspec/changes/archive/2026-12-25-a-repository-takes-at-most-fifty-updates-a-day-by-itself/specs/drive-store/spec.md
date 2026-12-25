# Spec Delta

## MODIFIED Requirements

### Requirement: A command names its drive

Each command SHALL reach the drive `--drive` names, else the one
`MILLPOND_DRIVE` names, else `local`, an empty value passed over. Each
command but `status`, `items`, `updates` without `--take` and `settings`
without `--set` SHALL refuse, naming it, a drive that is not letters,
digits, `-` and `_`, before it reads or writes anything.

#### Scenario: The drive from the environment

- **WHEN** `MILLPOND_DRIVE` is `7c9e6679-7425-40de-944b-e07fc1f90ae7` and `millpond land` names no drive
- **THEN** it reads and writes the store `millpond_7c9e6679-7425-40de-944b-e07fc1f90ae7`

#### Scenario: A drive of no drive's form

- **WHEN** `millpond land --drive 'my drive'` is asked
- **THEN** it is refused naming `my drive`, and no store is opened

#### Scenario: The updates of a drive asked by its name

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, and `millpond updates --drive 'Boomdrive Ops'` is asked, and then the same with `--take '~/Code/web'`
- **THEN** the first answers for the drive `d1`, and the second is refused naming `Boomdrive Ops`
