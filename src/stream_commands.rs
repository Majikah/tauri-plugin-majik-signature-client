//! Native-path streaming commands. These deliberately accept paths rather than FileInput so
//! large files never travel through the webview as base64 or get materialized by FileInput::load.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use majik_signature_client::ipc::dto::{
    resolve_signers, BatchModeDto, BatchSummaryDto, CtxDto, FailureDto, FileVerifyDto,
    MapVerifyDto, ResolvedTarget, SignDetachedOptionsDto, SignFileOptionsDto, VerifyTargetDto,
};
use majik_signature_client::ipc::input::{FileInput, LoadLimits};
use majik_signature_client::logs::HistorySource;
use majik_signature_client::majik_signature::core::hash::HashAlgorithmId;
use majik_signature_client::majik_signature::protocol::v2::batch::{
    BatchSignModeV2, BatchSignOptionsV2, BatchSignResultV2,
};
use majik_signature_client::majik_signature::protocol::v2::mjksmap::MajikSignatureMapV2;
use majik_signature_client::majik_signature::protocol::v2::types::{
    FileVersionV2Input, MajikTimestampV2,
};
use majik_signature_client::majik_signature::{
    BatchSignMode, BatchSignOptions, BatchSignResult, EnvelopeInput, EnvelopeInputV2,
    EnvelopePolicyOptionsV2, ExpectedSignerV2, FileVerifyResultV2, FileVerifyStatusV2,
    SignFileV2Options, StreamingHashProgress, VerificationKeySourceV2, VerifyFileV2Options,
};
use majik_signature_client::{
    write_atomic_bytes, BatchStreamingFileOptions, MjksMapStreamingVerifyOptionsV2, OpContext,
    SignDetachedFileOptions, SignFileOptions, SignatureClient, SignatureClientError, SignerRefV2,
    StreamingBatchPathInput, StreamingBatchProgress, StreamingDetachedSignResult,
    StreamingDetachedSignResultV2, StreamingEmbeddedSignResult, StreamingEmbeddedSignResultV2,
    StreamingFileOptions, StreamingOutput,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::handle::SigHandle;
use crate::system_resources::{RecommendedStreamingConfig, SystemProfile, SystemResourceManager};

type Res<T> = Result<T, SignatureClientError>;

/// All limits are revalidated in Rust even when the TypeScript facade checks first.
const MIN_CHUNK_SIZE: usize = 64 * 1024;
/// Maximum chunk size supported by the current Rust client streaming API.
const MAX_CHUNK_SIZE: usize = 64 * 1024 * 1024;
const MAX_ENVELOPE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_MAP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_NATIVE_PATH_CHARS: usize = 4_096;
const MAX_OPERATION_ID_BYTES: usize = 128;
const MAX_STREAMING_BATCH_FILES: usize = 10_000;
const MAX_BATCH_METADATA_BYTES: usize = 8 * 1024 * 1024;
const MAX_BATCH_EXPECTED_SIGNERS: usize = 1_000;
const STREAM_PROGRESS_EVENT_CHANNEL: &str = "majik-signature-client:stream-progress";

/// Wire-level stream controls validated before native paths are opened.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingFileOptionsDto {
    /// Preferred read/write chunk size. Omit or set to null for the current system recommendation.
    pub chunk_size: Option<usize>,
    /// Disable fallback when an explicit chunk-size allocation fails.
    pub strict_chunk_size: Option<bool>,
    /// Optional maximum size for the current file and any prior revision file.
    pub max_bytes: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingEmbeddedSignArgs {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    /// Omit or use 2 for current V2 streaming; use 1 for explicit legacy V1 output.
    #[serde(default)]
    pub protocol_version: Option<u8>,
    /// Algorithm-agile options used when protocolVersion is 2.
    #[serde(default)]
    pub v2: Option<StreamingSignV2OptionsDto>,
    #[serde(default)]
    pub options: SignFileOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingDetachedSignArgs {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    /// Omit or use 2 for current V2 streaming; use 1 for explicit legacy V1 output.
    #[serde(default)]
    pub protocol_version: Option<u8>,
    /// Algorithm-agile options used when protocolVersion is 2.
    #[serde(default)]
    pub v2: Option<StreamingSignV2OptionsDto>,
    #[serde(default)]
    pub options: SignDetachedOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingEmbeddedRevisionArgs {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    pub prior_file_path: String,
    #[serde(default)]
    pub options: SignFileOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingDetachedRevisionArgs {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    pub prior_file_path: String,
    #[serde(default)]
    pub options: SignDetachedOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingEmbeddedRevisionV2Args {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    pub prior_file_path: String,
    #[serde(default)]
    pub v2: Option<StreamingSignV2OptionsDto>,
    #[serde(default)]
    pub options: SignFileOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingDetachedRevisionV2Args {
    pub operation_id: String,
    pub input_path: String,
    pub output_path: String,
    pub prior_file_path: String,
    #[serde(default)]
    pub v2: Option<StreamingSignV2OptionsDto>,
    #[serde(default)]
    pub options: SignDetachedOptionsDto,
    #[serde(default)]
    pub ctx: CtxDto,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingVerifyArgs {
    pub operation_id: String,
    pub input_path: String,
    /// Omit or use 2 for version-aware V2 streaming verification; use 1 for legacy V1 only.
    #[serde(default)]
    pub protocol_version: Option<u8>,
    /// Additional V2 trust and format options.
    #[serde(default)]
    pub v2: Option<StreamingVerifyV2OptionsDto>,
    #[serde(default)]
    pub target: VerifyTargetDto,
    #[serde(default)]
    pub source: Option<HistorySource>,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingDetachedVerifyArgs {
    pub operation_id: String,
    pub input_path: String,
    pub envelope_path: String,
    /// Omit or use 2 for version-aware V2 streaming verification; use 1 for legacy V1 only.
    #[serde(default)]
    pub protocol_version: Option<u8>,
    /// Additional V2 trust and format options.
    #[serde(default)]
    pub v2: Option<StreamingVerifyV2OptionsDto>,
    #[serde(default)]
    pub target: VerifyTargetDto,
    #[serde(default)]
    pub source: Option<HistorySource>,
    #[serde(default)]
    pub streaming: StreamingFileOptionsDto,
}

/// Algorithm-agile options for native-path V2 streaming operations.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingSignV2OptionsDto {
    /// Registered signature algorithm IDs; omission uses Ed25519 + ML-DSA-87.
    pub algorithms: Option<Vec<String>>,
    /// Namespaced V2 hash algorithm ID, e.g. "hash:sha-512".
    pub hash_algorithm: Option<String>,
    /// Optional signer admission and algorithm policy for a new envelope.
    pub policy: Option<EnvelopePolicyOptionsV2>,
    /// Trusted signer references or complete algorithm-indexed public-key descriptors.
    pub expected_signers: Option<Vec<StreamingSignerRefV2Dto>>,
    /// Existing detached V2 MJKSIG container to extend; bounded to MAX_ENVELOPE_BYTES.
    pub existing_envelope: Option<FileInput>,
    /// Optional exact next file-version entry supplied by a workflow service.
    pub file_version: Option<FileVersionV2Input>,
    /// Optional V2 TSA token for detached signing.
    pub tsa: Option<MajikTimestampV2>,
    /// Independently trusted TSA signer used to validate the token before attachment.
    pub trusted_tsa_signer: Option<ExpectedSignerV2>,
    /// Force the generic universal-trailer handler.
    #[serde(default)]
    pub force_fallback: bool,
}

/// V2 signer source accepted by native streaming commands.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum StreamingSignerRefV2Dto {
    /// Resolve a locally stored contact.
    Contact { contact_id: String },
    /// Resolve a locally stored account.
    Account { account_id: String },
    /// Use an independently supplied algorithm-indexed public-key set.
    Expected(ExpectedSignerV2),
}

/// Additional V2 verification policy for native-path streaming.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingVerifyV2OptionsDto {
    /// Additional expected signer references or independently trusted public keys.
    pub expected_signers: Option<Vec<StreamingSignerRefV2Dto>>,
    /// Permit embedded keys for signers not supplied by the caller.
    pub allow_embedded_signers: Option<bool>,
    /// Require this signer to be present and valid in the returned result.
    pub expected_signer_id: Option<String>,
    /// MIME type override.
    pub mime_type: Option<String>,
    /// Force the generic universal-trailer handler.
    #[serde(default)]
    pub force_fallback: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StreamingOutputDto {
    path: String,
    size_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingSignResultDto {
    signature: serde_json::Value,
    protocol_version: u8,
    output: StreamingOutputDto,
    source_size_bytes: u64,
    handler: String,
    mime_type: String,
}

impl From<StreamingEmbeddedSignResult> for StreamingSignResultDto {
    fn from(result: StreamingEmbeddedSignResult) -> Self {
        Self {
            signature: serde_json::to_value(result.signature.to_json())
                .expect("signature JSON is serializable"),
            protocol_version: 1,
            output: StreamingOutputDto {
                path: result.output.path,
                size_bytes: result.output.size_bytes,
            },
            source_size_bytes: result.source_size_bytes,
            handler: result.handler,
            mime_type: result.mime_type,
        }
    }
}

impl From<StreamingEmbeddedSignResultV2> for StreamingSignResultDto {
    fn from(result: StreamingEmbeddedSignResultV2) -> Self {
        Self {
            signature: serde_json::to_value(result.signature.to_json())
                .expect("signature JSON is serializable"),
            protocol_version: 2,
            output: StreamingOutputDto {
                path: result.output.path,
                size_bytes: result.output.size_bytes,
            },
            source_size_bytes: result.source_size_bytes,
            handler: result.handler,
            mime_type: result.mime_type,
        }
    }
}

impl From<StreamingDetachedSignResult> for StreamingSignResultDto {
    fn from(result: StreamingDetachedSignResult) -> Self {
        Self {
            signature: serde_json::to_value(result.signature.to_json())
                .expect("signature JSON is serializable"),
            protocol_version: 1,
            output: StreamingOutputDto {
                path: result.output.path,
                size_bytes: result.output.size_bytes,
            },
            source_size_bytes: result.source_size_bytes,
            handler: result.handler,
            mime_type: result.mime_type,
        }
    }
}

impl From<StreamingDetachedSignResultV2> for StreamingSignResultDto {
    fn from(result: StreamingDetachedSignResultV2) -> Self {
        Self {
            signature: serde_json::to_value(result.signature.to_json())
                .expect("signature JSON is serializable"),
            protocol_version: 2,
            output: StreamingOutputDto {
                path: result.output.path,
                size_bytes: result.output.size_bytes,
            },
            source_size_bytes: result.source_size_bytes,
            handler: result.handler,
            mime_type: result.mime_type,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StreamingProgressPayload {
    operation_id: String,
    bytes_processed: u64,
    total_bytes: Option<u64>,
    attempt: usize,
    effective_chunk_size: usize,
    adaptive_fallback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_files: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct StreamingProgressEvent {
    #[serde(rename = "type")]
    event_type: &'static str,
    payload: StreamingProgressPayload,
}

/// Validate bounded text values before they are processed by native code.
fn validate_bounded_text(value: &str, field: &str, max_utf16: usize) -> Res<()> {
    if value.encode_utf16().count() > max_utf16
        || value.chars().any(|character| {
            matches!(
                character,
                '\u{0000}'..='\u{001f}'
                    | '\u{007f}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}'
            )
        })
    {
        return Err(SignatureClientError::Invalid(format!(
            "{field} exceeds its supported length or contains unsafe characters"
        )));
    }
    Ok(())
}

/// Validate a native filesystem path without introducing a path-sandbox policy. The host app's
/// Tauri capabilities and OS permissions remain the authority for filesystem access.
fn validate_native_path(path: &str, field: &str) -> Res<()> {
    if path.trim().is_empty() {
        return Err(SignatureClientError::Invalid(format!(
            "{field} must not be empty"
        )));
    }
    validate_bounded_text(path, field, MAX_NATIVE_PATH_CHARS)
}

/// Operation IDs are correlation tokens and must remain small, ASCII and predictable.
fn validate_operation_id(id: &str) -> Res<()> {
    if id.is_empty()
        || id.len() > MAX_OPERATION_ID_BYTES
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    {
        return Err(SignatureClientError::Invalid(
            "Streaming operationId must be 1–128 restricted ASCII bytes".into(),
        ));
    }
    Ok(())
}

fn validate_streaming_options(options: &StreamingFileOptionsDto) -> Res<()> {
    if let Some(size) = options.chunk_size {
        if !(MIN_CHUNK_SIZE..=MAX_CHUNK_SIZE).contains(&size) {
            return Err(SignatureClientError::Invalid(format!(
                "Streaming chunk size must be between {MIN_CHUNK_SIZE} and {MAX_CHUNK_SIZE} bytes"
            )));
        }
    }
    Ok(())
}

fn validate_signing_metadata(
    content_type: Option<&str>,
    timestamp: Option<&str>,
    mime_type: Option<&str>,
    valid_until: Option<&str>,
    message: Option<&str>,
    expected_signers: usize,
) -> Res<()> {
    for (value, field, limit) in [
        (content_type, "contentType", 1_024usize),
        (timestamp, "timestamp", 128usize),
        (mime_type, "mimeType", 1_024usize),
        (valid_until, "validUntil", 128usize),
        (message, "message", 4_096usize),
    ] {
        if let Some(value) = value {
            validate_bounded_text(value, field, limit)?;
        }
    }
    if expected_signers > MAX_BATCH_EXPECTED_SIGNERS {
        return Err(SignatureClientError::Invalid(format!(
            "expectedSigners exceeds the {MAX_BATCH_EXPECTED_SIGNERS}-entry limit"
        )));
    }
    Ok(())
}

fn validate_signer_refs(
    refs: Option<&[majik_signature_client::ipc::dto::SignerRefDto]>,
) -> Res<()> {
    let Some(refs) = refs else {
        return Ok(());
    };
    if refs.len() > MAX_BATCH_EXPECTED_SIGNERS {
        return Err(SignatureClientError::Invalid(format!(
            "expectedSigners exceeds the {MAX_BATCH_EXPECTED_SIGNERS}-entry limit"
        )));
    }
    for item in refs {
        match item {
            majik_signature_client::ipc::dto::SignerRefDto::Contact { contact_id } => {
                validate_bounded_text(contact_id, "expectedSigners.contactId", 256)?;
            }
            majik_signature_client::ipc::dto::SignerRefDto::Account { account_id } => {
                validate_bounded_text(account_id, "expectedSigners.accountId", 256)?;
            }
            majik_signature_client::ipc::dto::SignerRefDto::Expected(expected) => {
                validate_bounded_text(&expected.signer_id, "expectedSigners.signerId", 256)?;
                validate_bounded_text(
                    &expected.ed_public_key,
                    "expectedSigners.edPublicKey",
                    1_024,
                )?;
                validate_bounded_text(
                    &expected.ml_dsa_public_key,
                    "expectedSigners.mlDsaPublicKey",
                    8_192,
                )?;
            }
        }
    }
    Ok(())
}

fn validate_file_input_metadata(input: &FileInput, field: &str) -> Res<()> {
    match input {
        FileInput::Path { path, mime_type } => {
            validate_native_path(path, field)?;
            if let Some(mime) = mime_type {
                validate_bounded_text(mime, "mimeType", 1_024)?;
            }
        }
        FileInput::Bytes {
            data,
            name,
            mime_type,
        } => {
            let max_encoded = MAX_ENVELOPE_BYTES.div_ceil(3) * 4;
            if data.trim().len() as u64 > max_encoded {
                return Err(SignatureClientError::Invalid(format!(
                    "{field} exceeds the 16 MiB inline envelope limit"
                )));
            }
            if let Some(name) = name {
                validate_bounded_text(name, "fileName", MAX_NATIVE_PATH_CHARS)?;
            }
            if let Some(mime) = mime_type {
                validate_bounded_text(mime, "mimeType", 1_024)?;
            }
        }
    }
    Ok(())
}

fn validate_streaming_v2_signer_refs(refs: Option<&[StreamingSignerRefV2Dto]>) -> Res<()> {
    let Some(refs) = refs else {
        return Ok(());
    };
    if refs.len() > MAX_BATCH_EXPECTED_SIGNERS {
        return Err(SignatureClientError::Invalid(
            "V2 expectedSigners exceeds the configured streaming limit.".into(),
        ));
    }
    for (index, reference) in refs.iter().enumerate() {
        match reference {
            StreamingSignerRefV2Dto::Contact { contact_id } => {
                validate_bounded_text(contact_id, "v2.expectedSigners.contactId", 256)?;
            }
            StreamingSignerRefV2Dto::Account { account_id } => {
                validate_bounded_text(account_id, "v2.expectedSigners.accountId", 256)?;
            }
            StreamingSignerRefV2Dto::Expected(expected) => {
                validate_v2_expected_signer(expected, &format!("v2.expectedSigners[{index}]"))?;
            }
        }
    }
    Ok(())
}

fn validate_v2_expected_signer(expected: &ExpectedSignerV2, field: &str) -> Res<()> {
    validate_bounded_text(&expected.signer_id, &format!("{field}.signerId"), 256)?;
    if expected.keys.is_empty() || expected.keys.len() > 32 {
        return Err(SignatureClientError::Invalid(format!(
            "{field}.keys must contain 1–32 registered signature keys."
        )));
    }
    let mut seen = std::collections::HashSet::with_capacity(expected.keys.len());
    for (index, key) in expected.keys.iter().enumerate() {
        validate_bounded_text(&key.id, &format!("{field}.keys[{index}].id"), 128)?;
        validate_bounded_text(
            &key.public_key,
            &format!("{field}.keys[{index}].publicKey"),
            32_768,
        )?;
        if !seen.insert(key.id.as_str()) {
            return Err(SignatureClientError::Invalid(format!(
                "{field}.keys contains a duplicate algorithm identifier."
            )));
        }
    }
    Ok(())
}

fn validate_streaming_v2_sign_options(
    base: &SignFileOptionsDto,
    extra: Option<&StreamingSignV2OptionsDto>,
) -> Res<()> {
    validate_sign_file_dto(base)?;
    if base
        .expected_signers
        .as_ref()
        .is_some_and(|refs| !refs.is_empty())
    {
        return Err(SignatureClientError::Invalid(
            "V2 streaming signer references must be supplied through v2.expectedSigners.".into(),
        ));
    }
    if base.prior_signed_file.is_some() {
        return Err(SignatureClientError::Invalid(
            "V2 streaming does not accept the legacy priorSignedFile input.".into(),
        ));
    }
    if let Some(extra) = extra {
        if let Some(algorithms) = extra.algorithms.as_deref() {
            if algorithms.len() > 32 {
                return Err(SignatureClientError::Invalid(
                    "V2 algorithms exceeds the 32-entry limit.".into(),
                ));
            }
            let mut seen = std::collections::HashSet::with_capacity(algorithms.len());
            for algorithm in algorithms {
                validate_bounded_text(algorithm, "v2.algorithms[]", 128)?;
                if !seen.insert(algorithm.as_str()) {
                    return Err(SignatureClientError::Invalid(
                        "V2 algorithms must not contain duplicates.".into(),
                    ));
                }
            }
        }
        if let Some(hash) = extra.hash_algorithm.as_deref() {
            validate_bounded_text(hash, "v2.hashAlgorithm", 128)?;
        }
        validate_streaming_v2_signer_refs(extra.expected_signers.as_deref())?;
        if let Some(signer) = extra.trusted_tsa_signer.as_ref() {
            validate_v2_expected_signer(signer, "v2.trustedTsaSigner")?;
            if extra.tsa.is_none() {
                return Err(SignatureClientError::Invalid(
                    "v2.trustedTsaSigner requires a v2.tsa token.".into(),
                ));
            }
        }
        if let Some(envelope) = extra.existing_envelope.as_ref() {
            validate_file_input_metadata(envelope, "v2.existingEnvelope")?;
        }
    }
    Ok(())
}

fn validate_streaming_v2_verify_options(
    base: &VerifyTargetDto,
    extra: Option<&StreamingVerifyV2OptionsDto>,
) -> Res<()> {
    if base.address.is_some() {
        return Err(SignatureClientError::Invalid(
            "V2 streaming verification requires algorithm-indexed signer keys; wallet address targets are not supported.".into(),
        ));
    }
    if let Some(extra) = extra {
        validate_streaming_v2_signer_refs(extra.expected_signers.as_deref())?;
        if let Some(expected_signer_id) = extra.expected_signer_id.as_deref() {
            validate_bounded_text(expected_signer_id, "v2.expectedSignerId", 256)?;
        }
        if let Some(mime_type) = extra.mime_type.as_deref() {
            validate_bounded_text(mime_type, "v2.mimeType", 1_024)?;
        }
    }
    Ok(())
}

fn resolve_streaming_v2_signers(
    client: &SignatureClient,
    refs: Option<&[StreamingSignerRefV2Dto]>,
    algorithms: Option<&[String]>,
) -> Res<Vec<ExpectedSignerV2>> {
    let Some(refs) = refs else {
        return Ok(Vec::new());
    };
    if refs.len() > MAX_BATCH_EXPECTED_SIGNERS {
        return Err(SignatureClientError::Invalid(
            "expectedSigners exceeds the configured streaming limit.".into(),
        ));
    }
    let mut output = Vec::with_capacity(refs.len());
    for reference in refs {
        let signer = match reference {
            StreamingSignerRefV2Dto::Contact { contact_id } => client
                .build_expected_signers_v2(&[SignerRefV2::Contact(contact_id)], algorithms)?
                .into_iter()
                .next()
                .ok_or_else(|| {
                    SignatureClientError::Invalid("Contact has no registered signing keys.".into())
                })?,
            StreamingSignerRefV2Dto::Account { account_id } => {
                client.expected_signer_v2_for_account(Some(account_id), algorithms)?
            }
            StreamingSignerRefV2Dto::Expected(expected) => expected.clone(),
        };
        output.push(signer);
    }
    Ok(output)
}

fn streaming_v2_sign_options(
    client: &SignatureClient,
    base: &SignFileOptionsDto,
    extra: Option<StreamingSignV2OptionsDto>,
) -> Res<SignFileV2Options> {
    let extra = extra.unwrap_or_default();
    let hash_algorithm = extra
        .hash_algorithm
        .as_deref()
        .map(HashAlgorithmId::parse)
        .transpose()?;
    let expected_signers = resolve_streaming_v2_signers(
        client,
        extra.expected_signers.as_deref(),
        extra.algorithms.as_deref(),
    )?;
    let existing_envelope = extra
        .existing_envelope
        .as_ref()
        .map(|input| {
            validate_file_input_metadata(input, "v2.existingEnvelope")?;
            input
                .load_with(LoadLimits {
                    max_bytes: MAX_ENVELOPE_BYTES,
                    allow_empty: false,
                })
                .map(|loaded| EnvelopeInputV2::Mjksig(loaded.bytes))
        })
        .transpose()?;
    Ok(SignFileV2Options {
        algorithms: extra.algorithms,
        hash_algorithm,
        content_type: base.content_type.clone(),
        timestamp: base.timestamp.clone(),
        valid_until: base.valid_until.clone(),
        session_context_hash: None,
        existing_envelope,
        file_version: extra.file_version,
        message: base.message.clone(),
        mime_type: base.mime_type.clone(),
        force_fallback: extra.force_fallback,
        policy: extra.policy,
        expected_signers: (!expected_signers.is_empty()).then_some(expected_signers),
    })
}

fn sign_detached_base_options(dto: &SignDetachedOptionsDto) -> SignFileOptionsDto {
    SignFileOptionsDto {
        content_type: dto.content_type.clone(),
        timestamp: dto.timestamp.clone(),
        mime_type: dto.mime_type.clone(),
        expected_signers: None,
        valid_until: dto.valid_until.clone(),
        prior_signed_file: None,
        message: dto.message.clone(),
        save_history: dto.save_history,
    }
}

fn streaming_v2_verify_options(
    client: &SignatureClient,
    base: &VerifyTargetDto,
    extra: Option<StreamingVerifyV2OptionsDto>,
) -> Res<(VerifyFileV2Options, Option<String>)> {
    let extra = extra.unwrap_or_default();
    let mut refs = extra.expected_signers.unwrap_or_default();
    if let Some(account_id) = base.account_id.as_ref() {
        refs.push(StreamingSignerRefV2Dto::Account {
            account_id: account_id.clone(),
        });
    }
    if let Some(contact_id) = base.contact_id.as_ref() {
        refs.push(StreamingSignerRefV2Dto::Contact {
            contact_id: contact_id.clone(),
        });
    }
    if base.address.is_some() {
        return Err(SignatureClientError::Invalid(
            "V2 streaming verification requires algorithm-indexed signer keys; use v2.expectedSigners or a local account/contact instead of legacy address targets.".into(),
        ));
    }
    let expected_signers = resolve_streaming_v2_signers(client, Some(&refs), None)?;
    let expected_signer_id = extra
        .expected_signer_id
        .or_else(|| base.expected_signer_id.clone());
    let allow_embedded_signers = extra
        .allow_embedded_signers
        .unwrap_or(expected_signers.is_empty() || expected_signer_id.is_some());
    let now = base
        .now
        .as_deref()
        .map(|value| {
            value.parse::<jiff::Timestamp>().map_err(|_| {
                SignatureClientError::Invalid(format!("Invalid \"now\" timestamp: {value}"))
            })
        })
        .transpose()?;
    Ok((
        VerifyFileV2Options {
            expected_signers: if expected_signers.is_empty() && allow_embedded_signers {
                None
            } else {
                Some(expected_signers)
            },
            allow_embedded_signers,
            now,
            mime_type: extra.mime_type.or_else(|| base.mime_type.clone()),
            force_fallback: extra.force_fallback,
        },
        expected_signer_id,
    ))
}

fn apply_expected_v2_signer(
    mut result: majik_signature_client::majik_signature::FileVerificationV2,
    expected_signer_id: Option<&str>,
) -> majik_signature_client::majik_signature::FileVerificationV2 {
    if let Some(expected_signer_id) = expected_signer_id {
        match result
            .results
            .iter()
            .find(|entry| entry.verification.signer_id.as_deref() == Some(expected_signer_id))
        {
            Some(selected) => {
                result.valid = selected.verification.valid
                    && result.policy_integrity.valid
                    && result.version_chain_integrity.valid
                    && result.seal_integrity.valid;
                if !result.valid {
                    result.reason = selected
                        .verification
                        .reason
                        .clone()
                        .or_else(|| result.policy_integrity.reason.clone())
                        .or_else(|| result.version_chain_integrity.reason.clone())
                        .or_else(|| result.seal_integrity.reason.clone());
                }
            }
            None => {
                result.valid = false;
                result.reason = Some(format!(
                    "No V2 signature was found for expected signer {expected_signer_id}"
                ));
            }
        }
    }
    result
}

fn streaming_verification_value<T: serde::Serialize>(
    protocol_version: u8,
    verification: T,
) -> Res<serde_json::Value> {
    let mut value = serde_json::to_value(verification)?;
    let object = value.as_object_mut().ok_or_else(|| {
        SignatureClientError::Invalid("Streaming verification result is not a JSON object.".into())
    })?;
    object.insert(
        "protocolVersion".into(),
        serde_json::Value::from(protocol_version),
    );
    Ok(value)
}

fn streaming_v2_verification_value(
    protocol_version: u8,
    verification: majik_signature_client::majik_signature::FileVerificationV2,
) -> Res<serde_json::Value> {
    let majik_signature_client::majik_signature::FileVerificationV2 {
        valid,
        revision_aware,
        file_content_valid,
        results,
        envelope,
        handler,
        mime_type,
        policy_integrity,
        version_chain_integrity,
        seal_integrity,
        reason,
    } = verification;

    let results: Res<Vec<serde_json::Value>> = results
        .into_iter()
        .map(|entry| {
            let key_source = match entry.key_source {
                majik_signature_client::majik_signature::VerificationKeySourceV2::Caller => {
                    "caller"
                }
                majik_signature_client::majik_signature::VerificationKeySourceV2::Embedded => {
                    "embedded"
                }
            };
            Ok(serde_json::json!({
                "verification": serde_json::to_value(entry.verification)?,
                "keySource": key_source,
                "handler": entry.handler,
                "commitmentOnly": entry.commitment_only,
                "revisionVersion": entry.revision_version,
            }))
        })
        .collect();
    let results = results?;

    let mut value = serde_json::json!({
        "protocolVersion": protocol_version,
        "valid": valid,
        "revisionAware": revision_aware,
        "fileContentValid": file_content_valid,
        "results": results,
        "handler": handler,
        "mimeType": mime_type,
        "policyIntegrity": serde_json::to_value(policy_integrity)?,
        "versionChainIntegrity": serde_json::to_value(version_chain_integrity)?,
        "sealIntegrity": serde_json::to_value(seal_integrity)?,
        "reason": reason,
    });

    if let Some(envelope) = envelope {
        let object = value.as_object_mut().ok_or_else(|| {
            SignatureClientError::Invalid(
                "V2 streaming verification result is not a JSON object.".into(),
            )
        })?;
        object.insert("envelope".into(), serde_json::to_value(envelope)?);
    }

    Ok(value)
}

fn validate_sign_file_dto(dto: &SignFileOptionsDto) -> Res<()> {
    validate_signing_metadata(
        dto.content_type.as_deref(),
        dto.timestamp.as_deref(),
        dto.mime_type.as_deref(),
        dto.valid_until.as_deref(),
        dto.message.as_deref(),
        dto.expected_signers.as_ref().map_or(0, Vec::len),
    )?;
    validate_signer_refs(dto.expected_signers.as_deref())?;
    if let Some(prior) = dto.prior_signed_file.as_ref() {
        validate_file_input_metadata(prior, "priorSignedFile")?;
    }
    Ok(())
}

fn validate_detached_sign_dto(dto: &SignDetachedOptionsDto) -> Res<()> {
    validate_signing_metadata(
        dto.content_type.as_deref(),
        dto.timestamp.as_deref(),
        dto.mime_type.as_deref(),
        dto.valid_until.as_deref(),
        dto.message.as_deref(),
        dto.expected_signers.as_ref().map_or(0, Vec::len),
    )?;
    validate_signer_refs(dto.expected_signers.as_deref())?;
    if let Some(envelope) = dto.existing_envelope.as_ref() {
        validate_file_input_metadata(envelope, "existingEnvelope")?;
    }
    if let Some(prior) = dto.prior_file.as_ref() {
        validate_file_input_metadata(prior, "priorFile")?;
    }
    if let Some(hash) = dto.session_context_hash.as_deref() {
        validate_bounded_text(hash, "sessionContextHash", 256)?;
    }
    Ok(())
}

fn validate_verification_target(target: &VerifyTargetDto) -> Res<()> {
    for (value, field, limit) in [
        (target.contact_id.as_deref(), "contactId", 256usize),
        (target.address.as_deref(), "address", 4_096usize),
        (target.account_id.as_deref(), "accountId", 256usize),
        (
            target.expected_signer_id.as_deref(),
            "expectedSignerId",
            256usize,
        ),
        (target.mime_type.as_deref(), "mimeType", 1_024usize),
        (target.now.as_deref(), "now", 128usize),
    ] {
        if let Some(value) = value {
            validate_bounded_text(value, field, limit)?;
        }
    }
    Ok(())
}

fn sign_file_options(client: &SignatureClient, dto: SignFileOptionsDto) -> Res<SignFileOptions> {
    validate_sign_file_dto(&dto)?;
    if dto.prior_signed_file.is_some() {
        return Err(SignatureClientError::Invalid(
            "Streaming revisions require priorFilePath; the in-memory priorSignedFile field is not accepted.".into(),
        ));
    }
    let expected_signers = dto
        .expected_signers
        .as_deref()
        .map(|refs| resolve_signers(client, refs))
        .transpose()?;

    Ok(SignFileOptions {
        content_type: dto.content_type,
        timestamp: dto.timestamp,
        mime_type: dto.mime_type,
        expected_signers,
        valid_until: dto.valid_until,
        prior_signed_file: None,
        message: dto.message,
        save_history: dto.save_history,
    })
}

fn detached_file_options(
    client: &SignatureClient,
    dto: SignDetachedOptionsDto,
) -> Res<SignDetachedFileOptions> {
    validate_detached_sign_dto(&dto)?;
    if dto.prior_file.is_some() {
        return Err(SignatureClientError::Invalid(
            "Streaming revisions require priorFilePath; the in-memory priorFile field is not accepted.".into(),
        ));
    }
    let expected_signers = dto
        .expected_signers
        .as_deref()
        .map(|refs| resolve_signers(client, refs))
        .transpose()?;
    let existing_envelope = match dto.existing_envelope {
        Some(input) => {
            validate_file_input_metadata(&input, "existingEnvelope")?;
            let loaded = input.load_with(LoadLimits {
                max_bytes: MAX_ENVELOPE_BYTES,
                allow_empty: false,
            })?;
            Some(EnvelopeInput::Bytes(loaded.bytes))
        }
        None => None,
    };

    Ok(SignDetachedFileOptions {
        content_type: dto.content_type,
        timestamp: dto.timestamp,
        mime_type: dto.mime_type,
        expected_signers,
        valid_until: dto.valid_until,
        existing_envelope,
        prior_file: None,
        message: dto.message,
        tsa: dto.tsa,
        save_history: dto.save_history,
        session_context_hash: dto.session_context_hash,
    })
}

fn run_with_streaming_options<R, T, F>(
    client: &mut SignatureClient,
    app: AppHandle<R>,
    operation_id: String,
    cancellation: Arc<AtomicBool>,
    config: StreamingFileOptionsDto,
    mut operation: F,
) -> Res<T>
where
    R: Runtime,
    F: for<'a> FnMut(&mut SignatureClient, &mut StreamingFileOptions<'a>) -> Res<T>,
{
    validate_streaming_options(&config)?;
    let manager = app.state::<SystemResourceManager>();
    let recommended = manager.recommend_streaming_config().chunk_size;
    let requested = config.chunk_size.unwrap_or(recommended);

    let mut candidates = vec![requested];
    if !config.strict_chunk_size.unwrap_or(false) {
        // On a failed explicit override, retry the machine recommendation first when it is
        // smaller than the override. Then progressively halve until the supported minimum.
        if recommended < requested && !candidates.contains(&recommended) {
            candidates.push(recommended);
        }
        let mut next = *candidates.last().unwrap_or(&requested);
        while next > MIN_CHUNK_SIZE {
            next = (next / 2).max(MIN_CHUNK_SIZE);
            if !candidates.contains(&next) {
                candidates.push(next);
            }
        }
    }

    let mut last_total_bytes = None;
    for (attempt_index, chunk_size) in candidates.iter().copied().enumerate() {
        let adaptive_fallback = attempt_index > 0;
        if adaptive_fallback {
            // Explicitly reset progress so clients can represent a retry instead of showing a
            // percentage from the failed attempt as though it were still current.
            let _ = app.emit(
                STREAM_PROGRESS_EVENT_CHANNEL,
                StreamingProgressEvent {
                    event_type: "stream-progress",
                    payload: StreamingProgressPayload {
                        operation_id: operation_id.clone(),
                        bytes_processed: 0,
                        total_bytes: last_total_bytes,
                        attempt: attempt_index + 1,
                        effective_chunk_size: chunk_size,
                        adaptive_fallback: true,
                        file_index: None,
                        total_files: None,
                        path: None,
                    },
                },
            );
        }

        let mut last_emitted_at: Option<Instant> = None;
        let mut last_emitted_bytes = 0u64;
        let mut on_progress = |progress: StreamingHashProgress| {
            last_total_bytes = progress.total_bytes.or(last_total_bytes);
            let interval_elapsed = last_emitted_at
                .as_ref()
                .map(|last| last.elapsed() >= Duration::from_millis(100))
                .unwrap_or(true);
            let enough_bytes =
                progress.bytes_processed.saturating_sub(last_emitted_bytes) >= 8 * 1024 * 1024;
            let completed = progress
                .total_bytes
                .map(|total| progress.bytes_processed >= total)
                .unwrap_or(false);

            if interval_elapsed || enough_bytes || completed {
                let event = StreamingProgressEvent {
                    event_type: "stream-progress",
                    payload: StreamingProgressPayload {
                        operation_id: operation_id.clone(),
                        bytes_processed: progress.bytes_processed,
                        total_bytes: progress.total_bytes,
                        attempt: attempt_index + 1,
                        effective_chunk_size: chunk_size,
                        adaptive_fallback,
                        file_index: None,
                        total_files: None,
                        path: None,
                    },
                };
                let _ = app.emit(STREAM_PROGRESS_EVENT_CHANNEL, event);
                last_emitted_at = Some(Instant::now());
                last_emitted_bytes = progress.bytes_processed;
            }
        };

        let mut stream = StreamingFileOptions {
            chunk_size,
            max_bytes: config.max_bytes,
            cancellation: Some(cancellation.as_ref()),
            on_progress: Some(&mut on_progress),
        };

        match operation(client, &mut stream) {
            Err(error)
                if error.kind() == "memoryAllocation" && attempt_index + 1 < candidates.len() =>
            {
                continue;
            }
            result => return result,
        }
    }

    Err(SignatureClientError::MemoryAllocation {
        message: "Unable to allocate a streaming buffer at the minimum supported chunk size. Close other applications and retry.".into(),
    })
}

#[tauri::command]
pub async fn sign_file_embedded_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingEmbeddedSignArgs,
) -> Res<StreamingSignResultDto> {
    let StreamingEmbeddedSignArgs {
        operation_id,
        input_path,
        output_path,
        protocol_version,
        v2,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_streaming_options(&streaming)?;
    let version = protocol_version.unwrap_or(2);
    if !matches!(version, 1 | 2) {
        return Err(SignatureClientError::Invalid(
            "protocolVersion must be 1 or 2.".into(),
        ));
    }
    if version == 2 {
        validate_streaming_v2_sign_options(&options, v2.as_ref())?;
        if v2
            .as_ref()
            .is_some_and(|extra| extra.tsa.is_some() || extra.trusted_tsa_signer.is_some())
        {
            return Err(SignatureClientError::Invalid(
                "V2 TSA options are supported only for detached streaming signing.".into(),
            ));
        }
    }
    if version == 1 && v2.is_some() {
        return Err(SignatureClientError::Invalid(
            "V2 options cannot be combined with protocolVersion: 1.".into(),
        ));
    }
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    if version == 1 {
                        let options = sign_file_options(client, options.clone())?;
                        client
                            .sign_file_embedded_stream_v1(
                                &input_path,
                                &output_path,
                                &options,
                                &context,
                                stream,
                                overwrite,
                            )
                            .map(StreamingSignResultDto::from)
                    } else {
                        let options = streaming_v2_sign_options(client, &options, v2.clone())?;
                        client
                            .sign_file_embedded_stream(
                                &input_path,
                                &output_path,
                                &options,
                                &context,
                                stream,
                                overwrite,
                            )
                            .map(StreamingSignResultDto::from)
                    }
                },
            )
        })
        .await
}

#[tauri::command]
pub async fn sign_file_detached_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingDetachedSignArgs,
) -> Res<StreamingSignResultDto> {
    let StreamingDetachedSignArgs {
        operation_id,
        input_path,
        output_path,
        protocol_version,
        v2,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_streaming_options(&streaming)?;
    let version = protocol_version.unwrap_or(2);
    if !matches!(version, 1 | 2) {
        return Err(SignatureClientError::Invalid(
            "protocolVersion must be 1 or 2.".into(),
        ));
    }
    if version == 2 {
        validate_detached_sign_dto(&options)?;
        if options
            .expected_signers
            .as_ref()
            .is_some_and(|refs| !refs.is_empty())
            || options.existing_envelope.is_some()
            || options.prior_file.is_some()
            || options.tsa.is_some()
            || options.session_context_hash.is_some()
        {
            return Err(SignatureClientError::Invalid(
                "V2 detached streaming uses v2.expectedSigners, v2.existingEnvelope and v2.tsa; legacy detached options cannot be mixed with the V2 option object.".into(),
            ));
        }
        let base = sign_detached_base_options(&options);
        validate_streaming_v2_sign_options(&base, v2.as_ref())?;
    }
    if version == 1 && v2.is_some() {
        return Err(SignatureClientError::Invalid(
            "V2 options cannot be combined with protocolVersion: 1.".into(),
        ));
    }
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    if version == 1 {
                        let options = detached_file_options(client, options.clone())?;
                        client
                            .sign_file_detached_stream_v1(
                                &input_path,
                                &output_path,
                                &options,
                                &context,
                                stream,
                                overwrite,
                            )
                            .map(StreamingSignResultDto::from)
                    } else {
                        if options.tsa.is_some() {
                            return Err(SignatureClientError::Invalid(
                                "V2 detached streaming requires the V2 tsa option under v2.".into(),
                            ));
                        }
                        let extra = v2.clone().unwrap_or_default();
                        let tsa = extra.tsa.clone();
                        let trusted_tsa_signer = extra.trusted_tsa_signer.clone();
                        let base = sign_detached_base_options(&options);
                        let sign_options = streaming_v2_sign_options(client, &base, Some(extra))?;
                        match tsa.as_ref() {
                            Some(token) => client
                                .sign_file_detached_stream_with_tsa(
                                    &input_path,
                                    &output_path,
                                    &sign_options,
                                    token,
                                    trusted_tsa_signer.as_ref(),
                                    &context,
                                    stream,
                                    overwrite,
                                )
                                .map(StreamingSignResultDto::from),
                            None => client
                                .sign_file_detached_stream(
                                    &input_path,
                                    &output_path,
                                    &sign_options,
                                    &context,
                                    stream,
                                    overwrite,
                                )
                                .map(StreamingSignResultDto::from),
                        }
                    }
                },
            )
        })
        .await
}

#[tauri::command]
pub async fn sign_file_embedded_stream_with_prior<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingEmbeddedRevisionArgs,
) -> Res<StreamingSignResultDto> {
    let StreamingEmbeddedRevisionArgs {
        operation_id,
        input_path,
        output_path,
        prior_file_path,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_native_path(&prior_file_path, "priorFilePath")?;
    validate_streaming_options(&streaming)?;
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let options = sign_file_options(client, options)?;
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    client
                        .sign_file_embedded_stream_with_prior_v1(
                            &input_path,
                            &output_path,
                            &prior_file_path,
                            &options,
                            &context,
                            stream,
                            overwrite,
                        )
                        .map(StreamingSignResultDto::from)
                },
            )
        })
        .await
}

