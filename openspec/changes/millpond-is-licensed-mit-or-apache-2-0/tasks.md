# Tasks

Every command runs inside `devenv shell` or through sluice, as written.
A task is done once the check it names passes, run as it names it.

## 1. The licenses and the manifests

- [ ] 1.1 `LICENSE` moves to `LICENSE-MIT`, whose copyright line reads `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name in place of `LICENSE`. Check: `sluice exec main -- moon run root:format`.
- [ ] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, which the crate takes with `license.workspace = true`; the `meta.license` of the flake's `millpond` lists `pkgs.lib.licenses.mit` and `pkgs.lib.licenses.asl20`; `site/package.json` states `MIT OR Apache-2.0`. Check: `sluice exec main -- moon run millpond:typecheck root:format site:build`.

## 2. The licenses of millpond's crates

- [ ] 2.1 devenv.nix puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build. Check: `devenv shell -- cargo deny --version` prints `cargo-deny 0.20.2`.
- [ ] 2.2 `deny.toml` lists boom's licenses, reads every target and every feature, and clarifies each of LiveStore's crates to Apache-2.0 by its repository's `LICENSE`; `root:licenses` runs `cargo deny --locked --workspace --config deny.toml check licenses` with `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's `Cargo.toml` among its inputs, tagged `check-fast` and `check-static`. Check: `sluice exec main -- moon run root:licenses` passes, and `devenv shell -- cargo deny --locked --workspace --config <copy> check licenses` fails with a copy of `deny.toml` whose list has no `Unicode-3.0`, and with a copy that clarifies no LiveStore crate.

## 3. The words

- [ ] 3.1 The README's license section names the two licenses and MadSwan LLC; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; `CLAUDE.md` and `.moon/workspace.yml` name `root:licenses` among the static tasks. Check: `sluice exec main -- moon run root:format root:prose`; the Markdown is read by hand (`no-task-reads-markdown@a25dda6425d7`).

## 4. The change whole

- [ ] 4.1 Validate the change. Check: `devenv shell -- openspec validate millpond-is-licensed-mit-or-apache-2-0 --strict`.
- [ ] 4.2 Run the gate's checks and the root's other tasks. Check: `sluice exec main` and `sluice exec main -- moon run root:versions root:release root:hooks`.
