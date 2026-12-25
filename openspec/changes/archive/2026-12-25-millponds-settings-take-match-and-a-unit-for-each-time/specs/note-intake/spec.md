# Spec Delta

## MODIFIED Requirements

### Requirement: A send waits while millpond does not speak version 2

Where the events that millpond lists as spoken do not name `v2.SendRead`,
weir SHALL refuse each send's commit at it. The tick's errors SHALL name the
send and weir's words, which name the store and the event; nothing of the
send SHALL be committed or stay banked, and the position SHALL stay, so the
next tick asks after it again
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A send while millpond does not speak version 2

- **WHEN** millpond lists no event of version 2 as spoken, and a tick is answered the send of the entry 42 holding a note whose `elaboration` is null
- **THEN** the tick's errors name the send of the entry 42, `millpond_local` and `v2.SendRead`; its `notes` give no send read and the position 0; the store holds no event, no `v5.CaptureTaken` of the note among them; the host's bank holds nothing under the note's key; and the next tick asks `sends --after 0`
