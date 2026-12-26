{
  description = "OpenWGT: an open engine for Maxis' Widget Workshop, with its own graphics, sounds and data";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  # The package built in two steps, the dependencies on their own: a
  # change to OpenWGT's own code builds only its four crates again.
  inputs.crane.url = "github:ipetkov/crane";

  outputs =
    {
      self,
      nixpkgs,
      crane,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # What the window, the GPU and the sound load at run time (winit,
      # wgpu and cpal open them themselves, so they must be on the path).
      runtimeLibs =
        pkgs: with pkgs; [
          wayland
          libxkbcommon
          vulkan-loader
          libGL
          alsa-lib
          libx11
          libxcursor
          libxi
          libxrandr
        ];

      # The package and its checks, from what the build reads: the
      # workspace's crates (the packs inside them) and its lints.
      builds = forAll (
        pkgs:
        let
          craneLib = crane.mkLib pkgs;
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./clippy.toml
              ./rustfmt.toml
              ./crates
            ];
          };
          # The tests read the docs, the example scripts and the tools'
          # data too (the API's list in docs/scripting.md, tools/compare's
          # scripts, the packs' sources).
          testSrc = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./clippy.toml
              ./rustfmt.toml
              ./crates
              ./docs
              ./examples
              ./tools
            ];
          };
          common = {
            inherit src;
            inherit (craneLib.crateNameFromCargoToml { cargoToml = ./crates/openwgt/Cargo.toml; }) pname version;
            strictDeps = true;
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [ pkgs.alsa-lib ];
          };
          # Every crate the workspace depends on, built once: cached until
          # Cargo.lock changes.
          cargoArtifacts = craneLib.buildDepsOnly common;
        in
        {
          package = craneLib.buildPackage (
            common
            // {
              inherit cargoArtifacts;
              cargoExtraArgs = "--locked -p openwgt";
              # (the tests are a check of their own)
              doCheck = false;
              nativeBuildInputs = common.nativeBuildInputs ++ [ pkgs.makeWrapper ];
              # the desktop's menu entry and icon, as the .deb has them
              postInstall = ''
                install -Dm644 crates/openwgt/res/openwgt.desktop $out/share/applications/openwgt.desktop
                install -Dm644 crates/openwgt/res/icon.png $out/share/icons/hicolor/512x512/apps/openwgt.png
                for n in 16 32 48 64 128 256; do
                  install -Dm644 crates/openwgt/res/hicolor/''${n}x''${n}.png $out/share/icons/hicolor/''${n}x''${n}/apps/openwgt.png
                done
              '';
              postFixup = ''
                wrapProgram $out/bin/openwgt \
                  --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}
              '';
              meta = {
                description = "An open engine for Widget Workshop, with its own graphics, sounds and data";
                homepage = "https://gustavn.se/openwgt";
                license = pkgs.lib.licenses.agpl3Plus;
                mainProgram = "openwgt";
              };
            }
          );
          # The tests that need the CD skip themselves without it.
          tests = craneLib.cargoTest (
            common
            // {
              inherit cargoArtifacts;
              src = testSrc;
              cargoTestExtraArgs = "--workspace";
            }
          );
          clippy = craneLib.cargoClippy (
            common
            // {
              inherit cargoArtifacts;
              # (--all-targets: the tests too, with what they read)
              src = testSrc;
              cargoClippyExtraArgs = "--workspace --all-targets -- -D warnings";
            }
          );
        }
      );
    in
    {
      packages = forAll (pkgs: {
        default = builds.${pkgs.stdenv.hostPlatform.system}.package;
      });

      # nix flake check: the build, the tests and clippy.
      checks = forAll (pkgs: {
        inherit (builds.${pkgs.stdenv.hostPlatform.system}) package tests clippy;
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            rust-analyzer
            pkg-config
            alsa-lib
            # tools/opengfx and tools/opensfx
            (python3.withPackages (p: [
              p.pillow
              p.numpy
              p.scipy
            ]))
            # the browser build (tools/build-web.sh): the CLI must be the
            # version crates/openwgt/Cargo.toml pins
            # (nixpkgs doesn't have it as a package yet)
            (buildWasmBindgenCli rec {
              src = fetchCrate {
                pname = "wasm-bindgen-cli";
                version = "0.2.131";
                hash = "sha256-Yd6yWYGO9K0GapVloCYjBDmGPNhjQ4GjwfguNRld5pI=";
              };
              cargoDeps = rustPlatform.fetchCargoVendor {
                inherit src;
                inherit (src) pname version;
                hash = "sha256-Loul5MW8UXz7aZ9CMRUAqIhjeqxedHDc4tMFcZFhZME=";
              };
            })
            # its TypeScript glue (npm ci, then tsc)
            nodejs
            lld
            # the CD image's files, the comparison VM
            fontconfig
            libarchive
            qemu
          ];
          # QuickJS (scripts in JavaScript) in the browser build: a clang
          # that targets wasm32 (unwrapped: the wrapper adds the host's
          # flags) and an archiver that indexes wasm objects.
          CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
          AR_wasm32_unknown_unknown = "${pkgs.llvmPackages.llvm}/bin/llvm-ar";
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (runtimeLibs pkgs);
          # tools/opengfx finds DejaVu and Liberation with fc-match.
          FONTCONFIG_FILE = pkgs.makeFontsConf {
            fontDirectories = with pkgs; [
              dejavu_fonts
              liberation_ttf
            ];
          };
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });

      formatter = forAll (pkgs: pkgs.nixfmt);
    };
}
