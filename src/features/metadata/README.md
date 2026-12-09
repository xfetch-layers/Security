# Metadata feature

Show metadata for a file or directory without modifying it.

The feature is invoked through the `security` layer:

```bash
xfetch security metadata <FILE> [--json]
```

## Commands

### Human-readable output

```bash
xfetch security metadata README.md
```

Example:

```text
Path: /home/user/README.md
Name: README.md
Extension: md
Kind: file
Size: 5788 bytes
Read-only: no
Permissions: 0o644
Modified: 1796733977.691939154 (Unix seconds)
Accessed: 1796733977.691776660 (Unix seconds)
Created: 1796733977.691776660 (Unix seconds)
Owner: uid=1000 gid=1000
Mode: 0o644
Inode: 11955436
Device: 59
Hard links: 1
Blocks: 16 x 4096 bytes
```

### JSON output

```bash
xfetch security metadata README.md --json
```

The JSON object contains:

- `path`, `name` and `extension`
- `kind`: `file`, `directory`, `symlink` or `other`
- `symlink` and, for links, `target`
- `size_bytes` and `readonly`
- `modified`, `accessed` and `created` timestamps as Unix seconds and
  nanoseconds
- Unix details: `permissions`, `mode`, `uid`, `gid`, `inode`, `device`,
  `hard_links`, `block_size` and `blocks`
- Windows details: `file_attributes`

Unavailable timestamps or fields are omitted.

## Behavior

- Relative paths are resolved against the layer request's working directory.
- A symlink is reported as a symlink with its target. Size and timestamps come
  from the target when it can be resolved; a broken link falls back to the link
  metadata.
- Missing paths and permission errors are returned as command errors.
- The command only reads filesystem metadata. It does not read file contents,
  use the network or change permissions.

## Internal organization

```text
src/features/metadata/
  mod.rs       Feature implementation, argument parsing and path resolution
  report.rs    Metadata model, inspection and human-readable output
  platform.rs  Unix and Windows-specific metadata fields
  tests.rs     Unit tests
```

The feature follows the common `Feature` contract described in
[docs/en/04-development.md](../../../docs/en/04-development.md).
