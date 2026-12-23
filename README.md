# SigmaOS-apt-ftparchive

`apt-ftparchive`-inspired Debian repository index generator for SigmaOS —
builds `Packages` indices from `.deb` files and `Release` checksum files,
with sorted deb822 stanzas and dpkg version ordering.

- **Category:** Package Management
- **Engine:** package_manager
- **Language:** Rust

## Usage

```sh
apt-ftparchive packages DIR [-o OUT]   # build Packages index from *.deb files
apt-ftparchive release  DIR [-o OUT]   # build Release checksums for Packages* files
```

`packages` walks `DIR` recursively for `*.deb` files, extracts each
package's control fields, sorts stanzas by package name then dpkg
version order, and writes a `Packages` index. `release` scans the
directory for `Packages*`/`Sources` index files and emits a `Release`
file with a `SHA256` checksum section (plus `Origin`/`Label`/`Suite`/
`Codename`/`Architectures`/`Components` headers) — the metadata
`apt-get update` verifies before trusting an archive.

## Library

`src/lib.rs` exposes the index model (`Deb`, stanza rendering,
`deb_version_cmp` — the dpkg epoch/upstream/revision comparator, kept
consistent with `SigmaOS-reprepro` and `SigmaOS-changelog`) for reuse
by other SigmaOS packaging components.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-apt-ftparchive_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS
Debian overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-apt-ftparchive` — deliberately **not**
`/usr/bin/apt-ftparchive` — so it cannot collide with `apt-utils`.
`tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Tests follow AAA pattern; index output is verified against the
deb822/Release format contract.

## Debian-track readiness

Ships as `sigmaos-apt-ftparchive` in the `trixie-sigmaos` apt overlay —
open release gates (signed publish, HTTPS hosting, installed-system
verification) are tracked in `STATUS.md` "Debian-track readiness".

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-reprepro](https://github.com/AaryanSinghChauhan09/SigmaOS-reprepro) — full archive manager (pool/dists/indices) — reprepro-compatible Debian archive manager: reprepro.conf parser (top-level fields, Update/Pull stanzas), pool/first-letter layout, dists/ index paths, Release header model, includedeb/includedsc/includechanges pool copy + conf/override component resolution + Packages/Sources/Contents/Release index + pdiff regeneration + by-hash index copies (Packages + Release level) + GPG InRelease/Release.gpg signing (apt signed-by verified)
- [SigmaOS-pkgs-deb](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb) — overlay publish pipeline
- [SigmaOS-dpkg-deb](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-deb) — `.deb` archive build/inspect
