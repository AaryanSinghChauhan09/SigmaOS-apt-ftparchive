# SigmaOS-apt-ftparchive

`apt-ftparchive`-inspired Debian repository index generator for SigmaOS —
builds `Packages` indices from `.deb` files and `Release` checksum files,
with sorted deb822 stanzas and dpkg version ordering.

## Usage

```sh
apt-ftparchive packages DIR [-o OUT]   # build Packages index from *.deb files
apt-ftparchive release  DIR [-o OUT]   # build Release checksums for index files
```

`packages` walks `DIR` recursively for `*.deb` files, extracts control
fields, sorts stanzas by package name then dpkg version order, and
writes a `Packages` index. `release` collects `Packages*`/`Sources`
files in `DIR` and emits a `Release` file with a `SHA256` checksum
section plus `Origin`/`Label`/`Suite`/`Codename`/`Architectures`/
`Components` headers.

## Library

`src/lib.rs` exposes the index model (`Deb`, stanza rendering,
`deb_version_cmp` — the dpkg epoch/upstream/revision comparator kept
consistent with `SigmaOS-reprepro` and `SigmaOS-changelog`).

## Packaging

`scripts/build-deb.sh` packs the binary as
`sigmaos-apt-ftparchive_<ver>_<arch>.deb` for the `trixie-sigmaos`
overlay; it installs as `/usr/bin/sigmaos-apt-ftparchive` — deliberately
not `/usr/bin/apt-ftparchive` — to avoid colliding with `apt-utils`.
`tests/build-deb.sh` verifies the package.

## Verification

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test
bash tests/build-deb.sh
```

## Readiness & known gaps

- Ships as `sigmaos-apt-ftparchive` in `trixie-sigmaos`; open release
  gates (signed publish, HTTPS hosting, installed-system verification)
  are in `STATUS.md` "Debian-track readiness".
- `Release` currently emits SHA256 checksums only; multi-hash
  (`MD5Sum`/`SHA1`) sections and `Packages.gz`/`Sources.gz` emission
  are candidates for parity work.

## For AI agents

- Read `.agents/skills/sigmaos-apt-ftparchive-maintenance/SKILL.md`
  before changing code, tests, manifests, or docs.
- Index stanza order must stay dpkg-correct (name, then version) —
  extend fixtures in `tests/` when touching the renderer.
- Keep `COMPONENT.toml` `next_milestone` and `STATUS.md` truthful.

## Maintenance & R&D (Debian-like stability)

- Track Debian `apt-ftparchive` stable releases and backport safe index generation semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every index stanza/field vs. Debian reference behavior, with checksum algorithm fidelity notes.
- Regression watch: run index-generation tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible Packages/Release indices (deterministic stanza ordering, `SOURCE_DATE_EPOCH`) for bit-identical repository metadata.

## See Also

- [SigmaOS-reprepro](https://github.com/AaryanSinghChauhan09/SigmaOS-reprepro) — full archive manager (pool/dists/indices)
- [SigmaOS-pkgs-deb](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb) — overlay publish pipeline
- [SigmaOS-dpkg-deb](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-deb) — `.deb` archive build/inspect
