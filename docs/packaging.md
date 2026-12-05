# Packaging Tiselius

Tiselius ships as native packages for the three desktop platforms. The root
`Makefile` drives every build; packaging metadata lives in `Cargo.toml`.

| Platform        | Tool          | Metadata                        | Output                                  | Build host |
| --------------- | ------------- | ------------------------------- | --------------------------------------- | ---------- |
| Debian/Ubuntu   | `cargo-deb`   | `[package.metadata.deb]`        | `target/debian/tiselius_<ver>_<arch>.deb` | Linux    |
| macOS           | `cargo-bundle` + `hdiutil` | `[package.metadata.bundle]` | `dist/tiselius-<ver>.dmg` (`.app` under `target/release/bundle/osx/`) | macOS |
| Windows         | `cargo build` + zip | — (native build)          | `dist/tiselius-windows-x64.zip`         | Windows (or cross) |

Each package is essentially just the `tiselius` binary plus desktop integration.
A Slint app on the default (winit + femtovg/Skia) backend needs no runtime files
bundled beyond the executable; on Linux it links the usual font stack
(`libfontconfig1`, `libfreetype6`) and dlopens the display libraries at runtime.

## One-time tooling

```sh
cargo install cargo-deb cargo-bundle
```

`cargo-deb` is only needed on Linux, `cargo-bundle` only on macOS. Regenerating
the icon PNGs from `assets/icon.svg` (via `make icons`) needs ImageMagick.

## Everyday targets

```sh
make            # help (default target)
make build      # debug build of the workspace
make release    # optimized build of the app
make run        # run the app
make test       # cargo test
make check      # cargo check
make clippy     # cargo clippy -D warnings
make fmt        # cargo fmt --all
make clean      # cargo clean + rm -rf dist/
```

## Debian / Ubuntu (`.deb`)

```sh
make package-linux     # (alias: make deb)
```

This builds the release binary, then runs `cargo deb -p tiselius --no-build`
and copies the result into `dist/`. The metadata in `Cargo.toml` installs:

- `/usr/bin/tiselius`
- `/usr/share/applications/tiselius.desktop`
- `/usr/share/icons/hicolor/{scalable,256x256,128x128}/apps/tiselius.*`
- a `postinst`/`postrm` (from `packaging/deb/`) that refresh the desktop and
  icon caches.

Dependencies are resolved automatically from the ELF (`$auto` ⇒ `libc6`,
`libfontconfig1`, …). `libxkbcommon0` is added explicitly because the winit
backend `dlopen`s it (so it never appears in `ldd`); the X11/Wayland client
libraries are `Recommends`, since only one display stack is needed at a time.

Inspect a build with `dpkg-deb --info` / `dpkg-deb --contents`.

For a manual (non-packaged) system install there is also `make install`
/ `make uninstall` (honours `PREFIX` and `DESTDIR`).

## macOS (`.app` / `.dmg`)

Must run on macOS.

```sh
make osx-app        # build target/release/bundle/osx/Tiselius.app
make package-macos  # build the .app and wrap it in dist/tiselius-<ver>.dmg
```

`cargo-bundle` reads `[package.metadata.bundle]`, generates `AppIcon.icns` from
the `assets/icon-*.png` set, and writes `Info.plist`. `make dmg` then calls
`hdiutil` to produce a compressed `.dmg`. On non-macOS hosts these targets no-op
with an explanatory message.

The icon PNGs must be 8-bit RGBA: cargo-bundle's icns encoder rejects 16-bit
PNGs ("unsupported ColorType: Rgba16"). `make icons` writes `PNG32:` for this
reason; check with `file assets/icon-*.png` if you render them another way.

The bundle is **unsigned / un-notarized**, so Gatekeeper will warn on first run.
For distribution, sign and notarize afterwards:

```sh
codesign --deep --force --options runtime \
  --sign "Developer ID Application: <NAME> (<TEAMID>)" \
  target/release/bundle/osx/Tiselius.app
xcrun notarytool submit ...
```

`cargo-bundle` builds a single-architecture `.app`. For a universal binary,
build both `x86_64-apple-darwin` and `aarch64-apple-darwin`, `lipo` them, and
substitute the fat binary into the bundle (follow-up work).

## Windows (`.exe` / zip)

Native on a Windows host (this is what CI does):

```sh
make package-windows      # -> dist/tiselius-windows-x64.zip
```

Cross-compiling from Linux is possible but not guaranteed (the Skia backend and
mingw can be fiddly):

```sh
rustup target add x86_64-pc-windows-gnu
make package-windows WIN_TARGET=x86_64-pc-windows-gnu
```

For a real installer, `cargo install cargo-wix` (WiX/MSI) or NSIS can wrap the
`.exe`; the zip is the minimal distributable and matches the CI artifact.

## Umbrella target

```sh
make package     # (alias: make dist)
```

Builds whatever the current host supports (`.deb` on Linux, `.dmg` on macOS,
zip on Windows) and notes that the other platforms must be built on their native
OS or in CI. Safe to run anywhere.

## Continuous integration & releases

`.github/workflows/build-artifacts.yml` mirrors the workflow structure from the
sibling `traceanalyzer` project:

1. **release-preflight** — on a `v*` tag, verifies the tag matches the
   `Cargo.toml` version.
2. **checks** — `cargo fmt --check`, `cargo clippy -D warnings`,
   `cargo test` on Linux.
3. **windows-exe / linux-deb / macos-app** — build the per-OS artifact on the
   matching runner and upload it.
4. **release** — on a `v*` tag, gather all artifacts and publish a GitHub
   Release with the `.zip`, `.deb`, and `.dmg` attached.

Cut a release by tagging a version that matches `Cargo.toml`:

```sh
git tag v0.1.0
git push origin v0.1.0
```