#[tauri::command]
pub async fn sign_file_detached_stream_with_prior<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingDetachedRevisionArgs,
) -> Res<StreamingSignResultDto> {
    let StreamingDetachedRevisionArgs {
        operation_id,
        input_path,
        output_path,
        prior_file_path,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_native_path(&prior_file_path, "priorFilePath")?;
    validate_streaming_options(&streaming)?;
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let options = detached_file_options(client, options)?;
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    client
                        .sign_file_detached_stream_with_prior_v1(
                            &input_path,
                            &output_path,
                            &prior_file_path,
                            &options,
                            &context,
                            stream,
                            overwrite,
                        )
                        .map(StreamingSignResultDto::from)
                },
            )
        })
        .await
}

#[tauri::command]
pub async fn verify_file_embedded_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingVerifyArgs,
) -> Res<serde_json::Value> {
    let StreamingVerifyArgs {
        operation_id,
        input_path,
        protocol_version,
        v2,
        target,
        source,
        streaming,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_verification_target(&target)?;
    validate_streaming_options(&streaming)?;
    let version = protocol_version.unwrap_or(2);
    if !matches!(version, 1 | 2) {
        return Err(SignatureClientError::Invalid(
            "protocolVersion must be 1 or 2.".into(),
        ));
    }
    if version == 2 {
        validate_streaming_v2_verify_options(&target, v2.as_ref())?;
    }
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    if version == 1 {
                        let target = ResolvedTarget::new(client, &target)?;
                        let result = client.verify_file_embedded_stream_v1(
                            &input_path,
                            &target.target(None),
                            stream,
                            source.unwrap_or(HistorySource::Gui),
                        )?;
                        streaming_verification_value(1, result)
                    } else {
                        let (options, expected_signer_id) =
                            streaming_v2_verify_options(client, &target, v2.clone())?;
                        let context = OpContext {
                            source: source.unwrap_or(HistorySource::Gui),
                            ..Default::default()
                        };
                        let result = client.verify_file_embedded_stream(
                            &input_path,
                            Some(&options),
                            &context,
                            stream,
                        )?;
                        let result =
                            apply_expected_v2_signer(result, expected_signer_id.as_deref());
                        streaming_v2_verification_value(2, result)
                    }
                },
            )
        })
        .await
}

