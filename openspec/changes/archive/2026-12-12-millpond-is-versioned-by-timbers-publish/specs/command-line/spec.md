## MODIFIED Requirements

### Requirement: The binary names its revision

`millpond --version` and `millpond -V` SHALL print `millpond revision
<commit>, built by <rustc -V> for <target>`, the commit the binary was
built from and the build that made it, and SHALL name no version
(a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

#### Scenario: Asking the version

- **WHEN** a binary is asked its version
- **THEN** it names the revision it was built from and the compiler that built it

#### Scenario: The short flag

- **WHEN** a binary is given `-V`
- **THEN** it prints the line that `--version` prints, and exits 0

#### Scenario: No version in the line

- **WHEN** a binary built from a tree whose manifests name no version is asked its version
- **THEN** its line is `millpond revision <commit>, built by <compiler> for <target>`, and holds neither `0.0.0` nor any other version of millpond
