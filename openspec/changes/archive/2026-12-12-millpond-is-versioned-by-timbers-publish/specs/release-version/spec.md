## REMOVED Requirements

### Requirement: main's tree names no release

**Reason**: No file of the tree carries a version, not even `0.0.0`
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
**Migration**: `versioning`'s "No manifest names millpond's version".
`root:versions` and `check-versions.sh` are removed, and no task checks
the manifests in their place.

### Requirement: One writer writes a release's version, all or none

**Reason**: No script writes a version into the tree, and no commit
writes one (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
timber writes the version into each package that it packs.
**Migration**: None. `set-version.sh` is removed.

### Requirement: A landing with a new version is released

**Reason**: git-cliff names each version in timber's publish, and
timber tags it
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
millpond's own workflow reckons no version.
**Migration**: `versioning`'s "The tree makes no version and no tag".
The run of timber's publish on each landing of main is a later change of
millpond's.

### Requirement: A release's tag names a release commit off main

**Reason**: A version's tag names a commit that main landed, and a
release commit holds only git-cliff's outputs
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).
**Migration**: `versioning`'s "millpond takes no release commit". The
tags `v0.1.0` and `v0.2.0` stay on the release commits made before these
rules.

### Requirement: A release's binaries run with no Nix

**Reason**: The binaries were built again from the release commit, with
the version written, and not from the bytes that main's gate tested
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
**Migration**: The later change that runs timber's publish packs the
binaries of the landed commit. They still run with no Nix
(`millpond-is-released-as-boom-is@5fc3d61c2de4`).