#[tauri::command]
pub async fn verify_file_detached_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingDetachedVerifyArgs,
) -> Res<serde_json::Value> {
    let StreamingDetachedVerifyArgs {
        operation_id,
        input_path,
        envelope_path,
        protocol_version,
        v2,
        target,
        source,
        streaming,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&envelope_path, "envelopePath")?;
    validate_verification_target(&target)?;
    validate_streaming_options(&streaming)?;
    let version = protocol_version.unwrap_or(2);
    if !matches!(version, 1 | 2) {
        return Err(SignatureClientError::Invalid(
            "protocolVersion must be 1 or 2.".into(),
        ));
    }
    if version == 2 {
        validate_streaming_v2_verify_options(&target, v2.as_ref())?;
    }
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    if version == 1 {
                        let target = ResolvedTarget::new(client, &target)?;
                        let result = client.verify_file_detached_stream_v1(
                            &input_path,
                            &envelope_path,
                            &target.target(None),
                            stream,
                            source.unwrap_or(HistorySource::Gui),
                        )?;
                        streaming_verification_value(1, result)
                    } else {
                        let (options, expected_signer_id) =
                            streaming_v2_verify_options(client, &target, v2.clone())?;
                        let context = OpContext {
                            source: source.unwrap_or(HistorySource::Gui),
                            ..Default::default()
                        };
                        let result = client.verify_file_detached_stream(
                            &input_path,
                            &envelope_path,
                            Some(&options),
                            &context,
                            stream,
                        )?;
                        let result =
                            apply_expected_v2_signer(result, expected_signer_id.as_deref());
                        streaming_v2_verification_value(2, result)
                    }
                },
            )
        })
        .await
}

