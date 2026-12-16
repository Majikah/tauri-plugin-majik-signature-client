# Changelog

## 2.3.2

- Upgrade the native Tauri plugin to the published `majik-signature-client 2.3.2` crate.
- Expose additive V2-default, explicit-V1 version-aware buffered IPC for text signing/verification and embedded/detached file signing/verification.
- Preserve the existing unversioned buffered commands as V1 compatibility operations.
- Add bounded V1/V2 record parsing and explicit full-content, commitment-only and digest verification, plus V2 envelope inspection/sealing and chain/revision/order/anchor/strip operations.
- Add V2 buffered embedded batch signing, mixed V1/V2 batch verification, detached TSA attachment, embedded session-context signing, SignRoom session sign/verify, V2 TSA sign/verify, and detached MJKSMAP batch sign/verify.
- Add `get_contract_info` so the TypeScript facade can verify the native API/contract version, command count and feature flags at startup.
- Regenerate command handlers, registration, build permissions, per-command permission manifests and the machine-readable contract (198 commands).

## 2.3.1

- Upgrade the native plugin to the published `majik-signature-client 2.3.1`.
- Add explicit V2 native-path prior-file revision commands for embedded and detached signatures.
- Add V2 native-path MJKSMAP batch signing and verification with trusted signer resolution, opt-in embedded-key verification, MIME fallback, and exact required-algorithm policy.
- Preserve the existing prior-path and MJKSMAP batch command names as V1 compatibility workflows.
- Regenerate the command handlers, build registration, default and per-command permissions, and machine-readable contract (164 commands).

## 2.3.0

- Upgrade the Rust client dependency to the published `majik-signature-client 2.3.0`.
- Make embedded and detached native-path single-file streaming V2-default, matching the Rust and TypeScript client protocol contract.
- Preserve explicit V1 single-file streaming through `protocolVersion: 1`; V2 verification returns the complete algorithm-aware file-verification and envelope-integrity result.
- Accept algorithm selection, tagged hash selection, V2 signer policies, trusted signer references, file-version metadata and V2 TSA inputs over the streaming IPC boundary.
- Keep prior-path revision commands and native-path batch streaming as explicit legacy V1 compatibility workflows until equivalent V2 native-path APIs are available.
## 2.2.0

- Expose crypto-agile key registry operations through seven new Tauri commands.
- Add encrypted MJKKEY account import/export while keeping private key bytes inside the Rust client.
- Require mnemonic provenance and passphrase authority when adding algorithms to an existing account.
- Update generated command handlers, registration, build permissions, default permissions and command contract to 160 commands.

## 2.1.0

- Upgrade to the published `majik-signature-client 2.1.0` crate and align the plugin release line.
- Remove local Git dependency overrides so normal builds and packaged releases resolve the registry crate.
- Align the plugin and benchmark SQLite dependency with the client's `rusqlite 0.44.x` type.
- Expose the client's V4 SignRoom result through the existing command, including `recordId` and the complete `fileJson` metadata record.
- Refresh the generated command contract and release documentation.

## 1.6.0

- Align the Tauri plugin and Rust client dependency at 1.6.0.
- Add native-path streaming detached batch signing and MJKSMAP verification.
- Bound IPC paths, operation IDs, batch metadata, chunk sizes, MJKSMAP bytes and active streams.
- Document trust boundaries, release ordering and security-focused input validation.

## 1.5.1 - 2026-11-27

- Add a plugin-managed `SystemResourceManager` using `sysinfo 0.40.4`.
- Handle fallible system initialization without panicking; use finite Linux cgroup limits when host memory probing is unavailable.
- Raise the plugin MSRV to Rust 1.95 to match `sysinfo 0.40.4`.
- Expose system-profile and recommended-streaming-configuration commands.
- Resolve omitted chunk sizes from current available memory.
- Support explicit 64 KiB–256 MiB overrides; automatic recommendations remain capped at 64 MiB.
- Retry allocation failures using the system recommendation and progressively smaller chunk sizes.
- Add retry metadata to streaming progress events and regenerate command permissions and contract.
- Fix the recommendation clamp's `u64`/`usize` type mismatch.
