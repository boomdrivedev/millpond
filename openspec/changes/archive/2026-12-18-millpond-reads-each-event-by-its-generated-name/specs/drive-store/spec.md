## ADDED Requirements

### Requirement: millpond names each event as its generated Rust names it

millpond SHALL take the name of each event that it reads, writes or
names as an event's maker from the Rust that weir's generator writes
from the pinned copy, and SHALL spell no event's name. The read SHALL
class each event of that Rust once: one it reads, the offer it takes
from the `offers` table, or one that carries nothing for it, which it
passes over; a test SHALL hold the classes to the Rust's list of names
(`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The read's classes of the pinned copy's events

- **WHEN** the crate's tests run on the Rust that weir's generator writes from the pinned copy, versions 1 to 5
- **THEN** the read's classes name each of its twelve events once: the read takes `v5.CaptureOffered` from the `offers` table, passes over `v1.CaptureTaken`, `v3.CaptureRead`, `v3.CursorMoved` and `v4.ItemHanded`, why `millpond reads no such event`, and reads each other event

#### Scenario: An event the generated Rust gains

- **WHEN** weir's generator writes the Rust again from a copy that holds an event the read does not class
- **THEN** the crate's tests fail naming that event

#### Scenario: An event the generated Rust no longer holds

- **WHEN** weir's generator writes the Rust again from a copy that no longer holds an event that millpond reads or writes by its name, as when a beta version renames it
- **THEN** `moon run millpond:typecheck` fails naming that event's type
