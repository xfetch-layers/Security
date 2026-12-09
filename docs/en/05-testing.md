# Testing

## Local checks

Run the same checks as CI before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

The test suite covers the inventory, signature verification and comparison,
metadata behavior and argument parsing. Add tests next to the feature inside
`src/features/<name>/`.

## CI

The workflow in [.github/workflows/ci.yml](../../.github/workflows/ci.yml) runs:

- the inventory layer on `ubuntu-latest`, `macos-latest` and `windows-latest`;
- stable Rust checks on Linux;
- a RustSec audit of the lockfile and dependency changes;
- a weekly advisory check from the default branch.

Feature work must pass all of them before merging.

## Release validation

The release workflow tests and builds the tagged source with Rust 1.100.1 and
locked dependencies for the three target archives. Before publishing, compare
the release commit with the provenance recorded for every archive.

See [Release](06-release.md) for the publication checklist and archive
verification commands.
