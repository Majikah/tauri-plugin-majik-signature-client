# tauri-plugin-majik-signature-client

[![Developed by Zelijah](https://img.shields.io/badge/Developed%20by-Zelijah-red?logo=github&logoColor=white&style=for-the-badge)](https://thezelijah.world) ![GitHub Sponsors](https://img.shields.io/github/sponsors/jedlsf?style=for-the-badge&label=Sponsors&link=https%3A%2F%2Fgithub.com%2Fsponsors%2Fjedlsf)

[![Crates.io](https://img.shields.io/crates/v/tauri-plugin-majik-signature-client?logo=rust)](https://crates.io/crates/tauri-plugin-majik-signature-client) ![crates downloads](https://img.shields.io/crates/d/tauri-plugin-majik-signature-client?logo=rust&color=D34516&label=Downloads) [![Socket Badge](https://badge.socket.dev/cargo/package/tauri-plugin-majik-signature-client)](https://badge.socket.dev/cargo/package/tauri-plugin-majik-signature-client) [![Documentation](https://docs.rs/tauri-plugin-majik-signature-client/badge.svg)](https://docs.rs/tauri-plugin-majik-signature-client) [![License](https://img.shields.io/badge/License-Apache_2.0-D34516.svg)](./LICENSE) ![Rust](https://img.shields.io/badge/Rust-1.95%2B-D34516)

[![IANA MJKSIG](https://img.shields.io/badge/IANA-vnd.majikah.mjksig-green?style=for-the-badge)](https://www.iana.org/assignments/media-types/application/vnd.majikah.mjksig) [![IANA MJKSMAP](https://img.shields.io/badge/IANA-vnd.majikah.mjksmap-green?style=for-the-badge)](https://www.iana.org/assignments/media-types/application/vnd.majikah.mjksmap)


**Majikah's Tauri v2 plugin for `majik-signature-client`.** It exposes the Rust signature client to a Tauri webview through typed Tauri commands, a primary event channel, and a dedicated streaming progress channel. Key management, signing, verification, contacts, groups, stamps, logs, preferences, and backup/restore remain in Rust.

- **Crate version:** `2.3.2`
- **Rust client:** `majik-signature-client = 2.3.2`
- **Tauri:** `2.13.1`
- **Commands:** 198 (including V1 compatibility, V2 versioned records, V2 buffered batch/session/TSA/MJKSMAP workflows, crypto-agile keys, and native-path streaming)
- **Event channel:** `majik-signature-client:event`
- **Streaming progress channel:** `majik-signature-client:stream-progress`
- **License:** Apache-2.0


## Versioned signature-record and V2 inspection IPC (2.3.2 completion)

The 2.3.2 Tauri plugin exposes structural V1/V2 record parsing and explicit verification modes:

- `parse_versioned_signature` accepts raw JSON or canonical Base64 serialization.
- `deserialize_versioned_signature` accepts canonical Base64 serialization only.
- `parse_versioned_signature_cbor` accepts a bounded CBOR file input (16 MiB maximum).
- `verify_versioned_signature` verifies the original content bytes.
- `verify_versioned_commitment` verifies the signed commitment only; it does not verify original bytes.
- `verify_versioned_digest` verifies a caller-established protocol-specific digest against the signed commitment.
- `inspect_v2_file` returns V2 envelope metadata, allowlists, signatories, issuer, chain anchors, signature records, status flags, seal metadata and seal integrity.
- `seal_v2_file` adds a V2 integrity seal and can atomically write the output to a native path.

The 2.3.2 completion branch also adds V2 file workflow commands:

- `can_anchor_v2_file` and `register_v2_chain_anchor` for anchor eligibility and registering an externally confirmed anchor.
- `extract_v2_signatures` and `strip_v2_signature` for V2 signature record extraction and metadata removal.
- `verify_v2_file_chain` / `verify_v2_detached_chain` for embedded and detached V2 chain verification.
- `verify_v2_file_revisions` / `verify_v2_detached_revisions` for archive-assisted revision verification (up to 1,000 supplied revisions and 1 GiB aggregate archived bytes).
- `verify_v2_file_order` / `verify_v2_detached_order` for embedded and detached signer-order verification.

These verification commands require independently supplied expected signers unless the caller explicitly enables embedded signer keys. Embedded keys are self-asserted, not an identity trust source. External anchor registration only records an anchor that the application has already confirmed; it does not submit a blockchain transaction.


Identity-sensitive verification commands require independently supplied `expectedSigner` or `expectedSigners` material. Embedded public keys
remain self-asserted and are not sufficient for identity-sensitive verification. Parsing reports the
declared `protocolVersion` but does not authenticate the record. V2 digest/commitment verification must not
be described as proof that the original file is available or intact.


## Additional buffered V2 batch, session, TSA and MJKSMAP IPC

The remaining 2.3.2 buffered V2 operations are exposed through dedicated commands:

- `batch_sign_files_versioned` signs a bounded list of embedded V2 files with per-file output targets and independent per-file failure results.
- `batch_verify_files_versioned` identifies each input as V1 or V2, verifies each protocol with its appropriate trusted-signer input, and preserves request order and per-file failures.
- `sign_file_detached_versioned_with_tsa` carries both the V2 timestamp token and the independently trusted TSA signer; the token and trust input must be supplied together.
- `sign_file_versioned_with_session_context` preserves the caller-established tagged `sessionContextHash` for buffered embedded V2 signing.
- `sign_session_file_v2` and `verify_session_file_v2` implement SignRoom participant signing and authoritative session-context/public-key verification.
- `sign_tsa_v2` and `verify_tsa_v2` issue and verify V2 timestamp-authority tokens. Verification reports cryptographic validity separately from independent TSA trust.
- `sign_batch_detached_v2` supports V2 MJKSMAP or separate-sidecar output. `verify_files_from_v2_mjksmap` checks supplied files against a validated V2 map.

The new `get_contract_info` command returns the API version, contract version, command count and supported feature flags. The TypeScript facade checks this response during initialization and rejects an older or incomplete native plugin contract before accepting calls. The current 2.3.2 contract reports 198 commands.

Embedded signer keys remain self-asserted. Provide independent account/contact/expected-signer material for identity-sensitive verification. Embedded keys may be used only when the caller explicitly opts into that trust model. The V2 session verifier requires authoritative session contexts and trusted signer keys; it does not derive trust from the signature envelope.

Buffered file operations remain capped at 1 GiB aggregate bytes for batch operations and should not be used for multi-gigabyte inputs. Use the native-path streaming methods for large files. V2 MJKSMAP anchor registration records an externally confirmed anchor; it does not submit a blockchain transaction.

## Add the dependency

```toml
[dependencies]
tauri-plugin-majik-signature-client = "2.3.2"
```

The plugin depends on the published `majik-signature-client` crate. It does not require a sibling checkout or a local `path` dependency.

## Register the plugin with a shared SQLite connection

The signature client and the host application must use the same SQLite connection when they share the app database. The `SharedConnection` type exported by `majik-signature-client` is an `Arc<Mutex<rusqlite::Connection>>`. The client 2.1.x line uses `rusqlite 0.44.x`; host applications that construct the connection directly should use the same rusqlite line.

```rust
use std::sync::{Arc, Mutex};
use majik_signature_client::SharedConnection;
use tauri::Manager;

// In your Tauri builder's .setup(|app| { ... }) callback, after opening
// and configuring the SQLCipher connection:
let connection: SharedConnection = Arc::new(Mutex::new(open_sqlcipher_connection(app)?));

// Keep using this same connection for your app-owned database commands.
app.manage(AppDatabaseState(Arc::clone(&connection)));

// Register the signature plugin.
app.handle().plugin(
    tauri_plugin_majik_signature_client::init(Arc::clone(&connection))
)?;
```

`open_sqlcipher_connection` and `AppDatabaseState` above represent the host application's existing database setup and state types. Apply your SQLCipher key before any query is executed, then pass the initialized connection to the plugin.

The plugin constructs `SignatureClient` with this shared connection, manages a single `SigHandle`, and forwards the client's key and signature events to the webview. The client performs its storage hydration when the frontend opens the session.

## Enable the plugin capability

Add the plugin's default permission set to the capability used by the target webview:

```json
{
  "permissions": [
    "core:default",
    "majik-signature-client:default"
  ]
}
```

The crate ships `permissions/default.toml` and generates per-command allow/deny permissions through `build.rs`. The default permission set enables the plugin's full command API. Applications with a stricter permission model can grant only the individual `majik-signature-client:allow-*` permissions they need instead.

## Use the Rust handle from other Tauri subsystems

The plugin publicly exports `SigHandle` for host-side Rust code such as hot-folder processing, CLI bridges, and application services:

```rust
use tauri::Manager;
use tauri_plugin_majik_signature_client::SigHandle;

let handle = app.state::<SigHandle>();

// Synchronous access is intended for short host-side operations.
let result = handle.with_client(|client| {
    client.is_signing_session_active()
});
```

For operations that may block, use the async command API or move work to an appropriate blocking task. `SigHandle::run` executes client operations on Tauri's blocking pool.

## Frontend integration

Use the companion TypeScript package `@majikah/majik-signature-client-tauri`. It extends the key-client facade and invokes this plugin by its registered name, `majik-signature-client`.

```ts
import { MajikSignatureClientTauri } from "@majikah/majik-signature-client-tauri";

const client = await MajikSignatureClientTauri.open({
  onUnlockRequested: async (accountId) => requestPassphrase(accountId),
});

const accounts = client.listOwnAccounts(); // synchronous read-model
await client.createAccount({ mnemonic, passphrase, label: "Main" });
await client.signFile({ input: { path: "/path/to/document.pdf" } });
```

The frontend facade keeps a small synchronous read-model for account state. Commands and mutations execute in Rust. Existing `FileInput` commands accept `{ path }` or small inline base64 payloads, but those legacy operations still materialize the file in memory (with the client's 1 GiB default limit). Use the native-path streaming commands below for large media and documents; they never transfer source-file bytes through the webview.

## Version-aware buffered signing and verification

The 2.3.2 plugin exposes additive commands backed by `majik_signature_client::ipc::versioned`:

| Command | Behavior |
|---|---|
| `sign_text_versioned` / `verify_text_versioned` | V2-default text signing and V1/V2 text verification |
| `sign_file_versioned` | V2-default embedded signing, with an explicit V1 option |
| `sign_file_detached_versioned` | V2-default detached signing, with an explicit V1 option |
| `verify_file_versioned` | Embedded V1/V2 detection and explicit-version detached verification |

These commands accept one `args` object matching the Rust client's camelCase IPC DTOs. Signing defaults to protocol V2; set `options.protocolVersion: 1` and supply `options.v1` for legacy V1 output. The existing `sign_text`, `sign_file`, `sign_file_detached`, and verification commands remain unchanged and retain their V1 compatibility behavior.

V2 results preserve the complete signature record and algorithm-tagged hash. File verification also preserves the complete V2 per-signer and envelope-integrity result; it is not coerced into the legacy V1 verification shape.

## Path-based streaming file operations

Use the streaming commands when files may be large (including multi-gigabyte MOV/MP4 files). These commands accept native paths directly; they do not call the legacy `FileInput::load()` path, return base64 file contents, or copy the entire source into the encrypted history log.

| Command | Purpose |
|---|---|
| `sign_file_embedded_stream` | Stream-sign a file and atomically publish the signed output |
| `sign_file_detached_stream` | Stream-sign a file and atomically publish a small `.mjksig` sidecar |
| `verify_file_embedded_stream` | Verify an embedded signature from a native path |
| `verify_file_detached_stream` | Verify a native file against a native `.mjksig` sidecar |
| `sign_file_embedded_stream_with_prior` / `sign_file_detached_stream_with_prior` | V1 compatibility revision workflows |
| `sign_file_embedded_stream_with_prior_v2` | Verify the prior V2 signed file path and append an embedded V2 revision |
| `sign_file_detached_stream_with_prior_v2` | Verify the prior file path and V2 sidecar, then append a detached V2 revision |
| `cancel_stream` | Cancel an active streaming operation by its operation ID |

The plugin profiles available RAM (including common cgroup v1/v2 limits) and recommends a bounded automatic chunk size. It uses `sysinfo` 0.40.4, whose `System::new()` can fail; a failed probe falls back to finite cgroup memory limits when available, otherwise to a conservative low-memory recommendation. Explicit TypeScript `chunkSize` overrides are honored within 64 KiB–64 MiB. If an allocation returns the stable `memoryAllocation` error, the plugin retries with the lower system recommendation and then progressively smaller sizes unless `strictChunkSize` is enabled. Progress events identify the attempt and effective chunk size so the frontend can reset progress when a retry begins. Fallible allocation catches ordinary reservation failures; no in-process Rust strategy can guarantee recovery if the operating system terminates the process under severe memory pressure.

The `get_system_profile` and `get_recommended_streaming_config` commands expose the same profile and recommendation for diagnostics; streaming commands resolve the recommendation internally at operation start.

Each streaming request carries a unique `operationId`, native `inputPath` and `outputPath` values, and optional `streaming` settings: `chunkSize` (64 KiB–64 MiB; omitted defaults to a system recommendation; 1 MiB is the Rust client fallback) and `maxBytes` (no default total-file-size cap). Signing accepts an `overwrite` flag; it defaults to `false`. Revision methods require `priorFilePath`; the legacy in-memory `priorFile` / `priorSignedFile` option is rejected for these methods.

### Signature protocol selection (2.3.1)

The single-file embedded and detached streaming commands default to signature protocol V2, matching the Rust client's V2-default streaming API. The returned `signature` is the complete V1 or V2 record and includes `protocolVersion`.

- Omit `protocolVersion` or set it to `2` to create V2 signatures.
- Set `protocolVersion: 1` to explicitly create a legacy V1 signature.
- Use the optional `v2` object for `algorithms`, `hashAlgorithm`, `policy`, `expectedSigners`, `fileVersion`, and detached `tsa` / `trustedTsaSigner` options.
- V2 verification is version-aware and returns the full `FileVerificationV2` structure, including per-signer key sources, content validity, policy integrity, revision-chain integrity and seal integrity. Use `target.accountId`, `target.contactId`, or `v2.expectedSigners` to provide independent trust. Embedded signer keys are not independent identity proof.
- The original `sign_file_embedded_stream_with_prior` and `sign_file_detached_stream_with_prior` commands remain V1 compatibility operations. Use the explicit `_v2` command variants for prior-path V2 revisions.
- The original `sign_batch_detached_paths_stream` and `verify_mjks_map_paths_stream` commands remain V1 compatibility operations. Use `sign_batch_detached_paths_stream_v2` and `verify_v2_mjks_map_paths_stream` for format-aware native-path V2 batches.
- V2 MJKSMAP verification accepts algorithm-indexed `expectedSigners`; embedded keys are self-asserted and must be explicitly enabled when no independent signer keys are supplied. `requiredAlgorithms` enforces the complete exact algorithm set; `mimeType` is a fallback only when an input has no explicit MIME override.


Progress is emitted on the dedicated `majik-signature-client:stream-progress` event channel as `{ type: "stream-progress", payload: { operationId, bytesProcessed, totalBytes } }`. This separate channel avoids refreshing the signature read-model for high-frequency progress notifications. Invoke `cancel_stream` with the same `operationId` to request cancellation. Cancellation is checked between bounded read/write steps and can be requested without acquiring the signature client's mutex. The returned signing result contains signature metadata and output path/size only, never the source file bytes.

Streaming supports PDF, MP4/MOV, PNG/JPEG, MP3/FLAC, standard RIFF WAV, Office/ODF ZIP containers, Matroska/WebM, and the client's universal-trailer fallback. MP4/MOV embedded rewriting is intentionally restricted to layouts where a final `moov` follows `mdat`; unsafe layouts should use detached signing. Office archives are staged on disk with bounded metadata (32 MiB central directory and 8 MiB embedded signature entry) and the core 512 MiB total uncompressed-content limit. Text/markup, MSIX/AppX, generic unrecognized ZIP, and RF64 WAV are not supported by the streaming API. Refer to the Rust client crate documentation for the format-specific constraints.

For example, listen for the progress event before invoking a command:

```ts
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const operationId = crypto.randomUUID();
const unlisten = await listen("majik-signature-client:event", ({ payload }) => {
  if (payload.type === "stream-progress" && payload.payload.operationId === operationId) {
    console.log(payload.payload.bytesProcessed, payload.payload.totalBytes);
  }
});

try {
  await invoke("plugin:majik-signature-client|sign_file_embedded_stream", {
    args: {
      operationId,
      inputPath: "/path/to/large-video.mov",
      outputPath: "/path/to/large-video.signed.mov",
      options: { mimeType: "video/quicktime" },
      streaming: { chunkSize: 1048576 },
      overwrite: false
    }
  });
} finally {
  unlisten();
}
```


## Native-path streaming batches (V1 and V2)

Version 1.6.0 adds native detached batch signing and MJKSMAP streaming verification. Source documents remain on disk and do not cross the webview IPC boundary. The Rust core validates the full manifest metadata before opening source files. Version 2.3.1 adds explicit V2 variants; the original command names remain V1 compatibility paths.

\x60\x60\x60ts
const unsubscribe = client.onStreamProgress((progress) => {
  // Batch events also include fileIndex, totalFiles and path.
  console.info(progress.path, progress.bytesProcessed, progress.totalBytes);
});

const signed = await client.signBatchDetachedPathsStream({
  operationId: crypto.randomUUID(),
  inputs: [
    { manifestPath: "contracts/nda.pdf", sourcePath: "/data/contracts/nda.pdf" },
    { manifestPath: "media/demo.mov", sourcePath: "/data/media/demo.mov" },
  ],
  mapOutputPath: "/data/output/contracts.mjksmap",
  options: { mode: "map", continueOnError: true },
  streaming: { chunkSize: 4 * 1024 * 1024, maxBytesPerFile: 10 * 1024 * 1024 * 1024 },
});

const verification = await client.verifyMjksMapPathsStream({
  operationId: crypto.randomUUID(),
  mapPath: "/data/output/contracts.mjksmap",
  inputs: [
    { manifestPath: "contracts/nda.pdf", sourcePath: "/data/contracts/nda.pdf" },
    { manifestPath: "media/demo.mov", sourcePath: "/data/media/demo.mov" },
  ],
  target: { accountId: client.getActiveAccountId()! }, // trusted key is required
  streaming: { chunkSize: 4 * 1024 * 1024 },
});

unsubscribe();
\x60\x60\x60

Separate output mode requires outputDir instead of mapOutputPath and writes unique numbered sidecars. MJKSMAP verification requires a trusted account, contact or address key; it does not fall back to a self-reported key. Batch inputs are limited to 10,000 entries, 4,096 UTF-16 code units per native/manifest path, 1,024 UTF-16 code units per MIME value, and 8 MiB aggregate path/MIME request metadata. MJKSMAP input is capped at 64 MiB. Chunk sizes are limited to 64 KiB–64 MiB, matching the current Rust client API. maxBytesPerFile is optional; when omitted, there is no arbitrary total-size cap per source file.

The plugin revalidates streaming inputs in Rust independently of TypeScript facade checks. This includes path/metadata bounds, 1–128 character restricted ASCII operation IDs, a maximum of four active or queued streaming operations, and envelope/MJKSMAP size limits.

## SignRoom V4 file metadata

The `encrypt_signroom_file` command encrypts a shared MJKB V4 container for the session owner and pinned recipients. Its result includes `recordId` and a full schema-v1 `fileJson` record, alongside the encrypted file, plaintext content hash, original filename, MIME type, and encrypted size. The JSON schema version is independent of the MJKB wire version.

The `fileJson` object follows the Rust client's TypeScript-compatible `MajikFileJSON` record shape. It is application metadata for persistence and hydration; the authenticated metadata inside the MJKB V4 container remains authoritative for decryption and integrity. The companion TypeScript facade should model `recordId` and `fileJson` on its `EncryptSignRoomFileResult` type.

## Crypto-agile key registry and MJKKEY

The plugin exposes the same crypto-agile key registry operations as the underlying Majik Key Client:

- `supported_key_ids` lists the algorithms supported by the installed core.
- `list_account_keys` returns an account's registered key metadata and public keys. It does not return private key bytes.
- `has_account_key` and `has_account_keys` check whether one or more algorithms are registered for an account.
- `add_account_keys` enables additional algorithms on an existing account. It requires the account ID, requested key IDs, mnemonic and current passphrase. The native argument type zeroizes the mnemonic and passphrase when dropped.
- `export_account_mjkkey` returns the complete account as an encrypted MJKKEY container. The underlying client locks and persists the account before returning the encrypted bytes.
- `import_account_mjkkey` accepts the encrypted container bytes and optional contact metadata. The imported account remains locked until explicitly unlocked.

These operations are backed by `majik-key-client 1.4.0` through `majik-signature-client 2.1.0`. The plugin only forwards typed inputs and results; private key material remains inside the Rust account model.

## Command surface

The generated wire contract is maintained in [`contract/commands.json`](contract/commands.json). It records every command name, its Tauri argument list, return type, plugin version, event channel, and event names.

The 198 commands cover:

| Area | Operations |
|---|---|
| Session and accounts | Open session, snapshot, hydrate, mnemonic generation, account creation/import/export, account selection, lock/unlock, passphrase changes, capability checks, keystore migration and restore |
| Crypto-agile key registry | List supported key IDs and account key metadata, query key presence, add registry keys, and import/export encrypted MJKKEY account containers |
| State and preferences | Client state get/set/remove/list; get/set/reset user preferences |
| Signing sessions | Begin, end, force-end and inspect signing sessions |
| Contacts and groups | Contact lookup/CRUD/import/export, Majikah status, block/unblock, group CRUD and membership/favorites operations |
| Stamps | Create, list, hydrate, lock, inspect, decrypt, replace, rename and remove stamps |
| Signing and TSA | Text signing, embedded/detached signing, buffered V2 detached TSA attachment, V2 SignRoom session signing, V2 TSA issuance/verification, V2 embedded batch signing and mixed V1/V2 batch verification |
| Verification | Text, embedded, detached, all-signature, chain, revision, signature extraction and signature stripping; version-aware record parsing and full-content/commitment/digest verification |
| Sealing and anchoring | V1 seal, verify seal, inspect seal; V2 seal, inspect/verify seal integrity, check anchor eligibility and embed a confirmed chain anchor |
| Signature maps | V1 map compatibility, V2 detached MJKSMAP map/separate batch signing, V2 MJKSMAP file verification, map description and signing-order verification |
| Backups | Back up, inspect, read, restore and selectively restore contacts, stamps and application data |
| Logs | List, clear, restart and hydrate history/activity logs |

The command list includes both `get_snapshot` (the inherited key-client facade command) and `snapshot` (the existing signature-facade compatibility method). The detached-chain and detached-revision verification commands are included and call the corresponding Rust IPC operations.

Not every public Rust method is a separate IPC command. Internal accessors, subscription plumbing, closure-based helpers, and APIs that return non-serializable Rust references remain Rust-only by design. The command set exposes the serializable application operations defined by `majik_signature_client::ipc::ops`, together with the inherited key-client IPC operations required by the frontend facade.

## Events

The plugin forwards events on `majik-signature-client:event`. Each event uses the `{ "type": "...", "payload": ... }` envelope expected by the TypeScript facade.

The primary event channel includes the key-client lifecycle events (account creation/removal/update, active-account changes, lock/unlock, errors and backup restore) and signature-client state events:

- `sign`
- `verify`
- `new-stamp`
- `removed-stamp`
- `new-contact`
- `new-contact-group`
- `removed-contact`
- `removed-contact-group`
- `contact-group-change`
- `history-log`
- `activity-log`

High-volume streaming progress notifications are emitted separately on `majik-signature-client:stream-progress` as `{ type: "stream-progress", payload: { operationId, bytesProcessed, totalBytes } }`. This keeps progress updates out of the inherited snapshot-refresh event pipeline.

## Locking and shutdown

`lock_account` and `lock_all_accounts` also ask the signature client to lock decrypted stamp material. On Tauri application exit, the plugin best-effort locks all accounts and stamps again. If the application hides to the system tray without exiting, the host application should explicitly call `lockAllAccounts()` when its security policy requires locking on minimize.

## Regenerate and verify the command surface

`gen.py` is the single source of truth for command definitions. It generates:

- `src/commands.rs`
- `src/lib.rs` command registration
- The hand-written native-path streaming handlers in `src/stream_commands.rs` are checked against the contract by `tests/check_generated.py`
- `build.rs` permission generation manifest
- `permissions/default.toml`
- `contract/commands.json`

After changing the command table, run:

```bash
python3 gen.py
python3 tests/check_generated.py
```

The contract check verifies both generated command groups, their Tauri handler registrations, the build manifest, and the default permission list against the same unique command set.

## Compatibility

- `tauri-plugin-majik-signature-client` `2.3.2`
- `majik-signature-client` `2.3.2`
- Tauri `2.13.x`
- Rust `1.95` or newer

---

## License

[Apache-2.0](LICENSE) — free for personal and commercial use.

---

## Author

Developed by **Josef Elijah Fabian (Zelijah)** | [Majikah Solutions OPC](https://majikah.solutions/about)

**Developer**: [Josef Elijah Fabian](https://github.com/jedlsf)
**GitHub**: [https://github.com/Majikah](https://github.com/Majikah)
**Project Repository**: [https://github.com/Majikah/tauri-plugin-majik-signature-client](https://github.com/Majikah/tauri-plugin-majik-signature-client)

---

## Contact

- **Business Email**: [business@majikah.solutions](mailto:business@majikah.solutions)
- **Official Website**: [https://www.thezelijah.world](https://www.thezelijah.world)
- **Majikah Ecosystem**: [https://majikah.solutions](https://majikah.solutions)
