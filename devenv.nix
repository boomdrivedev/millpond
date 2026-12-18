{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto from its own release build: nixpkgs trails it by minor versions or
  # more. Linux takes the static musl build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # The application toolchain .prototools pins (moon, Rust and bun), on
  # PATH: what the shell activates, and what a git hook, which runs outside
  # any shell a session opened, activates for itself. proto's home is this
  # repository's, in the git common dir so every worktree shares it, and
  # only this repository's pins are read. proto's bun puts bun's own folder
  # of global packages, ~/.bun/bin, on PATH beside the pinned bun, where a
  # user's global packages, an older moon among them, would shadow the
  # pinned tools, so the shell drops that folder again, as sluice's does.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -Fvx "''${BUN_INSTALL:-$HOME/.bun}/bin" | paste -sd: -)"
    export PATH
  '';

  # Vale checks the site's prose (.vale.ini, styles/Millpond). From its own
  # release: nixpkgs trails it. Bump the version and the four hashes from
  # the release's checksums file.
  valeVersion = "3.24.0";
  valeAssets = {
    aarch64-darwin = {
      os = "macOS_arm64";
      sha256 = "87b513f26499f6657c15cf7175ba5b058a7c1ff2bb2d4e07265db2dd43451e44";
    };
    x86_64-darwin = {
      os = "macOS_64-bit";
      sha256 = "eeb39e86f1daac27cc2a77fef3af1824d50559bdc22329fb25fb921c80c79472";
    };
    aarch64-linux = {
      os = "Linux_arm64";
      sha256 = "104cbd349279e50c4cb40adb70adf345d93cc4a3a0191f9e68bdccb97086b582";
    };
    x86_64-linux = {
      os = "Linux_64-bit";
      sha256 = "867534ddb678abca7f214bc4706ead0922bd5252ffe8035fc227013f66c8b214";
    };
  };
  # treefmt's rustfmt: the pinned toolchain's.
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    text = ''
      ${activate}
      exec rustfmt "$@"
    '';
  };

  valeAsset = valeAssets.${pkgs.stdenv.hostPlatform.system};
  vale = pkgs.stdenvNoCC.mkDerivation {
    pname = "vale";
    version = valeVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/errata-ai/vale/releases/download/v${valeVersion}/vale_${valeVersion}_${valeAsset.os}.tar.gz";
      inherit (valeAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 vale $out/bin/vale";
  };

  # Allium's checker, run by models:typecheck over the design models
  # (models/). From its own release: nixpkgs holds none. Bump the version
  # and the four hashes from the release's assets' digests.
  alliumVersion = "3.7.2";
  alliumAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "3de3acfbc7874d92c63ce4fbb92ff4333348743471b885ed15318e9401f6fc36";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "15bf4e8e46fb76634572a03b90b9ccb7c53bb3a05db8cbd5080634c783911393";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-gnu";
      sha256 = "6a21afc1347bfcdb82e566ddf696e1e0b5aa56fe4acbc3428bd29f33c00a2465";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-gnu";
      sha256 = "f299548d8401a761ea5059abd202d1918da4c4ec445dc6c62db287755bf961da";
    };
  };
  alliumAsset = alliumAssets.${pkgs.stdenv.hostPlatform.system};
  allium = pkgs.stdenvNoCC.mkDerivation {
    pname = "allium";
    version = alliumVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/juxt/allium-tools/releases/download/v${alliumVersion}/allium-${alliumAsset.target}.tar.gz";
      inherit (alliumAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 allium $out/bin/allium";
  };

  # cargo-deny, which root:licenses runs over the license of each crate
  # millpond's build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build,
  # pinned by devenv.lock and asserted to be this version, the one boom's
  # tree pins (tools-at-their-pinned-versions).
  cargoDenyVersion = "0.20.2";
  cargoDeny =
    assert pkgs.cargo-deny.version == cargoDenyVersion;
    pkgs.cargo-deny;

  # bun, which builds the site: nixpkgs' build, pinned by devenv.lock and
  # asserted to be the version that .prototools names. .prototools is the
  # one file that names bun's version, and the pool's proto installs it
  # from there, so the shell and the pool run one bun. A move of
  # devenv.lock to another bun moves it (tools-at-their-pinned-versions).
  bunVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).bun;
  bun =
    assert lib.assertMsg (
      pkgs.bun.version == bunVersion
    ) "nixpkgs' bun is ${pkgs.bun.version}, and .prototools names bun ${bunVersion}";
    pkgs.bun;
