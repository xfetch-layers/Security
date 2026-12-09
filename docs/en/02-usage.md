# Usage

All examples assume the layer is installed. Use Bash or PowerShell 7.4 or
later when redirecting binary or exact-byte output.

## Inventory

```bash
xfetch security inventory > inventory.json
xfetch security inventory collect --asset-id fleet-01 > inventory.json
xfetch security inventory schema --version 2
```

Version 1 reports remain supported. Use `collect --asset-id` for fleet work:
the report carries a signed asset ID and collection time that verification can
check.

## Sign a report

Use a disposable key and trust file for the demo:

```bash
cd "$(mktemp -d)"
ssh-keygen -q -t ed25519 -N '' -f demo-key
printf 'demo %s\n' "$(cat demo-key.pub)" > allowed_signers

xfetch security inventory > inventory.json
xfetch security inventory sign inventory.json --key ./demo-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./allowed_signers --identity demo
```

The verification result confirms the identity and schema version:

```json
{
  "identity": "demo",
  "schema_version": 1,
  "verified": true
}
```

The signature covers the original bytes. Adding a newline changes the file
even when the JSON values are the same:

```bash
cp inventory.json edited.json
printf '\n' >> edited.json
xfetch security inventory verify edited.json --signature inventory.sig \
  --allowed-signers ./allowed_signers --identity demo
```

The command fails because the signed bytes no longer match.

## Compare two signed snapshots

Each input needs its own detached signature. Both signatures must verify before
the comparison reports changes.

```bash
xfetch security inventory compare before.json after.json \
  --before-signature before.sig --after-signature after.sig \
  --allowed-signers ./allowed_signers --identity fleet-01
```

The output lists per-field differences. Missing measurements are marked as
unavailable. A changed memory size looks like this:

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

## Verify with freshness and revocation

```bash
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./fleet-01.signers --identity fleet-01 \
  --asset-id fleet-01 --max-age-secs 86400 --revoked-keys ./revoked-keys
```

`--max-age-secs` requires an expected asset ID and rejects future-dated
reports. Asset-bound reports must describe the same asset and appear in
chronological order when compared.

## Metadata

```bash
xfetch security metadata README.md
xfetch security metadata README.md --json
xfetch security metadata ./src
```

The feature reports permissions, ownership, timestamps, symlink information and
platform-specific fields. See the [feature README](../../src/features/metadata/README.md).

## Related documents

- [Inventory and trust](03-inventory-and-trust.md)
- [Release](06-release.md)
- [Troubleshooting](07-troubleshooting.md)
