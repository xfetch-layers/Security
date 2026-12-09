# Overview

`security` is an optional native [XFetch](https://github.com/xfetch-cli/xfetch)
layer. It collects a system inventory offline, signs snapshots with OpenSSH,
verifies signatures, compares two signed snapshots, and reports file or
directory metadata.

## Platforms and requirements

- Linux, macOS and Windows.
- XFetch 1.0.5 or later with native layer support.
- Signing and verification need OpenSSH 8.1 or later on an absolute `PATH`
  entry.
- Catalog installs need no Rust toolchain. Source builds need Rust 1.97 or
  later.
- Inventory commands work offline after installation. A source build can
  download dependencies.

## Install

From the catalog:

```bash
xfetch layer install security
xfetch security inventory --help
```

From source:

```bash
git clone --branch dev --single-branch https://github.com/xfetch-layers/security.git security
cd security
cargo build --release --locked
xfetch layer install ./target/release/xfetch-layer-security
```

Append `.exe` to the binary path on Windows.

## Commands

| Command | Purpose |
| --- | --- |
| `xfetch security inventory` | Collect a system inventory and print it as JSON |
| `xfetch security inventory collect --asset-id <ID>` | Collect a version 2 report bound to an asset |
| `xfetch security inventory sign <FILE> --key <KEY>` | Produce a detached OpenSSH signature |
| `xfetch security inventory verify <FILE>` | Verify a signature against allowed signers |
| `xfetch security inventory compare <BEFORE> <AFTER>` | Compare two verified reports |
| `xfetch security inventory schema --version <N>` | Print the report schema |
| `xfetch security metadata <FILE> [--json]` | Report file or directory metadata |

## Related documents

- [Usage](02-usage.md)
- [Inventory and trust](03-inventory-and-trust.md)
- [Development](04-development.md)
- [Testing](05-testing.md)
- [Release](06-release.md)
- [Troubleshooting](07-troubleshooting.md)
