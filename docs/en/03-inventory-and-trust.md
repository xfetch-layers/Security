# Inventory and trust

## Report contents

A report includes:

- the XFetch version;
- operating system, process architecture and kernel release or Windows build;
- total RAM in bytes;
- the Linux distribution ID when available.

Unavailable measurements are represented by `null`. Hostnames, user accounts,
IP addresses, serial numbers and process lists are omitted.

## Signatures

Signatures are detached OpenSSH signatures. The signing namespace is
`xfetch-inventory`. Verification authenticates the report bytes according to
your local trust list, so obtain signing public keys through a trusted channel.

For unattended signing with an encrypted key, load it in `ssh-agent` and pass
the associated public key to `--key`.

Use a shell that preserves native command output bytes when redirecting, such
as Bash or PowerShell 7.4 or later.

## Version 1 and version 2

Version 1 reports remain supported. For fleet use, collect a version 2 report
with a signed asset ID and collection time:

```bash
xfetch security inventory collect --asset-id fleet-01 > inventory.json
xfetch security inventory sign inventory.json --key ./inventory-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./fleet-01.signers --identity fleet-01 \
  --asset-id fleet-01 --max-age-secs 86400
xfetch security inventory schema --version 2
```

Keep the mapping from asset IDs to authorized signing keys outside the report.

## Revocation and freshness

Use `--revoked-keys FILE` with verification or comparison to supply an OpenSSH
key revocation list or a file of revoked public keys. Remove a compromised key
from the trust list and keep revocation data current.

A maximum age requires an expected asset ID and rejects reports from the
future. It applies to both inputs of a comparison. Asset-bound reports must
describe the same asset and appear in chronological order.

## Limits

- Reports and signatures: 16 KiB.
- Trust lists: 256 KiB.
- Revocation files: 1 MiB.

## Privileges

Native layers run with the current user's privileges. The layer is not
sandboxed; only use trust lists and signing keys you control.

See the [security policy](../../SECURITY.md) for reporting and the remaining
trust assumptions.
