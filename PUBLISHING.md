# Publishing to crates.io

The `2.3.2` release of `tauri-plugin-majik-signature-client` depends on the published
`majik-signature-client 2.3.2` crate. The plugin and client are separate crates with
independent version histories; this release intentionally aligns both at `2.3.2`.

The plugin's `Cargo.toml`, generated command contract, and README must agree on the
plugin version, Rust client dependency, and 169-command surface before the release tag
is created.

## Release prerequisites

- `majik-signature-client 2.3.2` is available from crates.io.
- `Cargo.toml` declares plugin version `2.3.2` and
  `majik-signature-client = "2.3.2"`.
- `contract/commands.json` and generated permission/handler files describe the
  same 169-command API.
- The README and changelog describe the V2 prior-path revision and native-path
  MJKSMAP batch commands.

## Validate before publishing

Run these commands from the plugin repository root:

```bash
# Confirm the upstream Rust client release is available from the registry.
cargo info majik-signature-client@2.3.2

# Verify generated handlers, permissions, and the command contract.
python3 gen.py
python3 tests/check_generated.py

# Run the same Rust validation used by CI.
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps

# Validate the crate contents and publishing package.
cargo package --list
cargo package --locked
cargo publish --dry-run --locked
```

The command-generation check is intentionally separate from Cargo packaging.
`gen.py` is the source of truth for the generated Tauri handler, permission
manifest, and `contract/commands.json`. Review its output and ensure it introduces
no unexpected changes before committing.

The standalone benchmark is a separate Cargo workspace. When changing the plugin
or its client integration, validate it independently:

```bash
cargo fmt --manifest-path benchmark/Cargo.toml -- --check
cargo check --manifest-path benchmark/Cargo.toml --all-targets --release
```

## Publish version 2.3.2

Crates.io versions are immutable. Confirm that
`tauri-plugin-majik-signature-client 2.3.2` has not already been published before
creating the release tag.

The repository's `Publish to crates.io` workflow is triggered by a `v*` tag. After
the release commit is merged to `main` and all checks pass, create and push
`v2.3.2`. The workflow reruns CI and publishes the crate with
`cargo publish --locked`. A configured `CARGO_REGISTRY_TOKEN` repository secret
is required; credentials are not stored in this repository.

## Dependency alignment

- `majik-signature-client 2.3.2` provides the V2 prior-path revision methods and
  format-aware native-path V2 MJKSMAP signing and verification used by this plugin.
- The plugin uses `rusqlite 0.44.x`, matching the Rust client's shared SQLite
  connection type.
- The plugin requires Rust 1.95 or newer, matching its `sysinfo 0.40.5` dependency.
- Native-path single-file streaming defaults to V2; explicitly selected V1
  compatibility remains available. The original prior-path and native-path batch
  command names remain V1 workflows, while the new `*_v2` commands expose the
  V2-native equivalents.
- No `[patch.crates-io]`, Git revision, or local path override is required for
  development, CI, or release builds.
