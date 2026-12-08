# Changelog

## Unreleased

- Port the offline inventory prototype from XFetch PR #222 to the optional
  native `security` layer.
- Add a versioned report schema, detached OpenSSH signatures, signature
  verification and comparison of two verified reports.
- Add opt-in signed asset IDs and collection times, freshness checks and
  OpenSSH key revocation for inventory verification.
- Add dependency audits and a release workflow for attested native binaries.
