## MODIFIED Requirements

### Requirement: Each send is one commit with its position

Where millpond speaks version 2 of its store, each send SHALL be read,
the oldest first, as one commit of the drive's store, all or nothing: a
`CaptureTaken` for each note it takes, then one `SendRead` naming the
send's entry, its person, the host, the time, the keys taken and the
notes left. Where the head's position is at or after the send's entry,
it SHALL write nothing (`a-reader-keeps-its-own-position`; 4, 82).

#### Scenario: A send of notes all left

- **WHEN** a tick reads a send of the entry 57 whose every note names an elaboration
- **THEN** the store holds one new `SendRead` of the entry 57 with no key, and a later tick asks `sends --after 57`

#### Scenario: The same send read on two hosts

- **WHEN** the host `deneb` read the send of the entry 42, and a tick on `vega` reads its store's copy at that head and is answered the same send
- **THEN** `vega` writes nothing for it

#### Scenario: A note refused stops its send

- **WHEN** weir refuses the capture of a note of a send
- **THEN** nothing of that send is committed, the position stays before it, and the tick's errors name the note and why

## ADDED Requirements

### Requirement: A send waits while millpond does not speak version 2

Where the versions millpond lists as spoken do not name 2, weir SHALL
refuse each send's commit at its `v2.SendRead`. The tick's errors SHALL
name the send and weir's words, which name the store and version 2;
nothing of the send SHALL be committed or stay banked, and the position
SHALL stay, so the next tick asks after it again
(`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: A send while millpond does not speak version 2

- **WHEN** millpond lists version 1 alone as spoken, and a tick is answered the send of the entry 42 holding a note whose `elaboration` is null
- **THEN** the tick's errors name the send of the entry 42, `millpond_local`, `v2.SendRead` and version 2; its `notes` give no send read and the position 0; the store holds no event; the host's bank holds nothing under the note's key; and the next tick asks `sends --after 0`
