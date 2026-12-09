# Release and repository controls

## Review and branch rules

Send changes to `dev` through a pull request. Protect `dev` and `main` with
repository rulesets that require pull requests, block force pushes and branch
deletion, and require the following GitHub Actions checks. Choose the Actions
integration as the expected source when configuring the rules.

- `Inventory layer (ubuntu-latest)`
- `Inventory layer (macos-latest)`
- `Inventory layer (windows-latest)`
- `Stable Rust (Linux)`
- `RustSec audit`

Activate the rules after these check names appear in GitHub. Restrict updates
to release tags to maintainers. Enable private vulnerability reporting in
repository settings so the reporting link in [the policy](../../SECURITY.md)
works.

The CI workflow audits dependency changes and runs a weekly advisory check from
the default branch. Dependabot targets `dev` for routine version updates.
Review commits from Git-pinned dependencies separately.

## Publish a version

1. Review the audited changes in `dev`. Update the package version, Cargo
   lockfile, manifest, catalog entry and changelog together when assigning a
   release version.
2. Open a release pull request from `dev` to `main` and wait for its checks.
   The central XFetch catalog reads this repository's `index.json` from
   `main`. Coordinate that merge as the source publication date.
3. Tag the reviewed commit on `main` with its exact version, such as
   `v0.1.0` for version `0.1.0`. Run **Build release artifacts** from `main`
   with that tag. The workflow tests and builds the tagged source with Rust
   1.100.1 and the locked dependencies. Dispatch while the tag points to the
   current `main` commit so provenance identifies the same commit that was
   built.
4. Download the three workflow artifacts. Attach their archives and checksums
   to a GitHub Release for the existing tag. Compare the release commit with
   the provenance recorded for each archive before publishing.
5. On a clean XFetch installation, check that
   `xfetch layer install security` resolves the catalog entry and that
   `xfetch security inventory --help` runs.

The default catalog route builds from the category repository. Use a verified
release archive when you need to verify the binary's build provenance before
installation.

## Verify and install a release archive

Verify the archive against the official GitHub repository before extracting it.
Substitute the full commit SHA from the reviewed release tag for
`REVIEWED_RELEASE_COMMIT_SHA`.

```sh
gh attestation verify ./xfetch-layer-security-v0.1.0-x86_64-unknown-linux-gnu.tar.gz \
  --repo xfetch-layers/security \
  --signer-workflow xfetch-layers/security/.github/workflows/release.yml \
  --source-digest REVIEWED_RELEASE_COMMIT_SHA
tar -xzf xfetch-layer-security-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
xfetch layer install ./xfetch-layer-security
```

Use the archive for your platform and append `.exe` to the extracted executable
name on Windows. The checksum supplied with each archive also lets you detect
corruption after downloading it.
