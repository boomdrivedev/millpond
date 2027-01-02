_: {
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
    # The store's events, the Rust weir's generator writes from the
    # published schemas devenv.yaml pins, which millpond:schema-generated
    # compares byte for byte with what weir writes, so no formatter
    # rewrites it.
    "crates/millpond/src/events/**"
    # Each input's table of wrong cases, read as written, a malformed file
    # among them, and the snapshots insta writes of their answers, compared
    # byte for byte (wrong-input-is-one-table-of-cases-for-each-input).
    "crates/millpond/src/**/wrong/**"
    "crates/millpond/src/**/snapshots/*.snap"
    # The table of cases that every judge of a question shares, copied byte
    # for byte (a-question-has-one-form-in-each-store-and-on-each-page).
    "crates/millpond/src/questions/cases.json"
    # sluice's own records, laid out as sluice prints them.
    "crates/millpond/src/landings/records.json"
    # Whole files of a sort, each example in them laid out as the
    # instructions of millpond/curate show it, so that the two compare by eye.
    "plugins/boomdrive/tests/examples/**"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the comments around the room for own steps, and sluice
    # then reads the workflow as one it does not write.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # The drawing of the structure: LikeC4's own formatter holds it, in
    # root:lint-structure. No formatter here reads the JSON of its settings.
    "*.c4"
    "structure/likec4.config.json"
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

  # Cargo.toml, the crate's and every other TOML file.
  programs.taplo.enable = true;

  # shellcheck lints the plugin's shell scripts, then shfmt lays them out.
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

  # .prototools is TOML, under a name with no extension.
  settings.formatter.taplo.includes = [
    "*.toml"
    ".prototools"
  ];
  programs.yamlfmt.enable = true;
  settings.formatter.yamlfmt.includes = [
    # OpenSpec's configuration (openspec/config.yaml).
    "openspec/*.yaml"
  ];
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
}
