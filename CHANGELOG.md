# Changelog

## Unreleased

### Added

- ship changelog.Debian.gz in .deb payload (2026-12-20, `4940cde`)
- dpkg-deb packaging for the SigmaOS Debian overlay (2026-12-19, `fcb30fc`)
- real apt-ftparchive — Packages/Release indexes from .deb pool (2026-12-04, `5093e55`)

### Fixed

- strip ELF payload and repair changelog test (2026-12-20, `5e06367`)
- reference common-licenses/GPL-3 in copyright (2026-12-20, `59f7d2b`)
- enforce forbid(unsafe_code) in bin, add SPDX, replace dummy test with AAA tests (2026-12-19, `bd92c3e`)
- --help prints usage to stdout and exits 0 (2026-12-14, `daedc16`)

### Changed

- make deb_version_cmp pub + fix '-0' revision edge (2026-12-09, `6f8e321`)
- apt-ftparchive: Debian version sort + fix Release checksum format (2026-12-09, `cd19a13`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `3c8f149`)
