# Tasks

Work in the place on `fix/main--millpond-releases-each-landing-as-boom-does`,
cut from `main` at `31bd37b`. Every command runs inside the devenv
shell. Files are taken from boomdrivedev/boom at `c2e8baa3`, and each
opening comment names that revision, sluice's `b6c30e78` that boom's
names, and what differs for millpond. Each commit cites
`a-release-tags-a-release-commit-off-main`. No tag is made, nothing is
pushed and no workflow is run by hand: the release comes from the
landing.

## 1. The files that carry the version

- [x] 1.1 Add `set-version.sh`, boom's, for `Cargo.toml`'s `[workspace.package]` `version` and `Cargo.lock`'s entry for `millpond`, the package with no `source`, with `--files` listing the two; and `check-versions.sh`, boom's, holding each to `0.0.0` and, on scratch copies under `SLUICE_TMP` else `TMPDIR`, the writer to `98.76.54` written and nothing else changed, `0.98` refused, and a `Cargo.toml` with no version refused naming it, each refusal leaving every file as it was (design 2). Add `root:versions` to `moon.yml`, its inputs the two files and both scripts. Check: `moon run root:versions`.
- [x] 1.2 Give the shell scripts their formatter: shellcheck, then shfmt with an indent of 2, in `treefmt.nix`, as boom's (design 6). Check: `moon run root:format`.

## 2. The release workflow

- [x] 2.1 Add `cliff.toml`, boom's, its addresses `https://github.com/boomdrivedev/millpond`. Check: `nix shell --inputs-from . nixpkgs#git-cliff -c git-cliff --unreleased --bumped-version` answers `v0.2.0` (design 7).
- [x] 2.2 Add `.github/workflows/release.yml`, boom's: `landing`, `version`, `binaries` and `release` in the concurrency group `release`. Its binaries job installs the Rust of `.prototools` with the target and sets `RUSTUP_TOOLCHAIN` (design 4), runs `sh set-version.sh "${TAG#v}"`, `cargo build --release --locked -p millpond --target "$TARGET"`, and holds the binary's `--version` to `millpond revision $(git rev-parse HEAD), built by $(rustc -V) for $TARGET` (design 3), archiving `millpond-<system>.tar.gz`. Check: `treefmt --ci .github/workflows/release.yml`, and the binaries job's steps run by hand for `aarch64-apple-darwin` in a scratch clone at `31bd37b`, with no devenv, give a binary whose `--version` is the line the job holds it to.
- [x] 2.3 Add `check-release.sh`, boom's, for the binary `millpond` and its test of the landing, failing a workflow that names `MILLPOND_REVISION` or `--impure` (design 5); and `root:release` in `moon.yml`, its inputs the workflow and the script. Check: `moon run root:release`, and on scratch copies of the workflow it fails a binaries job with no test of `--version`, a `MILLPOND_REVISION`, a Linux target that is not musl, and a push of a branch.

## 3. What the repository says of it

- [x] 3.1 `Cargo.toml`'s comment names `set-version.sh` and the release workflow; `README.md` says how a machine installs a release and lists the workflow and scripts; `CLAUDE.md` says that each landing with a new version is released. Check: `moon run root:prose`.
- [x] 3.2 Propose to Boom the decision that millpond is released as boom is, with its binary naming the landing it was built from and the Rust of `.prototools`, citing the claims above. Check: `boom show millpond-is-released-as-boom-is` gives `8f73c46a78e3` proposed.

## 4. The spec

- [x] 4.1 `release-version` as this change gives it. Check: `openspec validate millpond-releases-each-landing-as-boom-does --strict`.