in
{
  # The system tools are this file's, pinned by devenv.lock; moon is
  # .prototools', with Rust and bun, installed by the millpond:proto:install
  # task on entering the shell and activated by enterShell. The site's tools
  # are bun, at the version .prototools names, and Playwright with the one
  # browser it drives, from Nix, for the site's screenshots
  # (site/scripts/shots.mjs).
  packages = [
    pkgs.git
    pkgs.jq
    proto
    vale
    allium
    cargoDeny
    bun
    pkgs.playwright-test
    # bindgen's hook gives the build script of libsqlite3-sys nixpkgs'
    # libclang and its C headers (LIBCLANG_PATH, BINDGEN_EXTRA_CLANG_ARGS).
    # LiveStore's crates, at the revision weir's workspace names, turn on
    # rusqlite's `session` feature, which turns on libsqlite3-sys's
    # `buildtime_bindgen`: bindgen runs at each build, and on Linux it
    # would find the host's libclang, which cannot load under the shell's
    # loader. flume's shell takes it alike.
    pkgs.rustPlatform.bindgenHook
  ];

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # The folder of the published schemas at the commit devenv.yaml pins,
  # read only in the Nix store, as weir's shell reads its own: the store's
  # events are its stores/millpond/, from which weir's generator writes
  # src/events/ (a-tool-builds-each-schema-only-from-its-pinned-set). The
  # pinned commit is the set that production speaks, whose marks.json
  # marks stable each version that millpond writes.
  env.MILLPOND_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # The commit hooks' config (.pre-commit-config.yaml) is linked at the top of
  # the worktree, as devenv's files task links it on `devenv shell`: the
  # script `devenv print-dev-env` prints runs enterShell and none of the
  # tasks, and a place is made ready by sourcing that script, so a place's
  # first commit passes the shared hooks before anyone enters its shell. A
  # file of the user's own there is left as devenv leaves it.
  #
  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them. The rest of .moon/cache records the
  # checkout's absolute paths and stays its own.
  enterShell = ''
    if _hooks_root="$(git rev-parse --show-toplevel 2>/dev/null)"; then
      _hooks_config="$_hooks_root/${config.git-hooks.configPath}"
      if [ -L "$_hooks_config" ] || [ ! -e "$_hooks_config" ]; then
        ln -sfn ${config.git-hooks.configFile} "$_hooks_config"
      fi
    fi
    unset _hooks_root _hooks_config
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH too: this repository's,
      # beside proto's, so no moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    ${activate}
  '';

  # rustup's proxies, which moon puts first on a task's PATH (~/.cargo/bin),
  # run the Rust .prototools pins, not the host's rustup default: a pin
  # other than that default is otherwise found outside its pin
  # (tools-at-their-pinned-versions), as weir's shell does. The version is
  # read from .prototools, which stays the one file that names it.
  env.RUSTUP_TOOLCHAIN = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;

  # The versions .prototools lists, installed on entering the shell, before
  # enterShell activates them. A task, not part of enterShell: the script
  # `devenv print-dev-env` prints holds enterShell and none of the tasks, so
  # a check run sourcing it never installs.
  tasks."millpond:proto:install" = {
    exec = ''
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [ "devenv:enterShell" ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
    programs.rustfmt.package = rustfmt;
  };

  scripts.prose = {
    description = "The site's prose, checked by Vale (.vale.ini)";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      vale site/src/content/docs README.md "$@"
    '';
  };
  scripts.check-fast = {
    description = "Every check-fast task: moon run :#check-fast";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      moon run ':#check-fast' "$@" </dev/null
    '';
  };
  scripts.site-build = {
    description = "The site, built into site/dist: moon run site:build";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      moon run site:build "$@" </dev/null
    '';
  };
  scripts.site-shots = {
    description = "Screenshots of the built site at phone and desktop widths, in both themes";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun scripts/shots.mjs "$@"
    '';
  };
  # The floor under every commit, installed into the common hooks directory
  # on `devenv shell`. convco refuses a message that is not a conventional
  # commit (.versionrc).
  git-hooks.hooks = {
    convco = {
      enable = true;
      settings.configPath = ".versionrc";
    };
    treefmt.enable = true;
  };

  # devenv 2.4 installs the hook with an absolute config path into the hooks
  # directory every worktree shares; a plain `prek install` writes no path,
  # and prek reads the config at the top of the worktree the commit is in.
  # Remove this once devenv installs without the absolute path
  # (cachix/devenv#3270).
  tasks."devenv:git-hooks:install".exec = lib.mkForce ''
    set -euo pipefail
    hooks="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-path hooks)"
    for type in pre-commit commit-msg; do
      if ! grep -q 'File generated by prek' "$hooks/$type" 2>/dev/null || grep -q -- '--config=' "$hooks/$type"; then
        ${lib.getExe config.git-hooks.package} install --force -t "$type"
      fi
    done
  '';

  # A new place's first commit, made before anyone enters its shell: in an
  # empty repository holding the files the hooks read, the script `devenv
  # print-dev-env` prints for this checkout is sourced, as a place is made
  # ready, and commits are made through prek's hooks installed as above. The
  # hooks find their config: a message convco refuses is refused, and a
  # conventional one lands.
  scripts.hooks = {
    description = "A new place commits through the shared hooks before its shell is entered";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      tmp="$(mktemp -d)"
      trap 'rm -rf "$tmp"' EXIT
      if ! env -i HOME="$HOME" PATH="$PATH" TMPDIR="''${TMPDIR:-/tmp}" \
        devenv print-dev-env >"$tmp/toolchain" 2>"$tmp/toolchain.log"; then
        cat "$tmp/toolchain.log" >&2
        exit 1
      fi
      mkdir "$tmp/place"
      cp devenv.nix treefmt.nix .versionrc "$tmp/place/"
      cd "$tmp/place"
      env -i HOME="$HOME" PATH="$PATH" TMPDIR="''${TMPDIR:-/tmp}" \
        GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 \
        bash -c '
          git init -q
          source "$1" >/dev/null 2>&1
          set -euo pipefail
          export PREK_HOME="$2"
          "$3" install -q -t pre-commit -t commit-msg
          git add devenv.nix treefmt.nix .versionrc
          commit() { git -c user.name=millpond -c user.email=millpond@localhost commit -q -m "$1"; }
          if commit "update" 2>/dev/null; then
            echo "hooks: a message convco refuses was committed" >&2
            exit 1
          fi
          commit "chore: a new place commits"
        ' hooks "$tmp/toolchain" "$tmp/prek" ${lib.getExe config.git-hooks.package}
    '';
  };
}
