# XFetch Security Layer

Optional native layer for collecting and comparing signed offline inventory
reports with XFetch. Install it once to use the commands under `xfetch security`.

## Install

Requires XFetch 1.0.5 or later with native layer support, Rust 1.97 or later
for a source build, and OpenSSH 8.1 or later for signing and verification.
The source installer uses the checkout's directory name. Clone or rename
the directory to lowercase `security` before installing from its root:

```sh
xfetch layer install .
xfetch layer info security
xfetch security inventory --help
```

For a checkout with a different directory name, build with
`cargo build --release --locked` and install the binary with
`xfetch layer install ./target/release/xfetch-layer-security`
(append `.exe` on Windows).

A source install fetches build dependencies. Inventory commands run offline
after installation. Native layers run with the current user's privileges.
Install this layer from a trusted checkout.

## Collect and sign a report

```sh
xfetch security inventory > inventory.json
xfetch security inventory schema
xfetch security inventory sign inventory.json --key ./inventory-key > inventory.sig
```

Supply an OpenSSH private key, or a public key whose corresponding private
key is loaded in a local `ssh-agent`. For unattended runs, prefer the agent
for an encrypted key. The directory containing OpenSSH must be an absolute
entry in `PATH`. Use a shell that preserves native command output bytes when
redirecting, such as Bash or PowerShell 7.4+.

## Verify and compare

Obtain the signer's public key through a trusted channel. Put an entry such
as `inventory@example.org ssh-ed25519 AAAA…` in a local OpenSSH
`allowed_signers` file, replacing the example key with the real public key.

```sh
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./allowed_signers --identity inventory@example.org

xfetch security inventory compare before.json inventory.json \
  --before-signature before.sig --after-signature inventory.sig \
  --allowed-signers ./allowed_signers --identity inventory@example.org
```

Comparison requires both reports to verify against the supplied trust list
and identity. It reports changed fields and marks missing measurements as
unavailable. The signature covers the original bytes, so formatting or
editing a report afterward invalidates it. The signing namespace is
`xfetch-inventory`, shared with the prototype. Reports are limited to 16 KiB,
signatures to 16 KiB and trust lists to 256 KiB.

## Report scope

The report includes the XFetch version, operating system, process architecture,
kernel release or Windows build, total RAM in bytes and Linux distribution
ID. Unavailable measurements are represented by `null`. It omits hostnames,
accounts, IPs, serial numbers and process lists. A signature authenticates the
report bytes according to your trust list. The signer is responsible for
the accuracy of the observations and the time and machine they refer to.

## Asset-bound reports

Existing version 1 reports and signatures remain supported. Use an opaque
operator-assigned ID to collect a version 2 report with a signed collection
time. Keep the mapping from asset IDs to authorized signing keys outside the
report and supply the matching trust file when verifying.

```sh
xfetch security inventory collect --asset-id fleet-01 > inventory.json
xfetch security inventory schema --version 2
xfetch security inventory sign inventory.json --key ./inventory-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./fleet-01.signers --identity fleet-01 \
  --asset-id fleet-01 --max-age-secs 86400
```

Add `--revoked-keys FILE` to verification or comparison to supply an
OpenSSH key revocation list or a file of revoked public keys. Remove a
compromised key from the trust list and keep the revocation data current.
When supplied, the revocation file is limited to 1 MiB. A maximum age
requires an expected asset ID and rejects reports from the future. For a
comparison it applies to both inputs, so use a policy appropriate for the
age of the baseline. Reports with an asset ID must describe the same asset
and be provided in chronological order. See [the security policy](SECURITY.md)
for the remaining trust assumptions.

## Development

Protocol handling lives in `src/main.rs`. Inventory, the first feature, lives
in `src/features/inventory/`. The manifest and catalog describe one installable
layer, following the [Layers developer reference](https://github.com/xfetch-layers/dev).
The XFetch layer SDK is pinned to a Git revision and recorded in `Cargo.lock`.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The implementation builds on [XFetch PR #222](https://github.com/xfetch-cli/xfetch/pull/222).
This project is distributed under [GPL-3.0-only](LICENSE).

Release builds and branch rules are described in [the release guide](docs/release.md).
