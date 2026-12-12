{ lib, ... }:
{
  # A tracked file no formatter claims and no exclude names fails the check:
  # a new file type is decided in the change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason.
  settings.excludes = [
    # Prose: the README and the site's pages are Vale's (`prose`), and no
    # formatter here rewraps prose.
    "*.md"
    "*.mdx"
    # Written by devenv and bun in their own layouts.
    "*.lock"
    # millpond's two licenses, each license's text as its steward gives
    # it, with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # Lists in gitignore syntax, Vale's own configuration and its word
    # lists, which no formatter reads.
    ".gitignore"
    ".worktreeinclude"
    ".vale.ini"
    "styles/config/vocabularies/**"
    # The site is its own project, held to its build (site/moon.yml), and
    # the README's diagram is written from it (`bun run readme-diagram`).
    "site/**"
    "docs/diagrams/**"
    # The store's events, the Rust weir's generator writes from schema/,
    # which millpond:schema-generated compares byte for byte with what weir
    # writes, so no formatter rewrites it.
    "crates/millpond/src/events/**"
    # Each input's table of wrong cases, read as written, a malformed file
    # among them, and the snapshots insta writes of their answers, compared
    # byte for byte (wrong-input-is-one-table-of-cases-for-each-input).
    "crates/millpond/src/**/wrong/**"
    "crates/millpond/src/**/snapshots/*.snap"
    # Build outputs and caches.
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
    # The design models, in Allium: Allium has no formatter; models:typecheck
    # runs its checker over each model.
    "*.allium"
  ];

  # The crate's Rust, with the pinned toolchain's rustfmt (devenv.nix).
  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";

  # The store's schema, schema/**/*.json: Biome lays out its JSON, as
  # boom's and timber's trees do. millpond:schema-generated is its lint,
  # since weir reads the schema whole and refuses one it does not take.
  programs.biome.enable = true;
  programs.biome.formatCommand = "format";
  programs.biome.settings.formatter = {
    indentStyle = "space";
    indentWidth = 2;
    lineWidth = 100;
  };
  settings.formatter.biome.includes = lib.mkForce [ "*.json" ];

  # Cargo.toml, the crate's and every other TOML file.
  programs.taplo.enable = true;

  # The release's scripts (set-version.sh, check-versions.sh,
  # check-release.sh): shellcheck lints them, then shfmt lays them out, as
  # boom's treefmt.nix does.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # .prototools is TOML and .versionrc convco's YAML, under names with no
  # extension.
  settings.formatter.taplo.includes = [
    "*.toml"
    ".prototools"
  ];
  programs.yamlfmt.enable = true;
  settings.formatter.yamlfmt.includes = [
    ".versionrc"
    # OpenSpec's configuration (openspec/config.yaml).
    "openspec/*.yaml"
  ];
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
}
