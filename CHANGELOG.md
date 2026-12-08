# Changelog

## Unreleased

### Added

- Add the `metadata` feature: `xfetch security metadata <FILE> [--json]`
  reports file or directory metadata, including permissions, ownership,
  timestamps, symlinks and platform-specific fields.
- Add per-feature README files and `docs/features.md` to document commands,
  behavior, internal organization and the feature contract.
- Port the offline inventory prototype from XFetch PR #222 to the optional
  native `security` layer.
- Add a versioned report schema, detached OpenSSH signatures, signature
  verification and comparison of two verified reports.
- Add opt-in signed asset IDs and collection times, freshness checks and
  OpenSSH key revocation for inventory verification.
- Add dependency audits and a release workflow for attested native binaries.

### Changed

- Reworked the layer internals around a feature registry. `main.rs` now only
  calls `features::run()`; `features/layer.rs` owns request handling and
  dispatch; each feature owns its Clap command, execution and description.
  Adding a feature now requires a new directory plus one entry in
  `features/mod.rs`. The XFetch Layers API is unchanged.
