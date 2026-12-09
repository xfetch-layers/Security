# Security policy

## Reporting a vulnerability

Use [Report a vulnerability](https://github.com/xfetch-layers/security/security/advisories/new)
to contact repository maintainers privately. If the private form is unavailable,
contact an organization maintainer privately and ask for a secure reporting
channel. Include the affected version, platform, impact and relevant diagnostics.
Remove signing keys, credentials and identifying inventory data before sharing
files.

## Supported versions

Maintainers investigate reports against the latest published release and the
current `dev` branch. Builds from development branches are intended for review
and testing.

## Trust boundaries

Treat installation of the native executable as running code with your account's
permissions. Use a trusted `ssh-keygen` installation and keep OpenSSH patched
through your operating system or toolchain vendor. Restrict changes to trusted
keys and revocation lists to the inventory operator. The layer verifies report
signatures and optional asset and age requirements. Fleet operators remain
responsible for assigning asset IDs, choosing trusted keys for each asset,
protecting the verifier clock and distributing revocations.

An age limit restricts the time window for a signed report. Workflows that must
reject a repeated submission within that window need an independently tracked
request ID or a store of already accepted evidence.