#[tauri::command]
pub fn cancel_stream(state: State<'_, SigHandle>, operation_id: String) -> bool {
    validate_operation_id(&operation_id).is_ok() && state.cancel_stream(&operation_id)
}

#[tauri::command]
pub fn get_system_profile(resources: State<'_, SystemResourceManager>) -> SystemProfile {
    resources.inspect_system()
}

#[tauri::command]
pub fn get_recommended_streaming_config(
    resources: State<'_, SystemResourceManager>,
) -> RecommendedStreamingConfig {
    resources.recommend_streaming_config()
}

/// Native source path paired with the relative path stored in a signature map.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchPathInputDto {
    pub manifest_path: String,
    pub source_path: String,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchStreamingFileOptionsDto {
    pub chunk_size: Option<usize>,
    pub max_bytes_per_file: Option<u64>,
    pub strict_chunk_size: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchSignArgs {
    pub operation_id: String,
    pub inputs: Vec<StreamingBatchPathInputDto>,
    #[serde(default)]
    pub options: BatchDetachedOptionsWireDto,
    #[serde(default)]
    pub ctx: Option<CtxDto>,
    #[serde(default)]
    pub streaming: Option<BatchStreamingFileOptionsDto>,
    pub map_output_path: Option<String>,
    pub output_dir: Option<String>,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDetachedOptionsWireDto {
    pub mode: Option<BatchModeDto>,
    pub content_type: Option<String>,
    pub timestamp: Option<String>,
    pub expected_signers: Option<Vec<majik_signature_client::ipc::dto::SignerRefDto>>,
    pub valid_until: Option<String>,
    #[serde(default)]
    pub continue_on_error: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchVerifyArgs {
    pub operation_id: String,
    pub map_path: String,
    pub inputs: Vec<StreamingBatchPathInputDto>,
    #[serde(default)]
    pub target: VerifyTargetDto,
    #[serde(default)]
    pub require_all_present: bool,
    #[serde(default)]
    pub source: Option<HistorySource>,
    #[serde(default)]
    pub streaming: Option<BatchStreamingFileOptionsDto>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDetachedOptionsV2WireDto {
    pub mode: Option<BatchModeDto>,
    #[serde(default)]
    pub continue_on_error: bool,
    pub algorithms: Option<Vec<String>>,
    pub hash_algorithm: Option<String>,
    pub content_type: Option<String>,
    pub timestamp: Option<String>,
    pub valid_until: Option<String>,
    pub policy: Option<EnvelopePolicyOptionsV2>,
    pub expected_signers: Option<Vec<StreamingSignerRefV2Dto>>,
    pub message: Option<String>,
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchSignV2Args {
    pub operation_id: String,
    pub inputs: Vec<StreamingBatchPathInputDto>,
    #[serde(default)]
    pub options: BatchDetachedOptionsV2WireDto,
    #[serde(default)]
    pub ctx: Option<CtxDto>,
    #[serde(default)]
    pub streaming: Option<BatchStreamingFileOptionsDto>,
    pub map_output_path: Option<String>,
    pub output_dir: Option<String>,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingMjksMapVerifyV2OptionsDto {
    pub expected_signers: Option<Vec<StreamingSignerRefV2Dto>>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    pub expected_signer_id: Option<String>,
    pub now: Option<String>,
    #[serde(default)]
    pub require_all_present: bool,
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    pub required_algorithms: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchVerifyV2Args {
    pub operation_id: String,
    pub map_path: String,
    pub inputs: Vec<StreamingBatchPathInputDto>,
    #[serde(default)]
    pub v2: Option<StreamingMjksMapVerifyV2OptionsDto>,
    #[serde(default)]
    pub ctx: Option<CtxDto>,
    #[serde(default)]
    pub streaming: Option<BatchStreamingFileOptionsDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchStreamingOutputDto {
    path: String,
    size_bytes: u64,
}

impl From<StreamingOutput> for BatchStreamingOutputDto {
    fn from(output: StreamingOutput) -> Self {
        Self {
            path: output.path,
            size_bytes: output.size_bytes,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchStreamingSignatureOutputDto {
    manifest_path: String,
    output: BatchStreamingOutputDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamingBatchSignResultDto {
    mode: String,
    map: Option<BatchStreamingOutputDto>,
    signatures: Vec<BatchStreamingSignatureOutputDto>,
    failures: Vec<FailureDto>,
}

fn validate_v2_batch_sign_options(options: &BatchDetachedOptionsV2WireDto) -> Res<()> {
    validate_signing_metadata(
        options.content_type.as_deref(),
        options.timestamp.as_deref(),
        options.mime_type.as_deref(),
        options.valid_until.as_deref(),
        options.message.as_deref(),
        options.expected_signers.as_ref().map_or(0, Vec::len),
    )?;
    validate_streaming_v2_signer_refs(options.expected_signers.as_deref())?;
    if let Some(algorithms) = options.algorithms.as_deref() {
        if algorithms.len() > 32 {
            return Err(SignatureClientError::Invalid(
                "V2 algorithms exceeds the 32-entry limit.".into(),
            ));
        }
        let mut seen = HashSet::with_capacity(algorithms.len());
        for algorithm in algorithms {
            validate_bounded_text(algorithm, "options.algorithms[]", 128)?;
            if !seen.insert(algorithm.as_str()) {
                return Err(SignatureClientError::Invalid(
                    "V2 algorithms must not contain duplicates.".into(),
                ));
            }
        }
    }
    if let Some(hash) = options.hash_algorithm.as_deref() {
        validate_bounded_text(hash, "options.hashAlgorithm", 128)?;
    }
    Ok(())
}

fn streaming_v2_batch_sign_options(
    client: &SignatureClient,
    options: BatchDetachedOptionsV2WireDto,
) -> Res<BatchSignOptionsV2> {
    let expected_signers = resolve_streaming_v2_signers(
        client,
        options.expected_signers.as_deref(),
        options.algorithms.as_deref(),
    )?;
    let hash_algorithm = options
        .hash_algorithm
        .as_deref()
        .map(HashAlgorithmId::parse)
        .transpose()?;
    Ok(BatchSignOptionsV2 {
        mode: Some(match options.mode.unwrap_or(BatchModeDto::Map) {
            BatchModeDto::Map => BatchSignModeV2::Map,
            BatchModeDto::Separate => BatchSignModeV2::Separate,
        }),
        continue_on_error: options.continue_on_error,
        algorithms: options.algorithms,
        hash_algorithm,
        content_type: options.content_type,
        timestamp: options.timestamp,
        valid_until: options.valid_until,
        session_context_hash: None,
        policy: options.policy,
        expected_signers: (!expected_signers.is_empty()).then_some(expected_signers),
        message: options.message,
        mime_type: options.mime_type,
        force_fallback: options.force_fallback,
    })
}

fn validate_v2_map_verify_options(options: &StreamingMjksMapVerifyV2OptionsDto) -> Res<()> {
    validate_streaming_v2_signer_refs(options.expected_signers.as_deref())?;
    if let Some(signer_id) = options.expected_signer_id.as_deref() {
        validate_bounded_text(signer_id, "v2.expectedSignerId", 256)?;
    }
    if let Some(now) = options.now.as_deref() {
        validate_bounded_text(now, "v2.now", 128)?;
        now.parse::<jiff::Timestamp>().map_err(|_| {
            SignatureClientError::Invalid(format!("Invalid \"now\" timestamp: {now}"))
        })?;
    }
    if let Some(mime_type) = options.mime_type.as_deref() {
        validate_bounded_text(mime_type, "v2.mimeType", 1_024)?;
    }
    if let Some(algorithms) = options.required_algorithms.as_deref() {
        if algorithms.len() > 32 {
            return Err(SignatureClientError::Invalid(
                "v2.requiredAlgorithms exceeds the 32-entry limit.".into(),
            ));
        }
        let mut seen = HashSet::with_capacity(algorithms.len());
        for algorithm in algorithms {
            validate_bounded_text(algorithm, "v2.requiredAlgorithms[]", 128)?;
            if !seen.insert(algorithm.as_str()) {
                return Err(SignatureClientError::Invalid(
                    "v2.requiredAlgorithms must not contain duplicates.".into(),
                ));
            }
        }
    }
    Ok(())
}

/// Normalize aliases and reject manifest traversal before any native source is opened.
fn validate_manifest_path(path: &str) -> Res<String> {
    validate_bounded_text(path, "manifestPath", MAX_NATIVE_PATH_CHARS)?;
    let mut normalized = path.replace('\\', "/").trim().to_owned();
    if normalized.as_bytes().get(1) == Some(&b':')
        && normalized
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
    {
        normalized.drain(..2);
    }
    normalized = normalized.trim_start_matches('/').to_owned();
    if normalized.is_empty() || normalized.split('/').any(|segment| segment == "..") {
        return Err(SignatureClientError::Invalid(
            "manifestPath must normalize to a non-traversing relative path".into(),
        ));
    }
    Ok(normalized)
}

fn validate_batch_inputs(inputs: &[StreamingBatchPathInputDto]) -> Res<()> {
    if inputs.is_empty() || inputs.len() > MAX_STREAMING_BATCH_FILES {
        return Err(SignatureClientError::Invalid(format!(
            "Streaming batch must contain 1–{MAX_STREAMING_BATCH_FILES} files"
        )));
    }
    let mut total_metadata_bytes = 0usize;
    let mut manifest_paths = HashSet::with_capacity(inputs.len());
    for input in inputs {
        let normalized_path = validate_manifest_path(&input.manifest_path)?;
        if !manifest_paths.insert(normalized_path.clone()) {
            return Err(SignatureClientError::Invalid(format!(
                "Duplicate manifestPath after normalization: {normalized_path}"
            )));
        }
        validate_native_path(&input.source_path, "sourcePath")?;
        if let Some(mime) = input.mime_type.as_deref() {
            validate_bounded_text(mime, "mimeType", 1_024)?;
        }
        total_metadata_bytes = total_metadata_bytes
            .saturating_add(input.manifest_path.len())
            .saturating_add(input.source_path.len())
            .saturating_add(input.mime_type.as_ref().map_or(0, String::len));
        if total_metadata_bytes > MAX_BATCH_METADATA_BYTES {
            return Err(SignatureClientError::Invalid(
                "Streaming batch metadata exceeds the 8 MiB request limit".into(),
            ));
        }
    }
    Ok(())
}

fn validate_batch_streaming_options(options: &BatchStreamingFileOptionsDto) -> Res<()> {
    let chunk = options.chunk_size.unwrap_or(1024 * 1024);
    if !(MIN_CHUNK_SIZE..=MAX_CHUNK_SIZE).contains(&chunk) {
        return Err(SignatureClientError::Invalid(format!(
            "Streaming batch chunk size must be between {MIN_CHUNK_SIZE} and {MAX_CHUNK_SIZE} bytes"
        )));
    }
    Ok(())
}

fn read_mjksmap_bounded(path: &str) -> Res<Vec<u8>> {
    validate_native_path(path, "mapPath")?;
    // Inspect the path before opening it so directories, devices and FIFOs are rejected early.
    let path_metadata = std::fs::metadata(path).map_err(|error| {
        SignatureClientError::Invalid(format!("Unable to inspect MJKSMAP path: {error}"))
    })?;
    if !path_metadata.is_file() || path_metadata.len() == 0 || path_metadata.len() > MAX_MAP_BYTES {
        return Err(SignatureClientError::Invalid(
            "MJKSMAP input must be a non-empty regular file no larger than 64 MiB".into(),
        ));
    }
    let file = File::open(path).map_err(|error| {
        SignatureClientError::Invalid(format!("Unable to open MJKSMAP: {error}"))
    })?;
    let metadata = file.metadata().map_err(|error| {
        SignatureClientError::Invalid(format!("Unable to inspect opened MJKSMAP: {error}"))
    })?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_MAP_BYTES {
        return Err(SignatureClientError::Invalid(
            "MJKSMAP input must be a non-empty regular file no larger than 64 MiB".into(),
        ));
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(metadata.len() as usize)
        .map_err(|error| SignatureClientError::MemoryAllocation {
            message: format!("Unable to reserve the bounded MJKSMAP buffer: {error}"),
        })?;
    file.take(MAX_MAP_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| {
            SignatureClientError::Invalid(format!("Unable to read MJKSMAP: {error}"))
        })?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_MAP_BYTES {
        return Err(SignatureClientError::Invalid(
            "MJKSMAP input changed while reading or exceeds the 64 MiB limit".into(),
        ));
    }
    Ok(bytes)
}

fn batch_inputs(inputs: &[StreamingBatchPathInputDto]) -> Vec<StreamingBatchPathInput> {
    inputs
        .iter()
        .map(|input| StreamingBatchPathInput {
            manifest_path: input.manifest_path.clone(),
            source_path: PathBuf::from(&input.source_path),
            mime_type: input.mime_type.clone(),
        })
        .collect()
}

fn run_with_batch_streaming_options<R, T, F>(
    client: &mut SignatureClient,
    app: &AppHandle<R>,
    operation_id: String,
    cancellation: Arc<AtomicBool>,
    config: BatchStreamingFileOptionsDto,
    mut operation: F,
) -> Res<T>
where
    R: Runtime,
    F: for<'a> FnMut(&mut SignatureClient, &mut BatchStreamingFileOptions<'a>) -> Res<T>,
{
    validate_batch_streaming_options(&config)?;
    let recommended = app
        .state::<SystemResourceManager>()
        .recommend_streaming_config()
        .chunk_size;
    let requested = config.chunk_size.unwrap_or(recommended);
    let mut candidates = vec![requested];
    if !config.strict_chunk_size.unwrap_or(false) {
        if recommended < requested {
            candidates.push(recommended);
        }
        let mut next = *candidates.last().unwrap_or(&requested);
        while next > MIN_CHUNK_SIZE {
            next = (next / 2).max(MIN_CHUNK_SIZE);
            if !candidates.contains(&next) {
                candidates.push(next);
            }
        }
    }
    let mut previous_progress: Option<(usize, usize, String, Option<u64>)> = None;
    for (attempt, chunk_size) in candidates.iter().copied().enumerate() {
        let fallback = attempt > 0;
        if let Some((index, total, path, total_bytes)) = previous_progress.as_ref() {
            let _ = app.emit(
                STREAM_PROGRESS_EVENT_CHANNEL,
                StreamingProgressEvent {
                    event_type: "stream-progress",
                    payload: StreamingProgressPayload {
                        operation_id: operation_id.clone(),
                        bytes_processed: 0,
                        total_bytes: *total_bytes,
                        attempt: attempt + 1,
                        effective_chunk_size: chunk_size,
                        adaptive_fallback: true,
                        file_index: Some(*index),
                        total_files: Some(*total),
                        path: Some(path.clone()),
                    },
                },
            );
        }
        let mut on_progress = |progress: StreamingBatchProgress| {
            previous_progress = Some((
                progress.file_index,
                progress.total_files,
                progress.path.clone(),
                progress.total_bytes,
            ));
            let _ = app.emit(
                STREAM_PROGRESS_EVENT_CHANNEL,
                StreamingProgressEvent {
                    event_type: "stream-progress",
                    payload: StreamingProgressPayload {
                        operation_id: operation_id.clone(),
                        bytes_processed: progress.bytes_processed,
                        total_bytes: progress.total_bytes,
                        attempt: attempt + 1,
                        effective_chunk_size: chunk_size,
                        adaptive_fallback: fallback,
                        file_index: Some(progress.file_index),
                        total_files: Some(progress.total_files),
                        path: Some(progress.path),
                    },
                },
            );
        };
        let mut stream_options = BatchStreamingFileOptions {
            chunk_size,
            max_bytes_per_file: config.max_bytes_per_file,
            cancellation: Some(cancellation.as_ref()),
            on_progress: Some(&mut on_progress),
        };
        match operation(client, &mut stream_options) {
            Err(error) if error.kind() == "memoryAllocation" && attempt + 1 < candidates.len() => {
                continue
            }
            result => return result,
        }
    }
    Err(SignatureClientError::MemoryAllocation {
        message: "Unable to allocate a streaming batch buffer at the minimum supported chunk size."
            .into(),
    })
}

/// Stream-sign native files into one MJKSMAP file or separate .mjksig sidecars.
#[tauri::command]
pub async fn sign_batch_detached_paths_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingBatchSignArgs,
) -> Res<StreamingBatchSignResultDto> {
    validate_operation_id(&args.operation_id)?;
    validate_batch_inputs(&args.inputs)?;
    let streaming = args.streaming.clone().unwrap_or_default();
    validate_batch_streaming_options(&streaming)?;
    validate_signing_metadata(
        args.options.content_type.as_deref(),
        args.options.timestamp.as_deref(),
        None,
        args.options.valid_until.as_deref(),
        None,
        args.options.expected_signers.as_ref().map_or(0, Vec::len),
    )?;
    validate_signer_refs(args.options.expected_signers.as_deref())?;
    match args.options.mode.unwrap_or(BatchModeDto::Map) {
        BatchModeDto::Map => validate_native_path(
            args.map_output_path.as_deref().unwrap_or(""),
            "mapOutputPath",
        )?,
        BatchModeDto::Separate => {
            let output_dir = args.output_dir.as_deref().unwrap_or("");
            validate_native_path(output_dir, "outputDir")?;
            if !Path::new(output_dir).is_dir() {
                return Err(SignatureClientError::Invalid(
                    "outputDir must be an existing directory".into(),
                ));
            }
        }
    }
    let operation_id = args.operation_id.clone();
    let inputs = batch_inputs(&args.inputs);
    let wire_options = args.options;
    let context = args.ctx.unwrap_or_default().to_ctx();
    let map_output_path = args.map_output_path;
    let output_dir = args.output_dir;
    let overwrite = args.overwrite;
    let progress_id = operation_id.clone();
    state
        .run_stream(operation_id, move |client, cancellation| {
            let expected_signers = wire_options
                .expected_signers
                .as_deref()
                .map(|refs| resolve_signers(client, refs))
                .transpose()?;
            let batch_options = BatchSignOptions {
                content_type: wire_options.content_type.clone(),
                timestamp: wire_options.timestamp.clone(),
                expected_signers,
                valid_until: wire_options.valid_until.clone(),
                mode: Some(match wire_options.mode.unwrap_or(BatchModeDto::Map) {
                    BatchModeDto::Map => BatchSignMode::Map,
                    BatchModeDto::Separate => BatchSignMode::Separate,
                }),
                continue_on_error: wire_options.continue_on_error,
            };
            run_with_batch_streaming_options(
                client,
                &app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream_options| match client.sign_batch_detached_paths_stream_v1(
                    &inputs,
                    &batch_options,
                    &context,
                    stream_options,
                )? {
                    BatchSignResult::Map {
                        map_blob, failures, ..
                    } => {
                        let output = write_atomic_bytes(
                            map_output_path.as_deref().expect("validated mapOutputPath"),
                            &map_blob,
                            overwrite,
                        )?;
                        Ok(StreamingBatchSignResultDto {
                            mode: "map".into(),
                            map: Some(output.into()),
                            signatures: Vec::new(),
                            failures: failures
                                .into_iter()
                                .map(|failure| FailureDto {
                                    path: failure.path,
                                    error: failure.error,
                                })
                                .collect(),
                        })
                    }
                    BatchSignResult::Separate {
                        signatures,
                        failures,
                    } => {
                        let folder = Path::new(output_dir.as_deref().expect("validated outputDir"));
                        let mut outputs = Vec::with_capacity(signatures.len());
                        for (index, signature) in signatures.into_iter().enumerate() {
                            let leaf = Path::new(&signature.path)
                                .file_name()
                                .and_then(|name| name.to_str())
                                .unwrap_or("signature");
                            let path = folder.join(format!("{:05}-{leaf}.mjksig", index + 1));
                            let output = write_atomic_bytes(path, &signature.blob, overwrite)?;
                            outputs.push(BatchStreamingSignatureOutputDto {
                                manifest_path: signature.path,
                                output: output.into(),
                            });
                        }
                        Ok(StreamingBatchSignResultDto {
                            mode: "separate".into(),
                            map: None,
                            signatures: outputs,
                            failures: failures
                                .into_iter()
                                .map(|failure| FailureDto {
                                    path: failure.path,
                                    error: failure.error,
                                })
                                .collect(),
                        })
                    }
                },
            )
        })
        .await
}

/// Verify native files against an MJKSMAP file with a trusted signer target.
#[tauri::command]
pub async fn verify_mjks_map_paths_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingBatchVerifyArgs,
) -> Res<MapVerifyDto> {
    validate_operation_id(&args.operation_id)?;
    validate_native_path(&args.map_path, "mapPath")?;
    validate_batch_inputs(&args.inputs)?;
    let streaming = args.streaming.clone().unwrap_or_default();
    validate_batch_streaming_options(&streaming)?;
    validate_verification_target(&args.target)?;
    if args.target.account_id.is_none()
        && args.target.contact_id.is_none()
        && args.target.address.is_none()
    {
        return Err(SignatureClientError::Invalid(
            "Streaming MJKSMAP verification requires a trusted account, contact or address".into(),
        ));
    }
    let inputs = batch_inputs(&args.inputs);
    let target = args.target;
    let source = args.source.unwrap_or(HistorySource::Gui);
    let require_all_present = args.require_all_present;
    let map_path = args.map_path;
    let operation_id = args.operation_id.clone();
    let progress_id = operation_id.clone();
    state
        .run_stream(operation_id, move |client, cancellation| {
            let map_bytes = read_mjksmap_bounded(&map_path)?;
            let resolved = ResolvedTarget::new(client, &target)?;
            run_with_batch_streaming_options(
                client,
                &app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream_options| {
                    let result = client.verify_mjks_map_paths_stream(
                        majik_signature_client::MjksMapInput::Bytes(map_bytes.clone()),
                        &inputs,
                        &resolved.target(None),
                        require_all_present,
                        source,
                        stream_options,
                    )?;
                    Ok(MapVerifyDto {
                        results: result
                            .results
                            .into_iter()
                            .map(|entry| FileVerifyDto {
                                path: entry.path,
                                status: entry.status,
                                results: entry.results,
                                reason: entry.reason,
                                relocated_from: entry.relocated_from,
                            })
                            .collect(),
                        summary: BatchSummaryDto {
                            total: result.summary.total,
                            verified: result.summary.verified,
                            invalid: result.summary.invalid,
                            tampered: result.summary.tampered,
                            not_in_map: result.summary.not_in_map,
                            all_valid: result.summary.all_valid,
                        },
                        missing_from_batch: result.missing_from_batch,
                    })
                },
            )
        })
        .await
}

/// Continue an embedded V2 revision using the prior signed file's native path.
#[tauri::command]
pub async fn sign_file_embedded_stream_with_prior_v2<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingEmbeddedRevisionV2Args,
) -> Res<StreamingSignResultDto> {
    let StreamingEmbeddedRevisionV2Args {
        operation_id,
        input_path,
        output_path,
        prior_file_path,
        v2,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_native_path(&prior_file_path, "priorFilePath")?;
    validate_streaming_options(&streaming)?;
    validate_streaming_v2_sign_options(&options, v2.as_ref())?;
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let sign_options = streaming_v2_sign_options(client, &options, v2)?;
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    client
                        .sign_file_embedded_stream_with_prior_v2(
                            &input_path,
                            &output_path,
                            &prior_file_path,
                            &sign_options,
                            &context,
                            stream,
                            overwrite,
                        )
                        .map(StreamingSignResultDto::from)
                },
            )
        })
        .await
}

/// Continue a detached V2 revision using its prior source path and V2 sidecar envelope.
#[tauri::command]
pub async fn sign_file_detached_stream_with_prior_v2<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingDetachedRevisionV2Args,
) -> Res<StreamingSignResultDto> {
    let StreamingDetachedRevisionV2Args {
        operation_id,
        input_path,
        output_path,
        prior_file_path,
        v2,
        options,
        ctx,
        streaming,
        overwrite,
    } = args;
    validate_operation_id(&operation_id)?;
    validate_native_path(&input_path, "inputPath")?;
    validate_native_path(&output_path, "outputPath")?;
    validate_native_path(&prior_file_path, "priorFilePath")?;
    validate_streaming_options(&streaming)?;
    validate_detached_sign_dto(&options)?;
    if options
        .expected_signers
        .as_ref()
        .is_some_and(|refs| !refs.is_empty())
        || options.existing_envelope.is_some()
        || options.prior_file.is_some()
        || options.tsa.is_some()
    {
        return Err(SignatureClientError::Invalid(
            "V2 detached prior-path options must use v2.expectedSigners and v2.existingEnvelope; legacy envelope, prior-file, signer, and TSA fields are not accepted.".into(),
        ));
    }
    validate_streaming_v2_sign_options(&sign_detached_base_options(&options), v2.as_ref())?;
    if v2
        .as_ref()
        .is_some_and(|value| value.tsa.is_some() || value.trusted_tsa_signer.is_some())
    {
        return Err(SignatureClientError::Invalid(
            "The V2 prior-path revision API does not accept TSA attachment options.".into(),
        ));
    }
    let progress_id = operation_id.clone();

    state
        .run_stream(operation_id, move |client, cancellation| {
            let base = sign_detached_base_options(&options);
            let sign_options = streaming_v2_sign_options(client, &base, v2)?;
            let context = ctx.to_ctx();
            run_with_streaming_options(
                client,
                app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream| {
                    client
                        .sign_file_detached_stream_with_prior_v2(
                            &input_path,
                            &output_path,
                            &prior_file_path,
                            &sign_options,
                            &context,
                            stream,
                            overwrite,
                        )
                        .map(StreamingSignResultDto::from)
                },
            )
        })
        .await
}

/// Sign native source paths into a V2 MJKSMAP or detached V2 sidecars.
#[tauri::command]
pub async fn sign_batch_detached_paths_stream_v2<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingBatchSignV2Args,
) -> Res<StreamingBatchSignResultDto> {
    validate_operation_id(&args.operation_id)?;
    validate_batch_inputs(&args.inputs)?;
    let streaming = args.streaming.clone().unwrap_or_default();
    validate_batch_streaming_options(&streaming)?;
    validate_v2_batch_sign_options(&args.options)?;
    match args.options.mode.unwrap_or(BatchModeDto::Map) {
        BatchModeDto::Map => validate_native_path(
            args.map_output_path.as_deref().unwrap_or(""),
            "mapOutputPath",
        )?,
        BatchModeDto::Separate => {
            let output_dir = args.output_dir.as_deref().unwrap_or("");
            validate_native_path(output_dir, "outputDir")?;
            if !Path::new(output_dir).is_dir() {
                return Err(SignatureClientError::Invalid(
                    "outputDir must be an existing directory".into(),
                ));
            }
        }
    }
    let operation_id = args.operation_id.clone();
    let inputs = batch_inputs(&args.inputs);
    let wire_options = args.options;
    let context = args.ctx.unwrap_or_default().to_ctx();
    let map_output_path = args.map_output_path;
    let output_dir = args.output_dir;
    let overwrite = args.overwrite;
    let progress_id = operation_id.clone();
    state
        .run_stream(operation_id, move |client, cancellation| {
            let batch_options = streaming_v2_batch_sign_options(client, wire_options.clone())?;
            run_with_batch_streaming_options(
                client,
                &app,
                progress_id,
                cancellation,
                streaming,
                move |client, stream_options| match client.sign_batch_detached_paths_stream_v2(
                    &inputs,
                    Some(&batch_options),
                    &context,
                    stream_options,
                )? {
                    BatchSignResultV2::Map {
                        map_blob, failures, ..
                    } => {
                        let output = write_atomic_bytes(
                            map_output_path.as_deref().expect("validated mapOutputPath"),
                            &map_blob,
                            overwrite,
                        )?;
                        Ok(StreamingBatchSignResultDto {
                            mode: "map".into(),
                            map: Some(output.into()),
                            signatures: Vec::new(),
                            failures: failures
                                .into_iter()
                                .map(|failure| FailureDto {
                                    path: failure.path,
                                    error: failure.error,
                                })
                                .collect(),
                        })
                    }
                    BatchSignResultV2::Separate {
                        signatures,
                        failures,
                    } => {
                        let folder = Path::new(output_dir.as_deref().expect("validated outputDir"));
                        let mut outputs = Vec::with_capacity(signatures.len());
                        for (index, signature) in signatures.into_iter().enumerate() {
                            let leaf = Path::new(&signature.path)
                                .file_name()
                                .and_then(|name| name.to_str())
                                .unwrap_or("signature");
                            let path = folder.join(format!("{:05}-{leaf}.mjksig", index + 1));
                            let output = write_atomic_bytes(path, &signature.blob, overwrite)?;
                            outputs.push(BatchStreamingSignatureOutputDto {
                                manifest_path: signature.path,
                                output: output.into(),
                            });
                        }
                        Ok(StreamingBatchSignResultDto {
                            mode: "separate".into(),
                            map: None,
                            signatures: outputs,
                            failures: failures
                                .into_iter()
                                .map(|failure| FailureDto {
                                    path: failure.path,
                                    error: failure.error,
                                })
                                .collect(),
                        })
                    }
                },
            )
        })
        .await
}

/// Convert the Rust V2 batch wrapper into the TypeScript V2 wire contract.
/// The protocol's cryptographic result, envelope, and integrity primitives are serializable;
/// the Rust-only status/key-source wrapper enums are deliberately mapped here.
fn file_verify_result_v2_to_json(file: FileVerifyResultV2) -> serde_json::Value {
    let status = match file.status {
        FileVerifyStatusV2::Verified => "verified",
        FileVerifyStatusV2::Invalid => "invalid",
        FileVerifyStatusV2::Tampered => "tampered",
        FileVerifyStatusV2::NotInMap => "not_in_map",
    };

    let verification = file.verification.map(|verification| {
        let signer_results = verification
            .results
            .into_iter()
            .map(|signer| {
                let key_source = match signer.key_source {
                    VerificationKeySourceV2::Caller => "caller",
                    VerificationKeySourceV2::Embedded => "embedded",
                };
                serde_json::json!({
                    "valid": signer.verification.valid,
                    "signerId": signer.verification.signer_id,
                    "contentHash": signer.verification.content_hash,
                    "algorithms": signer.verification.algorithms,
                    "timestamp": signer.verification.timestamp,
                    "contentType": signer.verification.content_type,
                    "expired": signer.verification.expired,
                    "reason": signer.verification.reason,
                    "keySource": key_source,
                    "handler": signer.handler,
                    "commitmentOnly": signer.commitment_only,
                    "revisionVersion": signer.revision_version,
                })
            })
            .collect::<Vec<_>>();

        serde_json::json!({
            "valid": verification.valid,
            "results": signer_results,
            "envelope": verification.envelope,
            "handler": verification.handler,
            "mimeType": verification.mime_type,
            "policyIntegrity": verification.policy_integrity,
            "versionChainIntegrity": verification.version_chain_integrity,
            "sealIntegrity": verification.seal_integrity,
            "revisionAware": verification.revision_aware,
            "fileContentValid": verification.file_content_valid,
            "reason": verification.reason,
        })
    });

    serde_json::json!({
        "path": file.path,
        "status": status,
        "verification": verification,
        "reason": file.reason,
        "relocatedFrom": file.relocated_from,
    })
}

/// Verify native files against a V2 MJKSMAP with independent trusted keys or opt-in embedded keys.
#[tauri::command]
pub async fn verify_v2_mjks_map_paths_stream<R: Runtime>(
    state: State<'_, SigHandle>,
    app: AppHandle<R>,
    args: StreamingBatchVerifyV2Args,
) -> Res<serde_json::Value> {
    validate_operation_id(&args.operation_id)?;
    validate_native_path(&args.map_path, "mapPath")?;
    validate_batch_inputs(&args.inputs)?;
    let streaming = args.streaming.clone().unwrap_or_default();
    validate_batch_streaming_options(&streaming)?;
    let wire_options = args.v2.unwrap_or_default();
    validate_v2_map_verify_options(&wire_options)?;
    let inputs = batch_inputs(&args.inputs);
    let map_path = args.map_path;
    let context = args.ctx.unwrap_or_default().to_ctx();
    let operation_id = args.operation_id.clone();
    let progress_id = operation_id.clone();
    state
        .run_stream(operation_id, move |client, cancellation| {
            let map_bytes = read_mjksmap_bounded(&map_path)?;
            let map = MajikSignatureMapV2::from_mjksmap(&map_bytes)?;
            let expected_signers = resolve_streaming_v2_signers(
                client, wire_options.expected_signers.as_deref(), None,
            )?;
            if expected_signers.is_empty() && !wire_options.allow_embedded_signers {
                return Err(SignatureClientError::Invalid(
                    "V2 MJKSMAP verification requires trusted expectedSigners unless allowEmbeddedSigners is explicitly enabled.".into(),
                ));
            }
            let now = wire_options.now.as_deref().map(|value| {
                value.parse::<jiff::Timestamp>().map_err(|_| {
                    SignatureClientError::Invalid(format!("Invalid \"now\" timestamp: {value}"))
                })
            }).transpose()?;
            let options = MjksMapStreamingVerifyOptionsV2 {
                expected_signers: (!expected_signers.is_empty()).then_some(expected_signers),
                allow_embedded_signers: wire_options.allow_embedded_signers,
                expected_signer_id: wire_options.expected_signer_id.clone(),
                now,
                require_all_present: wire_options.require_all_present,
                mime_type: wire_options.mime_type.clone(),
                force_fallback: wire_options.force_fallback,
                required_algorithms: wire_options.required_algorithms.clone(),
            };
            run_with_batch_streaming_options(
                client, &app, progress_id, cancellation, streaming,
                move |client, stream_options| {
                    let result = client.verify_v2_mjks_map_paths_stream(
                        &map, &inputs, Some(&options), &context, stream_options,
                    )?;
                    let results = result
                        .results
                        .into_iter()
                        .map(file_verify_result_v2_to_json)
                        .collect::<Vec<_>>();
                    let summary = serde_json::json!({
                        "total": result.summary.total,
                        "verified": result.summary.verified,
                        "invalid": result.summary.invalid,
                        "tampered": result.summary.tampered,
                        "notInMap": result.summary.not_in_map,
                        "allValid": result.summary.all_valid,
                    });
                    Ok(serde_json::json!({
                        "results": results,
                        "summary": summary,
                        "missingFromBatch": result.missing_from_batch,
                        "trustedKeys": result.trusted_keys,
                    }))
                },
            )
        })
        .await
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    #[test]
    fn parses_v2_signer_references_with_camel_case_ipc_fields() {
        let account: StreamingSignerRefV2Dto =
            serde_json::from_value(serde_json::json!({ "accountId": "account-123" }))
                .expect("account reference should deserialize");
        assert!(matches!(
            account,
            StreamingSignerRefV2Dto::Account { account_id } if account_id == "account-123"
        ));

        let contact: StreamingSignerRefV2Dto =
            serde_json::from_value(serde_json::json!({ "contactId": "contact-123" }))
                .expect("contact reference should deserialize");
        assert!(matches!(
            contact,
            StreamingSignerRefV2Dto::Contact { contact_id } if contact_id == "contact-123"
        ));
    }

    #[test]
    fn maps_v2_batch_file_status_to_the_typescript_wire_contract() {
        let value = file_verify_result_v2_to_json(FileVerifyResultV2 {
            path: "docs/missing.pdf".into(),
            status: FileVerifyStatusV2::NotInMap,
            verification: None,
            reason: Some("No matching MJKSMAP entry".into()),
            relocated_from: None,
        });

        assert_eq!(value["path"], "docs/missing.pdf");
        assert_eq!(value["status"], "not_in_map");
        assert_eq!(value["reason"], "No matching MJKSMAP entry");
        assert!(value["verification"].is_null());
    }

    #[test]
    fn parses_v2_native_batch_wire_options() {
        let args: StreamingBatchVerifyV2Args = serde_json::from_value(serde_json::json!({
            "operationId": "verify-v2-map",
            "mapPath": "/tmp/map.mjksmap",
            "inputs": [{ "manifestPath": "contract.pdf", "sourcePath": "/tmp/contract.pdf" }],
            "v2": {
                "allowEmbeddedSigners": true,
                "requiredAlgorithms": ["classic:ed25519", "pq:ml-dsa-87"],
                "forceFallback": false
            }
        }))
        .expect("V2 MJKSMAP arguments should deserialize");
        let options = args.v2.expect("V2 options should be present");
        assert!(options.allow_embedded_signers);
        assert!(validate_v2_map_verify_options(&options).is_ok());
    }

    #[test]
    fn rejects_duplicate_v2_batch_algorithms_before_ipc_or_file_access() {
        let options = BatchDetachedOptionsV2WireDto {
            algorithms: Some(vec!["pq:ml-dsa-87".into(), "pq:ml-dsa-87".into()]),
            ..Default::default()
        };
        assert!(validate_v2_batch_sign_options(&options).is_err());
        let verify = StreamingMjksMapVerifyV2OptionsDto {
            required_algorithms: Some(vec!["classic:ed25519".into(), "classic:ed25519".into()]),
            ..Default::default()
        };
        assert!(validate_v2_map_verify_options(&verify).is_err());
    }

    #[test]
    fn rejects_empty_overlong_and_unsafe_native_paths() {
        assert!(validate_native_path("", "inputPath").is_err());
        assert!(validate_native_path(&"a".repeat(MAX_NATIVE_PATH_CHARS + 1), "inputPath").is_err());
        assert!(validate_native_path("bad\0path", "inputPath").is_err());
        assert!(validate_native_path("bad\u{202e}path", "inputPath").is_err());
        assert!(validate_native_path("folder/document.pdf", "inputPath").is_ok());
    }

    #[test]
    fn rejects_bad_operation_ids_and_chunks_outside_core_limits() {
        assert!(validate_operation_id("").is_err());
        assert!(validate_operation_id(&"x".repeat(MAX_OPERATION_ID_BYTES + 1)).is_err());
        assert!(validate_operation_id("op:1234-abc_1").is_ok());
        assert!(validate_operation_id("bad\nid").is_err());
        assert!(validate_streaming_options(&StreamingFileOptionsDto {
            chunk_size: Some(MAX_CHUNK_SIZE + 1),
            ..Default::default()
        })
        .is_err());
        assert!(validate_streaming_options(&StreamingFileOptionsDto {
            chunk_size: Some(MIN_CHUNK_SIZE),
            ..Default::default()
        })
        .is_ok());
        assert!(
            validate_batch_streaming_options(&BatchStreamingFileOptionsDto {
                chunk_size: Some(MAX_CHUNK_SIZE + 1),
                ..Default::default()
            })
            .is_err()
        );
    }

    #[test]
    fn rejects_batch_overflow_and_long_or_malicious_metadata_before_opening_sources() {
        let sample = StreamingBatchPathInputDto {
            manifest_path: "folder/file.bin".into(),
            source_path: "not-opened.bin".into(),
            mime_type: None,
        };
        assert!(validate_batch_inputs(&[]).is_err());
        assert!(
            validate_batch_inputs(&vec![sample.clone(); MAX_STREAMING_BATCH_FILES + 1]).is_err()
        );
        assert!(validate_batch_inputs(&[StreamingBatchPathInputDto {
            source_path: "x".repeat(MAX_NATIVE_PATH_CHARS + 1),
            ..sample.clone()
        }])
        .is_err());
        assert!(validate_batch_inputs(&[StreamingBatchPathInputDto {
            manifest_path: "bad\u{202e}name.pdf".into(),
            ..sample.clone()
        }])
        .is_err());
        assert!(validate_batch_inputs(&[StreamingBatchPathInputDto {
            manifest_path: "../escape.pdf".into(),
            ..sample.clone()
        }])
        .is_err());
        assert!(validate_batch_inputs(&[
            StreamingBatchPathInputDto {
                manifest_path: "folder/file.pdf".into(),
                ..sample.clone()
            },
            StreamingBatchPathInputDto {
                manifest_path: "folder\\file.pdf".into(),
                ..sample.clone()
            },
        ])
        .is_err());

        let oversized_metadata = vec![
            StreamingBatchPathInputDto {
                manifest_path: "m".repeat(4_096),
                source_path: "s".repeat(4_096),
                mime_type: None,
            };
            1_100
        ];
        assert!(validate_batch_inputs(&oversized_metadata).is_err());
    }

    #[test]
    fn rejects_large_signing_metadata_and_inline_envelopes_before_decode() {
        assert!(validate_bounded_text(&"m".repeat(1_025), "mimeType", 1_024).is_err());
        assert!(
            validate_signing_metadata(None, None, None, None, Some(&"n".repeat(4_097)), 0).is_err()
        );

        let oversized = FileInput::Bytes {
            data: "A".repeat((MAX_ENVELOPE_BYTES.div_ceil(3) * 4) as usize + 1),
            name: None,
            mime_type: None,
        };
        assert!(validate_file_input_metadata(&oversized, "existingEnvelope").is_err());

        let malformed_base64 = FileInput::Bytes {
            data: "not-base64!?".into(),
            name: None,
            mime_type: None,
        };
        assert!(malformed_base64
            .load_with(LoadLimits {
                max_bytes: MAX_ENVELOPE_BYTES,
                allow_empty: false,
            })
            .is_err());
    }

    #[test]
    fn rejects_overlong_trusted_verification_targets() {
        assert!(validate_verification_target(&VerifyTargetDto {
            address: Some("x".repeat(4_097)),
            ..Default::default()
        })
        .is_err());
    }
}
