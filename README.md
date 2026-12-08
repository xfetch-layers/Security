# XFetch Security

[![CI on dev](https://github.com/xfetch-layers/Security/actions/workflows/ci.yml/badge.svg?branch=dev&event=push)](https://github.com/xfetch-layers/Security/actions/workflows/ci.yml?query=branch%3Adev+event%3Apush)

Collect system inventory offline, sign a snapshot with OpenSSH, and compare
two signed snapshots to see what changed. Security is an optional native
[XFetch](https://github.com/xfetch-cli/xfetch) layer for Linux, macOS, and
Windows.

[Features](#features) · [Try the demo](#try-it) · [Security policy](SECURITY.md) · [Changelog](CHANGELOG.md) · [Release guide](docs/release.md)

## Features

| Feature | Command | Documentation | Description |
| --- | --- | --- | --- |
| Inventory | `xfetch security inventory` | [Inventory README](src/features/inventory/README.md) | Collect, sign, verify, and compare offline system reports. |
| Metadata | `xfetch security metadata <FILE>` | [Metadata README](src/features/metadata/README.md) | Show file or directory metadata. |

See [docs/features.md](docs/features.md) for the layer structure and how to add a feature.

## Try it

The source preview is on the [development branch](https://github.com/xfetch-layers/Security/tree/dev).
To build it, use XFetch 1.0.5 or later with native layer support and Rust
1.97 or later. Signing and verification also require OpenSSH 8.1 or later
on an absolute entry in your `PATH`.

```bash
git clone --branch dev --single-branch https://github.com/xfetch-layers/Security.git security
cd security
cargo build --release --locked
xfetch layer install ./target/release/xfetch-layer-security
xfetch security inventory --help
```

Append `.exe` to the binary path on Windows. The source build can download
dependencies. The inventory commands can run offline after installation.

### Sign a report and check its integrity

Use Bash for the demo. It creates a disposable key and trust file in a new
temporary directory.

```bash
cd "$(mktemp -d)"
ssh-keygen -q -t ed25519 -N '' -f demo-key
printf 'demo %s\n' "$(cat demo-key.pub)" > allowed_signers

xfetch security inventory > inventory.json
xfetch security inventory sign inventory.json --key ./demo-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./allowed_signers --identity demo
```

The verification result confirms the identity and schema version.

```json
{
  "identity": "demo",
  "schema_version": 1,
  "verified": true
}
```

Try verifying a copy after adding a newline. The JSON values are the same,
but OpenSSH rejects it because the signature covers the original bytes.

```bash
cp inventory.json edited.json
printf '\n' >> edited.json
xfetch security inventory verify edited.json --signature inventory.sig \
  --allowed-signers ./allowed_signers --identity demo
```

### Compare two signed snapshots

Use a baseline and a later capture from the same asset. Each snapshot
needs its own detached signature.

```bash
xfetch security inventory compare before.json after.json \
  --before-signature before.sig --after-signature after.sig \
  --allowed-signers ./allowed_signers --identity fleet-01
```

Both signatures must verify before the comparison can report changes.
Missing measurements are marked as unavailable. This example shows a RAM
upgrade from 8 GiB to 16 GiB.

```json
{
  "differences": [
    {
      "after": 17179869184,
      "before": 8589934592,
      "field": "memory_total_bytes",
      "status": "changed"
    }
  ],
  "identity": "fleet-01",
  "schema_version": 1
}
```

## Inventory and trust

The report includes the XFetch version, operating system, process architecture,
kernel release or Windows build, total RAM in bytes, and Linux distribution
ID. Unavailable measurements are represented by `null`. Hostnames, user
accounts, IPs, serial numbers, and process lists are omitted.

The signature authenticates the report bytes according to your local trust
list. Obtain signing public keys through a trusted channel. For unattended
signing with an encrypted key, load it in `ssh-agent` and pass the associated
public key to `--key`. Use a shell that preserves native command output bytes
when redirecting, such as Bash or PowerShell 7.4 or later.

Version 1 reports remain supported. For fleet use, collect a version 2 report
with a signed asset ID and collection time. Keep the mapping from asset IDs
to authorized signing keys outside the report.

```bash
xfetch security inventory collect --asset-id fleet-01 > inventory.json
xfetch security inventory sign inventory.json --key ./inventory-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./fleet-01.signers --identity fleet-01 \
  --asset-id fleet-01 --max-age-secs 86400
xfetch security inventory schema --version 2
```

Use `--revoked-keys FILE` with verification or comparison to supply an
OpenSSH key revocation list or a file of revoked public keys. Remove a
compromised key from the trust list and keep revocation data current. A
maximum age requires an expected asset ID and rejects reports from the
future. It applies to both inputs of a comparison. Asset-bound reports must
describe the same asset and appear in chronological order.

Reports and signatures are limited to 16 KiB, trust lists to 256 KiB, and
revocation files to 1 MiB. The signing namespace is `xfetch-inventory`.
Native layers run with the current user's privileges. See the
[security policy](SECURITY.md) for reporting and the remaining trust assumptions.

## Development

The layer entry point is `src/main.rs`; protocol handling lives in
`src/features/layer.rs`. The internal feature architecture, including how to
add a feature, is documented in [docs/features.md](docs/features.md). The
layer SDK is pinned to a Git revision and recorded in `Cargo.lock`.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[CI](https://github.com/xfetch-layers/Security/actions) exercises the inventory
on Linux, macOS, and Windows, and audits the Rust lockfile with RustSec. See
the [release guide](docs/release.md) for publishing and verifying binaries.

This implementation builds on [XFetch PR #222](https://github.com/xfetch-cli/xfetch/pull/222)
and is distributed under [GPL-3.0-only](LICENSE).
