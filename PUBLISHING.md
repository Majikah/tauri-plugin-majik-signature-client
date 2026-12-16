# Publishing to crates.io

The release of tauri-plugin-majik-signature-client 2.3.2 depends on the published
majik-signature-client 2.3.2 crate. Publish the core client first; the Tauri
plugin is a separate crate and release.

## Release prerequisites

- majik-signature-client 2.3.2 is available from crates.io.
- Cargo.toml declares plugin version 2.3.2 and majik-signature-client = "2.3.2".
- contract/commands.json, generated handlers, build registration and permissions
  all describe the same 198-command API.
- get_contract_info reports API/contract version 2.3.2, command count 198 and the
  feature flags required by the companion TypeScript facade.
- The README and changelog describe the version-aware V2 buffered commands, V2
  batch/session/TSA/MJKSMAP workflows, and the existing native-path streaming surface.
- The native IPC bridge test and all consuming-app integration checks required by the
  release owner have passed.
- Neither crate version nor dependency version is changed as part of release validation.
  Do not run version-bumping scripts or create tags from a feature branch.

## Validate before publishing

Run these commands from the plugin repository root:

    cargo info majik-signature-client@2.3.2
    python3 gen.py
    python3 tests/check_generated.py
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo test --workspace --all-features
    cargo doc --workspace --no-deps
    cargo package --list
    cargo package --locked
    cargo publish --dry-run --locked

The get_contract_info test invokes the registered plugin command through Tauri's
MockRuntime IPC request path. This exercises the actual generated command handler
and plugin registration, but it is not a substitute for a GUI smoke test in a
consuming desktop application on each supported operating system.

The command-generation check is intentionally separate from Cargo packaging.
gen.py is the source of truth for generated handlers, registration, permissions
and contract/commands.json. It must produce no unexpected changes.

The benchmark is a separate Cargo workspace and remains part of the CI validation:

    cargo fmt --manifest-path benchmark/Cargo.toml -- --check
    cargo check --manifest-path benchmark/Cargo.toml --all-targets --release

## Release sequence

1. Confirm the core Rust client 2.3.2 is published.
2. Merge the reviewed plugin PR into main with all required checks green.
3. Confirm the plugin 2.3.2 version has not already been published on crates.io.
4. Create and push the v2.3.2 tag from the merged release commit. The repository's
   publishing workflow is tag-triggered and requires the CARGO_REGISTRY_TOKEN
   repository secret.
5. Confirm the crates.io package and release workflow succeeded.
6. Only then publish the companion TypeScript facade that requires the 198-command
   plugin contract.

Do not create tags, run cargo publish without --dry-run, or trigger a publishing
workflow while reviewing this feature branch.

## Dependency alignment

- majik-signature-client 2.3.2 supplies the V1/V2 protocol-dispatched buffered
  APIs and the V2 native-path streaming operations wrapped by this plugin.
- The plugin uses rusqlite 0.44.x, matching the Rust client's shared SQLite
  connection type.
- The plugin requires Rust 1.95 or newer, matching its sysinfo 0.40.5 dependency.
- Native-path single-file streaming defaults to V2; explicit V1 compatibility remains.
  The original prior-path and native-path batch command names retain their V1 behavior,
  while the dedicated *_v2 commands expose the V2 workflows.
- No crates.io patch, Git revision, or local path override is required for
  development, CI or release builds.
