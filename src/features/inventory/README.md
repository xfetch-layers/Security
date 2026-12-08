# Inventory feature

Collect an offline system report, sign it with OpenSSH, verify its signature,
or compare two signed reports.

The feature is invoked through the `security` layer:

```bash
xfetch security inventory [COMMAND] [OPTIONS]
```

## Commands

### Collect a report

```bash
xfetch security inventory
xfetch security inventory collect --asset-id fleet-01
```

The default command collects a version 1 report. `collect` creates a version 2
report with an operator-assigned asset ID and collection time. Collection reads
local information only and does not use the network.

The report contains:

- schema version
- XFetch version
- operating system
- Linux distribution ID, when available
- kernel release or Windows build
- process architecture
- total memory in bytes

Version 2 adds `asset_id` and `collected_at_unix_secs`. Unavailable values are
represented by `null`.

### Print the report schema

```bash
xfetch security inventory schema
xfetch security inventory schema --version 2
```

The schema is printed as JSON and follows JSON Schema draft 2020-12.

### Sign a report

```bash
xfetch security inventory sign report.json --key ./inventory-key
```

The command prints a detached OpenSSH signature to stdout. The signature
namespace is `xfetch-inventory`. OpenSSH 8.1 or newer is required.

For an encrypted key, load it in `ssh-agent` and pass the matching public key
with `--key`, or use a key without a passphrase for unattended operation.

### Verify a report

```bash
xfetch security inventory verify report.json \
  --signature report.sig \
  --allowed-signers ./allowed_signers \
  --identity fleet-01
```

Optional checks:

```bash
xfetch security inventory verify report.json \
  --signature report.sig \
  --allowed-signers ./allowed_signers \
  --identity fleet-01 \
  --revoked-keys ./revoked_keys \
  --asset-id fleet-01 \
  --max-age-secs 86400
```

Verification requires the trusted signer list and identity. The command
returns a JSON result with `verified`, `identity` and `schema_version`.
Asset-bound reports can also require a matching asset ID and a maximum age.

### Compare two reports

```bash
xfetch security inventory compare before.json after.json \
  --before-signature before.sig \
  --after-signature after.sig \
  --allowed-signers ./allowed_signers \
  --identity fleet-01
```

Both signatures are verified before the reports are compared. The output lists
changed values and marks unavailable measurements explicitly. Asset-bound
reports must describe the same asset and must be supplied in chronological
order.

## Limits and trust

- Reports and signatures: 16 KiB each.
- Trust lists: 256 KiB.
- Revocation files: 1 MiB.
- Signing uses the OpenSSH namespace `xfetch-inventory`.
- The layer runs with the current user's privileges.
- Keep the mapping from asset IDs to trusted keys outside the report.

## Internal organization

```text
src/features/inventory/
  mod.rs       Feature implementation, commands and collection
  report.rs    Report model and validation
  schema.rs    JSON Schema output
  signed.rs    Sign, verify and compare handlers
  openssh.rs   OpenSSH command wrapper
  compare.rs   Report diff logic
  linux.rs     Linux system facts
```

Linux facts are read from `/etc/os-release` or `/usr/lib/os-release`,
`/proc/sys/kernel/osrelease` and `/proc/meminfo`. macOS and Windows facts use
`sysinfo`.
