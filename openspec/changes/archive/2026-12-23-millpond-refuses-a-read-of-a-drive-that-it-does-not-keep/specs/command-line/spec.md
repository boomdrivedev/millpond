# Spec Delta

## MODIFIED Requirements

### Requirement: Status says how the store syncs and what the read passed over

`millpond status --json` SHALL give the store's sync: no backend, or the
backend, whether it is connected, the count of events waiting on the
host's copy, and the last error or the cloud's refusal of a push; and
each event the read passed over, with its event, what it names and why.
Where the host keeps no store of the drive yet, the sync SHALL give no
backend and say that.

#### Scenario: The sync of a drive with no cloud

- **WHEN** the host keeps the store of the drive `local`, and status is asked of it
- **THEN** its sync says the store has no backend

#### Scenario: The sync of a drive with no store yet

- **WHEN** an account's `host.toml` lists the drive `d1` with the store `millpond`, the host keeps no store of `d1`, and status is asked of it
- **THEN** its sync gives `backend` null and `said` `this host keeps no store of the drive yet`, and no connection is opened

#### Scenario: A capture passed over

- **WHEN** the store holds a second `CaptureTaken` of a key it holds, from another host
- **THEN** status lists that event as passed over, naming the key and that it is held
