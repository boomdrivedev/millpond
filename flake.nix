# millpond as a nix package, for `nix profile install github:boomdrivedev/millpond`
# and for a host's configuration. The development shell is devenv's
# (devenv.nix). Rust is the version .prototools names, so the release is
# built by the compiler the checks ran with. The package's version is the
# tree's, Cargo.toml's [workspace.package]: 0.0.0 on main, and the
# release's at a release's tag. The binary says the revision it was built
# from, which this gives it, and the build that made it. Its records are
# events of the drive's store, and it asks sluice, not git, where a
# place's work landed, so the package puts neither recutils nor git on
# its PATH.
{
  description = "millpond: the inbox for events that should change a repository's work";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;
      workspace = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package;
      revision = self.rev or self.dirtyRev or "unknown";
    in
    {
      packages = forAll (
        pkgs:
        let
          rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
          platform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };
        in
        rec {
          millpond = platform.buildRustPackage {
            pname = "millpond";
            inherit (workspace) version;
            env.MILLPOND_REVISION = revision;
            src = self;
            cargoLock = {
              lockFile = ./Cargo.lock;
              allowBuiltinFetchGit = true;
            };
            cargoBuildFlags = [
              "-p"
              "millpond"
            ];
            # bindgen's libclang and C headers from nixpkgs, on Linux alone,
            # as sluice's package takes them. LiveStore's crates turn on
            # rusqlite's `session` feature, which turns on libsqlite3-sys's
            # `buildtime_bindgen`, so bindgen runs at each build, and in the
            # sandbox on Linux it finds no libclang without the hook.
            nativeBuildInputs = pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              platform.bindgenHook
            ];
            # SQLite built from its crate's own source, as a cargo build in
            # the devenv shell builds it, as boom's package does:
            # libsqlite3-sys's bundled SQLite, which rusqlite's `bundled`
            # feature asks for. nixpkgs' cargoSetupHook sets the variable to
            # 1 before configure, to take a system SQLite that this package
            # does not give, so it is set to 0 after it. No crate of the
            # build links AWS-LC.
            postConfigure = ''
              export LIBSQLITE3_SYS_USE_PKG_CONFIG=0
            '';
            # The tests run in the devenv shell, through moon.
            doCheck = false;
            meta = {
              description = "The inbox for events that should change a repository's work";
              homepage = "https://github.com/boomdrivedev/millpond";
              license = [
                pkgs.lib.licenses.mit
                pkgs.lib.licenses.asl20
              ];
              mainProgram = "millpond";
            };
          };
          default = millpond;
        }
      );
    };
}
