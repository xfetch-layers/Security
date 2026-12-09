# Troubleshooting

## `unknown command or layer 'security'`

Install the layer from the catalog:

```bash
xfetch layer install security
xfetch security inventory --help
```

If it is already installed, check `xfetch layer list` and use the exact layer
name. The catalog name, manifest name and binary name are all lowercase
`security`.

## OpenSSH is missing or too old

Signing and verification need OpenSSH 8.1 or later on an absolute `PATH` entry.
Check `ssh -V` and your shell `PATH`. Source builds do not need OpenSSH for
inventory collection, but they do for signing.

## Signature verification fails

Verify the original bytes. A trailing newline or editor reformatting changes
the signed content even when the JSON values look identical. Use Bash or
PowerShell 7.4 or later so redirection preserves native output.

Confirm that `--allowed-signers` contains the signing public key and that
`--identity` matches the entry. For encrypted keys, use `ssh-agent` and pass the
associated public key to `--key`.

## Asset-bound reports are rejected

Version 2 asset checks require the expected `--asset-id`. Comparison also
requires both reports to describe the same asset and to be ordered
chronologically. `--max-age-secs` rejects future-dated reports and reports
older than the limit.

## Revoked key errors

Pass the current revocation data with `--revoked-keys` and remove compromised
keys from the trust list. Keep revocation data current for verification and
comparison.

## Size limits

Reports and signatures are limited to 16 KiB, trust lists to 256 KiB and
revocation files to 1 MiB. Split or regenerate oversized data instead of
truncating it.

## Windows

Append `.exe` to the installed binary path. Use PowerShell 7.4 or later when
redirecting signatures or report output.

## Native layer privileges

Native layers run with your user privileges and are not sandboxed. Only install
layers and trust keys you control. See the [security policy](../../SECURITY.md).
