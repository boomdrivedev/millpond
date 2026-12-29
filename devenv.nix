{
  pkgs,
  lib,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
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

  # In the git common dir, so every worktree shares one proto home.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto's bun puts ~/.bun/bin on PATH, whose global packages would shadow the
  # pinned tools, so it is dropped again.
  activateTools = ''
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -Fvx "''${BUN_INSTALL:-$HOME/.bun}/bin" | paste -sd: -)"
    export PATH
  '';
  activate = ''
    ${protoHome}
    ${activateTools}
  '';

  # nixpkgs trails OpenSpec, and check-openspec runs the openspec on PATH. To
  # bump: the version, then each hash from the mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # nixpkgs trails Vale. To bump: the version, and the four hashes from the
  # release's checksums file.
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

  # The pinned toolchain's rustfmt, for treefmt. proto's home is PROTO_HOME
  # where it is set: root:format sets it, since it runs treefmt in a copy of the
  # tree that is no git repository.
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    text = ''
      if [ -z "''${PROTO_HOME:-}" ]; then
        ${protoHome}
      fi
      ${activateTools}
      exec rustfmt "$@"
    '';
  };

  # The reader that flume reads a kind with, which plugin:test runs, at weir's
  # v0.9.0. To bump: the revision, then each hash from the mismatch the build
  # reports.
  weirRevision = "3907b073f1e2cd7fe52b1a5a6b0a511b19d90f18";
  weir = pkgs.rustPlatform.buildRustPackage {
    pname = "weir";
    version = weirRevision;
    src = pkgs.fetchFromGitHub {
      owner = "boomdrivedev";
      repo = "weir";
      rev = weirRevision;
      hash = "sha256-n8br4RyyFM3d0N93jy4IzmnrUb1T8E10JVsQ3bVW9XU=";
    };
    cargoHash = "sha256-sV68pAl5jnjoqENEHKCMng0G2RJkSawyTAtRIGJ4smM=";
    env.WEIR_REVISION = weirRevision;
    cargoBuildFlags = [
      "--package"
      "weir"
    ];
    doCheck = false;
    meta.mainProgram = "weir";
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

  # nixpkgs holds no Allium. To bump: the version, and the four hashes from the
  # release's assets' digests.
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

  # nixpkgs' builds, as devenv.lock gives them, are asserted to be the versions
  # named here and in .prototools, so a lock that moves one fails to evaluate.
  cargoDenyVersion = "0.20.2";
  cargoDeny =
    assert pkgs.cargo-deny.version == cargoDenyVersion;
    pkgs.cargo-deny;

  gitCliffVersion = "2.14.1";
  gitCliff =
    assert pkgs.git-cliff.version == gitCliffVersion;
    pkgs.git-cliff;

  bunVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).bun;
  bun =
    assert lib.assertMsg (
      pkgs.bun.version == bunVersion
    ) "nixpkgs' bun is ${pkgs.bun.version}, and .prototools names bun ${bunVersion}";
    pkgs.bun;
in
{
  packages = [
    pkgs.git
    pkgs.jq
    proto
    vale
    allium
    cargoDeny
    gitCliff
    openspec
    weir
    pkgs.biome
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    bun
    pkgs.playwright-test
    # LiveStore's crates run bindgen at each build. On Linux it would find the
    # host's libclang, which cannot load under the shell's loader.
    pkgs.rustPlatform.bindgenHook
  ];

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # weir's generator writes the crate's src/events/ from its stores/millpond/.
  env.MILLPOND_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  enterShell = ''
    # moon's task archives are shared by every worktree; the rest of .moon/cache
    # records the checkout's absolute paths and stays its own.
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH: this repository's, so no
      # moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    ${activate}
  '';

  # moon puts rustup's proxies first on a task's PATH, and they would run the
  # host's default Rust.
  env.RUSTUP_TOOLCHAIN = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;

  # moon's maker has a new name, and the plugins of moon and proto come from
  # there. Remove each line once the version pinned asks titon by itself: moon's
  # in .prototools, proto's above.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # A task, not enterShell, so a check run that sources enterShell installs
  # nothing.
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
}
