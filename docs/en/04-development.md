# Development

## Layer structure

`security` is one native XFetch layer with several independent features. The
layer protocol is unchanged: XFetch sends a `LayerRequest` and the layer returns
a `LayerDescription` or `LayerResponse` from `xfetch-layer-api`.

```text
src/main.rs                 Entry point; calls features::run()
src/features/mod.rs         Feature registry and single layer export
src/features/feature.rs     Shared Feature trait
src/features/layer.rs       Request handling, command dispatch and describe()
src/features/registry.rs    Feature lookup
src/features/inventory/     Offline inventory and report signatures
src/features/metadata/      File and directory metadata
```

`main.rs` contains no protocol, argument parsing or feature logic:

```rust
mod features;

fn main() {
    features::run();
}
```

`features/mod.rs` is the only layer-level export. It declares the feature
modules and builds the registry from one list:

```rust
declare_features!(inventory, metadata);
```

The macro expands to the module declarations and the `FEATURES` slice used by
`registry.rs` and `layer.rs`.

## Feature contract

Every feature implements the internal `Feature` trait:

```rust
pub(crate) trait Feature: Sync {
    fn name(&self) -> &'static str;
    fn command(&self) -> clap::Command;
    fn run(&self, matches: &clap::ArgMatches, request: &LayerRequest)
        -> Result<String, String>;
    fn describe(&self) -> LayerCommand;
}
```

- `name` is the Clap subcommand name, such as `inventory` or `metadata`.
- `command` defines arguments and help text.
- `run` executes the feature with parsed matches and the original request,
  including `cwd` and environment variables.
- `describe` contributes the command entry used by `xfetch security --help`
  and discovery.

`layer.rs` creates the top-level command, adds every registered feature,
finds the selected feature and converts its result into a `LayerResponse`.
`describe()` collects command metadata from the same registry.

## Adding a feature

1. Create `src/features/<name>/` and implement the feature in its `mod.rs`.
2. Export a `pub(crate)` feature type and a `pub(crate) static FEATURE` value.
3. Implement `Feature` for that type.
4. Add the module name to `declare_features!` in `src/features/mod.rs`.

That is the only shared file that changes for a normal command feature. Do not
edit `src/main.rs`, `src/features/layer.rs` or `src/features/registry.rs`.

Add new crates to [Cargo.toml](../../Cargo.toml) and update
[Cargo.lock](../../Cargo.lock). If a feature needs shared hook behavior, extend
`layer.rs`; today `pre_fetch` and `post_render` return an empty response.

Keep feature-specific modules, tests and documentation inside its own folder.

## Command flow

1. XFetch writes a layer request to stdin.
2. `layer.rs` parses it with `parse_layer_request`.
3. For `command`, Clap parses the feature command and its arguments.
4. `registry.rs` resolves the feature by name.
5. The feature's `run` returns stdout as a string or an error.
6. `layer.rs` writes the final `LayerResponse`.

For `describe`, `layer.rs` builds a `LayerDescription` from the registry.

## Build and test

The layer SDK is pinned to a Git revision and recorded in `Cargo.lock`.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[CI](../../.github/workflows/ci.yml) exercises the inventory on Linux, macOS
and Windows, and audits the Rust lockfile with RustSec. See
[Testing](05-testing.md) and [Release](06-release.md).
