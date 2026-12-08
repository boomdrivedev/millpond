## MODIFIED Requirements

### Requirement: Every answer is JSON

Each command SHALL print one JSON value on success, and on failure SHALL
print `millpond: <why>` on standard error and exit 1 (64, 65).

#### Scenario: A tick's answer

- **WHEN** `millpond tick` runs
- **THEN** it prints one JSON object naming the drive, the host, the time, the adapters it ran, the landings it wrote, the policy, the items it closed and sent, and its errors

### Requirement: Status asks nothing and writes nothing

`millpond status --json` SHALL give, for this host, the drive and its
store; each of the drive's adapters that names this host, with its
cursor and last status; the policy's rules and host, or why it is
refused; and the count and oldest event time of unmoved signals by
source. It SHALL ask no adapter, flume or sluice, and commit nothing
(26, 67).

#### Scenario: An adapter's cursor

- **WHEN** the adapter `releases` completed a run offering the cursor `2026-11-19`
- **THEN** status gives `releases` with the cursor `2026-11-19`

#### Scenario: A drive with no cloud

- **WHEN** status is asked of the drive `local`
- **THEN** it names the drive `local` and the store `millpond_local`, and the store holds no event it did not hold before

## ADDED Requirements

### Requirement: Status says how the store syncs and what the read passed over

`millpond status --json` SHALL give the store's sync: no backend, or the
backend, whether it is connected, the count of events waiting on the
host's copy, and the last error or the cloud's refusal of a push; and
each event the read passed over, with its event, what it names and why.

#### Scenario: The sync of a drive with no cloud

- **WHEN** status is asked of the drive `local`
- **THEN** its sync says the store has no backend

#### Scenario: A capture passed over

- **WHEN** the store holds a second `CaptureTaken` of a key it holds, from another host
- **THEN** status lists that event as passed over, naming the key and that it is held

### Requirement: Every command takes its drive

`land`, `run`, `tick`, `status`, `items` and `settings` SHALL each take
`--drive <id>`, and SHALL take neither `--inbox` nor `--branch`;
`tick`, `status`, `items` and `settings` SHALL name the drive in their
answer, and `land` and `run` SHALL print weir's report alone, as they
did.

#### Scenario: A branch named

- **WHEN** `millpond land --inbox ~/inbox.git --branch inbox` is asked
- **THEN** it is refused as a command line clap does not read, naming `--inbox`, and nothing is taken
