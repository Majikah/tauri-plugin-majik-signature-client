# Publishing to crates.io

This plugin release is prepared as `tauri-plugin-majik-signature-client 2.3.0` and consumes the published `majik-signature-client 2.3.0` crate from crates.io. The development Git overrides have been removed; normal builds, benchmarks and packaged releases all resolve the registry dependency.

## Validate before publishing

Run these commands from the plugin repository root:

```bash
# Confirm the upstream dependency resolves from the registry.
cargo info majik-signature-client@2.3.0

# Verify the generated command contract and permissions are current.
python3 gen.py
python3 tests/check_generated.py

# Validate the plugin and its packaged file set.
cargo test
cargo package --list
cargo package
cargo publish --dry-run
```

The command-generation check is intentionally separate from Cargo packaging. `gen.py` is the source of truth for the generated Tauri handler, permission manifest and `contract/commands.json`.

The standalone benchmark is a separate workspace. Validate it independently when changing the plugin or client integration:

```bash
cargo check --manifest-path benchmark/Cargo.toml
cargo test --manifest-path benchmark/Cargo.toml
```

Before publishing, confirm that `tauri-plugin-majik-signature-client 2.3.0` has not already been released. Crates.io versions are immutable; choose a new patch version and update `Cargo.toml`, `gen.py`, `contract/commands.json`, and the contract test together if the version is already taken.

A crates.io API token must be configured with `cargo login` before the final `cargo publish` command. This repository does not contain credentials and the validation commands above do not publish anything.

## Dependency alignment

- `majik-signature-client 2.3.0` is the required published Rust client; the plugin independently releases as 2.3.0.
- Single-file native-path streaming defaults to V2 and keeps V1 available via `protocolVersion: 1`. Prior-path revision and native-path batch streaming still use V1 compatibility methods.
- The Rust client exposes its shared SQLite connection using `rusqlite 0.44.x`; the plugin and benchmark align to that same type line.
- The SignRoom encryption command serializes the client 2.1.x result, including `recordId` and the full schema-v1 `fileJson` metadata record.
- No `[patch.crates-io]`, Git revision or local path override is required for development, CI or release builds.

Publish only after the registry dependency, generated artifacts, plugin tests, package checks and dry-run all pass.
