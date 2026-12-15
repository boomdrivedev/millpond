## MODIFIED Requirements

### Requirement: The tree makes no version and no tag

No script of the tree, and no step of its workflows, SHALL by a command of its own reckon a version, write one into a file, commit, tag, push a tag or make a GitHub release. A version of millpond SHALL be the name that git-cliff gives a landing of main in timber's publish, which the workflow `release` runs through timber's action, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows

- **WHEN** the tree's workflows and scripts are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, and `.github/workflows/` holds `pages.yml` and `release.yml` alone

## ADDED Requirements

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone, with one job, `publish`, granted `contents: write`, `id-token: write` and `packages: write`, one run at a time and none cancelled. Its one step SHALL be `boomdrivedev/timber-action@v1`, given `vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no step SHALL run a command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** it runs on a push to `main` and on no other event, its own `permissions` are `contents: read`, its one job `publish` is granted `contents: write`, `id-token: write` and `packages: write` in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, and no line holds `run:`

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/millpond/.github/workflows/release.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main` (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** its `signers` table holds `main` alone, with `workflow = "https://github.com/boomdrivedev/millpond/.github/workflows/release.yml@refs/heads/main"` and `kinds = ["provenance", "promotion"]`, and its `acceptance.require` is one entry, of the kind `provenance` and the signers `["main"]`

#### Scenario: The workflow at the signer's listing

- **WHEN** `git ls-files` lists `.github/workflows/`
- **THEN** it lists `.github/workflows/release.yml`, the file that the signer `main` lists
