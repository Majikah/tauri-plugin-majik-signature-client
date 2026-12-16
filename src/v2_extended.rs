//! Remaining V2 client workflows exposed as bounded, version-aware Tauri IPC.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use jiff::Timestamp;
use majik_signature_client::ipc::input::{deliver, FileInput, LoadLimits, OutputTarget};
use majik_signature_client::logs::HistorySource;
use majik_signature_client::majik_signature::core::hash::{
    HashAlgorithmId, MajikHash, MajikHashJSON,
};
use majik_signature_client::majik_signature::core::session_context::MajikSessionSigningContext;
use majik_signature_client::majik_signature::protocol::v1::signature::MajikSignature as MajikSignatureV1;
use majik_signature_client::majik_signature::protocol::v1::types::MajikSignerPublicKeys;
use majik_signature_client::majik_signature::protocol::v2::types::{
    MajikTimestampV2, MajikTsaRequestV2, SessionFileVerificationResultV2, TsaIdentityV2,
    TsaVerificationResultV2,
};
use majik_signature_client::majik_signature::protocol::v2::{
    BatchSignModeV2, BatchSignOptionsV2, BatchSignResultV2, BatchVerifyInputV2,
    BatchVerifyOptionsV2, EnvelopeInputV2, ExpectedSignerV2, FileVersionV2Input,
    MajikSignatureMapV2, MjksMapV2Input, SessionFileSignOptionsV2, SessionFileVerifyOptionsV2,
    SignFileV2Options, SignTsaOptionsV2,
};
use majik_signature_client::{
    BatchSignFileInputV2, BatchVerifyFileInput, OpContext, SignatureClient, SignatureClientError,
    SignerRefV2, VerifyTarget, VersionedFileSignOptions, VersionedFileSignOptionsV2,
    VersionedFileSignResult, VersionedFileVerifyOptions,
};
use serde::Deserialize;
use serde_json::{json, Value};

const MAX_BUFFERED_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_BATCH_ITEMS: usize = 10_000;
const MAX_ENVELOPE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TRUST_BYTES: usize = 1024 * 1024;

type Res<T> = Result<T, SignatureClientError>;

fn invalid(message: impl Into<String>) -> SignatureClientError {
    SignatureClientError::Invalid(message.into())
}

fn as_json<T: serde::Serialize>(value: &T) -> Res<Value> {
    serde_json::to_value(value)
        .map_err(|error| invalid(format!("Unable to serialize V2 operation result: {error}")))
}

fn parse_hash_algorithm(value: Option<&str>) -> Res<Option<HashAlgorithmId>> {
    value
        .map(|value| HashAlgorithmId::parse(value).map_err(|error| invalid(error.to_string())))
        .transpose()
}

fn parse_hash(value: Option<MajikHashJSON>, field: &str) -> Res<Option<MajikHash>> {
    value
        .as_ref()
        .map(|value| {
            MajikHash::from_json(value)
                .map_err(|error| invalid(format!("Invalid {field}: {error}")))
        })
        .transpose()
}

fn parse_now(value: Option<&str>) -> Res<Option<Timestamp>> {
    value
        .map(|value| {
            value
                .parse::<Timestamp>()
                .map_err(|error| invalid(format!("Invalid verification timestamp: {error}")))
        })
        .transpose()
}

fn load_bounded(
    input: &FileInput,
    remaining: u64,
) -> Res<majik_signature_client::ipc::input::LoadedFile> {
    input.load_with(LoadLimits {
        max_bytes: remaining,
        allow_empty: false,
    })
}

fn load_envelope(input: &FileInput) -> Res<EnvelopeInputV2> {
    let loaded = input.load_with(LoadLimits {
        max_bytes: MAX_ENVELOPE_BYTES,
        allow_empty: false,
    })?;
    if let Ok(envelope) = serde_json::from_slice(&loaded.bytes) {
        return Ok(EnvelopeInputV2::Json(Box::new(envelope)));
    }
    Ok(EnvelopeInputV2::Mjksig(loaded.bytes))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V2OperationContextDto {
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub source: Option<HistorySource>,
}

impl V2OperationContextDto {
    fn to_context(&self) -> OpContext {
        OpContext {
            account_id: self.account_id.clone(),
            source: self.source.unwrap_or(HistorySource::Gui),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct V2FileSigningOptionsDto {
    #[serde(default)]
    pub algorithms: Option<Vec<String>>,
    #[serde(default)]
    pub hash_algorithm: Option<String>,
    #[serde(default)]
    pub session_context_hash: Option<MajikHashJSON>,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub valid_until: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    #[serde(default)]
    pub existing_envelope: Option<FileInput>,
    #[serde(default)]
    pub file_version: Option<FileVersionV2Input>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub policy: Option<
        majik_signature_client::majik_signature::protocol::v2::types::EnvelopePolicyOptionsV2,
    >,
    #[serde(default)]
    pub expected_signers: Option<Vec<V2SignerRefDto>>,
    #[serde(default)]
    pub save_history_payload: Option<bool>,
}

fn build_file_sign_options(
    client: &SignatureClient,
    dto: &V2FileSigningOptionsDto,
    file_mime: Option<&str>,
) -> Res<SignFileV2Options> {
    let existing_envelope = dto
        .existing_envelope
        .as_ref()
        .map(|input| {
            input
                .load_with(LoadLimits {
                    max_bytes: MAX_ENVELOPE_BYTES,
                    allow_empty: false,
                })
                .map(|loaded| EnvelopeInputV2::Mjksig(loaded.bytes))
        })
        .transpose()?;

    Ok(SignFileV2Options {
        algorithms: dto.algorithms.clone(),
        hash_algorithm: parse_hash_algorithm(dto.hash_algorithm.as_deref())?,
        session_context_hash: parse_hash(dto.session_context_hash.clone(), "sessionContextHash")?,
        content_type: dto.content_type.clone(),
        timestamp: dto.timestamp.clone(),
        valid_until: dto.valid_until.clone(),
        existing_envelope,
        file_version: dto.file_version.clone(),
        message: dto.message.clone(),
        mime_type: dto
            .mime_type
            .clone()
            .or_else(|| file_mime.map(str::to_owned)),
        force_fallback: dto.force_fallback,
        policy: dto.policy.clone(),
        expected_signers: resolve_v2_signers(
            client,
            dto.expected_signers.as_deref(),
            dto.algorithms.as_deref(),
        )?,
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum V2SignerRefDto {
    Account { account_id: String },
    Contact { contact_id: String },
    Expected(ExpectedSignerV2),
}

fn resolve_v2_signers(
    client: &SignatureClient,
    refs: Option<&[V2SignerRefDto]>,
    algorithms: Option<&[String]>,
) -> Res<Option<Vec<ExpectedSignerV2>>> {
    let Some(refs) = refs else {
        return Ok(None);
    };
    if refs.len() > 10_000 {
        return Err(invalid("expectedSigners cannot exceed 10000 entries"));
    }
    let mut signers = Vec::with_capacity(refs.len());
    for reference in refs {
        match reference {
            V2SignerRefDto::Account { account_id } => {
                if account_id.trim().is_empty() {
                    return Err(invalid("expectedSigners accountId must not be empty"));
                }
                signers.push(client.expected_signer_v2_for_account(Some(account_id), algorithms)?);
            }
            V2SignerRefDto::Contact { contact_id } => {
                if contact_id.trim().is_empty() {
                    return Err(invalid("expectedSigners contactId must not be empty"));
                }
                let resolved = client
                    .build_expected_signers_v2(&[SignerRefV2::Contact(contact_id)], algorithms)?;
                signers.extend(resolved);
            }
            V2SignerRefDto::Expected(expected) => signers.push(expected.clone()),
        }
    }
    Ok(Some(signers))
}

fn resolve_one_v2_signer(
    client: &SignatureClient,
    signer: Option<&V2SignerRefDto>,
    algorithms: Option<&[String]>,
    field: &str,
) -> Res<Option<ExpectedSignerV2>> {
    let Some(signer) = signer else {
        return Ok(None);
    };
    let resolved = resolve_v2_signers(client, Some(std::slice::from_ref(signer)), algorithms)?
        .unwrap_or_default();
    resolved
        .into_iter()
        .next()
        .map(Some)
        .ok_or_else(|| invalid(format!("{field} did not resolve to a V2 signer descriptor")))
}

fn parse_expected_signer_v1(value: Value) -> Res<MajikSignerPublicKeys> {
    let encoded = serde_json::to_vec(&value)
        .map_err(|error| invalid(format!("Invalid expectedSignerV1: {error}")))?;
    if encoded.len() > MAX_TRUST_BYTES {
        return Err(invalid("expectedSignerV1 exceeds the 1 MiB limit"));
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct V1ExpectedSigner {
        signer_id: String,
        ed_public_key: String,
        ml_dsa_public_key: String,
    }
    let dto: V1ExpectedSigner = serde_json::from_value(value)
        .map_err(|error| invalid(format!("Invalid expectedSignerV1: {error}")))?;
    if dto.signer_id.trim().is_empty() {
        return Err(invalid("expectedSignerV1.signerId must not be empty"));
    }
    let ed_public_key = BASE64
        .decode(dto.ed_public_key)
        .map_err(|_| invalid("expectedSignerV1.edPublicKey must be standard Base64"))?;
    let ml_dsa_public_key = BASE64
        .decode(dto.ml_dsa_public_key)
        .map_err(|_| invalid("expectedSignerV1.mlDsaPublicKey must be standard Base64"))?;
    if ed_public_key.len() != 32 || ml_dsa_public_key.len() != 2592 {
        return Err(invalid(
            "expectedSignerV1 public-key lengths do not match the V1 Ed25519 + ML-DSA-87 profile",
        ));
    }
    Ok(MajikSignerPublicKeys {
        signer_id: dto.signer_id,
        ed_public_key,
        ml_dsa_public_key,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignEmbeddedV2WithSessionContextArgs {
    pub input: FileInput,
    #[serde(default)]
    pub output: Option<OutputTarget>,
    pub options: V2FileSigningOptionsDto,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

/// V2 embedded signing with the caller's independently established session-context digest.
/// The published 2.3.2 generic IPC DTO omits this field, so this adapter preserves it explicitly.
pub fn sign_file_versioned_with_session_context(
    client: &mut SignatureClient,
    args: SignEmbeddedV2WithSessionContextArgs,
) -> Res<Value> {
    if args.options.session_context_hash.is_none() {
        return Err(invalid(
            "sessionContextHash is required for this embedded V2 signing operation",
        ));
    }
    let loaded = args.input.load_with(LoadLimits {
        max_bytes: MAX_BUFFERED_BYTES,
        allow_empty: false,
    })?;
    let options = build_file_sign_options(client, &args.options, loaded.mime_type.as_deref())?;
    let versioned_options = VersionedFileSignOptions::V2(Box::new(VersionedFileSignOptionsV2 {
        options,
        save_history_payload: args.options.save_history_payload,
    }));
    match client.sign_file_versioned(
        &loaded.bytes,
        Some(&versioned_options),
        &args.context.to_context(),
    )? {
        VersionedFileSignResult::V2(result) => Ok(json!({
            "file": deliver(result.blob, args.output.as_ref())?,
            "signature": as_json(&result.signature.to_json())?,
            "protocolVersion": 2,
            "handler": result.handler,
            "mimeType": result.mime_type,
            "envelope": result.envelope,
        })),
        VersionedFileSignResult::V1(_) => Err(invalid(
            "The session-context embedded signing command only supports protocol V2",
        )),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchEmbeddedSignItemDto {
    pub input: FileInput,
    #[serde(default)]
    pub output: Option<OutputTarget>,
    #[serde(default)]
    pub options: V2FileSigningOptionsDto,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchEmbeddedSignArgs {
    pub files: Vec<BatchEmbeddedSignItemDto>,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn batch_sign_files_versioned(
    client: &mut SignatureClient,
    args: BatchEmbeddedSignArgs,
) -> Res<Value> {
    if args.files.len() > MAX_BATCH_ITEMS {
        return Err(invalid(format!(
            "Batch signing accepts at most {MAX_BATCH_ITEMS} files"
        )));
    }
    let mut remaining = MAX_BUFFERED_BYTES;
    let mut inputs = Vec::with_capacity(args.files.len());
    let mut targets = Vec::with_capacity(args.files.len());
    for (index, item) in args.files.iter().enumerate() {
        let loaded = load_bounded(&item.input, remaining)?;
        remaining = remaining.saturating_sub(loaded.bytes.len() as u64);
        let options = build_file_sign_options(client, &item.options, loaded.mime_type.as_deref())?;
        inputs.push(BatchSignFileInputV2 {
            file: loaded.bytes,
            options,
            save_history: item.options.save_history_payload,
        });
        targets.push(item.output.clone());
        if index > MAX_BATCH_ITEMS {
            return Err(invalid("Batch item count exceeded its configured limit"));
        }
    }

    let outputs = client.batch_sign_files(&inputs, &args.context.to_context())?;
    let mut results = Vec::with_capacity(outputs.len());
    for (index, output) in outputs.into_iter().enumerate() {
        if let Some(error) = output.error {
            results.push(json!({
                "index": index,
                "ok": false,
                "error": error,
            }));
            continue;
        }
        let blob = output.blob.ok_or_else(|| {
            invalid("Native V2 batch signing returned neither a file nor an error")
        })?;
        let signature = output
            .signature
            .ok_or_else(|| invalid("Native V2 batch signing omitted its signature record"))?;
        results.push(json!({
            "index": index,
            "ok": true,
            "file": deliver(blob, targets.get(index).and_then(Option::as_ref))?,
            "signature": as_json(&signature.to_json())?,
            "serialized": output.serialized,
            "handler": output.handler,
            "mimeType": output.mime_type,
        }));
    }
    Ok(json!({ "protocolVersion": 2, "results": results }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedBatchVerifyFileDto {
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedBatchVerifyArgs {
    pub files: Vec<MixedBatchVerifyFileDto>,
    #[serde(default)]
    pub expected_signer_v1: Option<Value>,
    #[serde(default)]
    pub expected_signers_v2: Option<Vec<V2SignerRefDto>>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub expected_signer_id: Option<String>,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn batch_verify_files_versioned(
    client: &mut SignatureClient,
    args: MixedBatchVerifyArgs,
) -> Res<Value> {
    if args.files.len() > MAX_BATCH_ITEMS {
        return Err(invalid(format!(
            "Batch verification accepts at most {MAX_BATCH_ITEMS} files"
        )));
    }

    let now = parse_now(args.now.as_deref())?;
    let trusted_v2 = resolve_v2_signers(client, args.expected_signers_v2.as_deref(), None)?;
    let trusted_v1 = args
        .expected_signer_v1
        .clone()
        .map(parse_expected_signer_v1)
        .transpose()?;
    let mut remaining = MAX_BUFFERED_BYTES;
    let mut v1_items = Vec::new();
    let mut v1_indices = Vec::new();
    let mut v2_items = Vec::new();
    let mut v2_indices = Vec::new();
    let mut initial_errors: HashMap<usize, String> = HashMap::new();

    for (index, item) in args.files.iter().enumerate() {
        let loaded = match load_bounded(&item.input, remaining) {
            Ok(loaded) => loaded,
            Err(error) => {
                initial_errors.insert(index, error.to_string());
                continue;
            }
        };
        remaining = remaining.saturating_sub(loaded.bytes.len() as u64);
        let mime_type = item.mime_type.clone().or(loaded.mime_type);
        let is_v1 = MajikSignatureV1::extract_from(&loaded.bytes, mime_type.as_deref())
            .map(|records| !records.is_empty())
            .unwrap_or(false);
        let input = BatchVerifyFileInput {
            file: loaded.bytes,
            mime_type,
        };
        if is_v1 {
            v1_indices.push(index);
            v1_items.push(input);
        } else {
            v2_indices.push(index);
            v2_items.push(input);
        }
    }

    let mut results: Vec<Option<Value>> = vec![None; args.files.len()];
    for (index, error) in initial_errors {
        results[index] = Some(json!({
            "index": index,
            "protocolVersion": null,
            "ok": false,
            "error": error,
        }));
    }

    if !v1_items.is_empty() {
        if trusted_v1.is_none() && !args.allow_embedded_signers {
            for index in &v1_indices {
                results[*index] = Some(json!({
                    "index": index,
                    "protocolVersion": 1,
                    "ok": false,
                    "error": "Independent V1 signer material is required unless allowEmbeddedSigners is explicitly enabled.",
                }));
            }
        } else {
            let target = VerifyTarget {
                public_keys: trusted_v1.as_ref(),
                expected_signer_id: args.expected_signer_id.as_deref(),
                now,
                ..Default::default()
            };
            let options = VersionedFileVerifyOptions::V1(target);
            let outputs =
                client.batch_verify_files(&v1_items, Some(&options), &args.context.to_context())?;
            for (index, output) in v1_indices.into_iter().zip(outputs) {
                results[index] = Some(batch_verify_output_json(index, 1, output)?);
            }
        }
    }

    if !v2_items.is_empty() {
        if trusted_v2.as_ref().is_none_or(Vec::is_empty) && !args.allow_embedded_signers {
            for index in &v2_indices {
                results[*index] = Some(json!({
                    "index": index,
                    "protocolVersion": 2,
                    "ok": false,
                    "error": "Independent V2 expectedSigners are required unless allowEmbeddedSigners is explicitly enabled.",
                }));
            }
        } else {
            let options =
                majik_signature_client::majik_signature::protocol::v2::VerifyFileV2Options {
                    expected_signers: trusted_v2.clone(),
                    allow_embedded_signers: args.allow_embedded_signers,
                    now,
                    mime_type: None,
                    force_fallback: args.force_fallback,
                };
            let versioned = VersionedFileVerifyOptions::V2(options);
            let outputs = client.batch_verify_files(
                &v2_items,
                Some(&versioned),
                &args.context.to_context(),
            )?;
            for (index, output) in v2_indices.into_iter().zip(outputs) {
                results[index] = Some(batch_verify_output_json(index, 2, output)?);
            }
        }
    }

    Ok(json!({
        "protocol": "mixed-v1-v2",
        "results": results.into_iter().map(|result| result.unwrap_or_else(|| json!({
            "ok": false,
            "error": "Batch verification did not produce an outcome.",
        }))).collect::<Vec<_>>(),
    }))
}

fn batch_verify_output_json(
    index: usize,
    protocol_version: u8,
    output: majik_signature_client::BatchVerifyFileOutput,
) -> Res<Value> {
    if let Some(error) = output.error {
        return Ok(json!({
            "index": index,
            "protocolVersion": protocol_version,
            "ok": false,
            "mimeType": output.mime_type,
            "handler": output.handler,
            "error": error,
        }));
    }
    let verification = output.verification.ok_or_else(|| {
        invalid("Native batch verification returned neither a result nor an error")
    })?;
    let details = match verification {
        majik_signature_client::VersionedFileVerifyResult::V1(result) => as_json(&result)?,
        majik_signature_client::VersionedFileVerifyResult::V2(result) => {
            file_verification_json(&result)?
        }
    };
    let valid = details
        .get("valid")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(json!({
        "index": index,
        "protocolVersion": protocol_version,
        "ok": valid,
        "verification": details,
        "mimeType": output.mime_type,
        "handler": output.handler,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetachedV2TsaSignArgs {
    pub input: FileInput,
    #[serde(default)]
    pub output: Option<OutputTarget>,
    #[serde(default)]
    pub stripped_output: Option<OutputTarget>,
    #[serde(default)]
    pub options: V2FileSigningOptionsDto,
    #[serde(default)]
    pub tsa: Option<MajikTimestampV2>,
    #[serde(default)]
    pub trusted_tsa_signer: Option<V2SignerRefDto>,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn sign_file_detached_v2_with_tsa(
    client: &mut SignatureClient,
    args: DetachedV2TsaSignArgs,
) -> Res<Value> {
    if args.tsa.is_some() != args.trusted_tsa_signer.is_some() {
        return Err(invalid(
            "tsa and trustedTsaSigner must be supplied together for detached V2 signing",
        ));
    }
    let loaded = args.input.load_with(LoadLimits {
        max_bytes: MAX_BUFFERED_BYTES,
        allow_empty: false,
    })?;
    let options = build_file_sign_options(client, &args.options, loaded.mime_type.as_deref())?;
    let trusted_tsa_signer = resolve_one_v2_signer(
        client,
        args.trusted_tsa_signer.as_ref(),
        args.options.algorithms.as_deref(),
        "trustedTsaSigner",
    )?;
    let result = client.sign_file_detached_v2_with_tsa(
        &loaded.bytes,
        &options,
        args.tsa.as_ref(),
        trusted_tsa_signer.as_ref(),
        &args.context.to_context(),
    )?;
    Ok(json!({
        "protocolVersion": 2,
        "envelope": deliver(result.mjksig, args.output.as_ref())?,
        "stripped": args
            .stripped_output
            .as_ref()
            .map(|target| deliver(result.blob, Some(target)))
            .transpose()?,
        "signature": as_json(&result.signature.to_json())?,
        "handler": result.handler,
        "mimeType": result.mime_type,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSigningContextDto {
    pub session_id: String,
    pub challenge_id: String,
    pub policy_hash: String,
}

impl SessionSigningContextDto {
    fn into_context(self) -> MajikSessionSigningContext {
        MajikSessionSigningContext {
            session_id: self.session_id,
            challenge_id: self.challenge_id,
            policy_hash: self.policy_hash,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignSessionFileArgs {
    pub input: FileInput,
    #[serde(default)]
    pub output: Option<OutputTarget>,
    #[serde(default)]
    pub envelope_output: Option<OutputTarget>,
    pub session_context: SessionSigningContextDto,
    #[serde(default)]
    pub algorithms: Option<Vec<String>>,
    #[serde(default)]
    pub hash_algorithm: Option<String>,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub valid_until: Option<String>,
    #[serde(default)]
    pub policy: Option<
        majik_signature_client::majik_signature::protocol::v2::types::EnvelopePolicyOptionsV2,
    >,
    #[serde(default)]
    pub expected_signers: Option<Vec<V2SignerRefDto>>,
    #[serde(default)]
    pub existing_envelope: Option<FileInput>,
    #[serde(default)]
    pub file_version: Option<FileVersionV2Input>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub tsa: Option<MajikTimestampV2>,
    #[serde(default)]
    pub trusted_tsa_signer: Option<V2SignerRefDto>,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn sign_session_file_v2(client: &mut SignatureClient, args: SignSessionFileArgs) -> Res<Value> {
    if args.tsa.is_some() && args.trusted_tsa_signer.is_none() {
        return Err(invalid(
            "trustedTsaSigner is required when a session TSA token is attached",
        ));
    }
    let loaded = args.input.load_with(LoadLimits {
        max_bytes: MAX_BUFFERED_BYTES,
        allow_empty: false,
    })?;
    let existing_envelope = args
        .existing_envelope
        .as_ref()
        .map(load_envelope)
        .transpose()?;
    let expected_signers = resolve_v2_signers(
        client,
        args.expected_signers.as_deref(),
        args.algorithms.as_deref(),
    )?;
    let trusted_tsa_signer = resolve_one_v2_signer(
        client,
        args.trusted_tsa_signer.as_ref(),
        args.algorithms.as_deref(),
        "trustedTsaSigner",
    )?;
    let options = SessionFileSignOptionsV2 {
        session_context: args.session_context.into_context(),
        algorithms: args.algorithms.clone(),
        hash_algorithm: parse_hash_algorithm(args.hash_algorithm.as_deref())?,
        content_type: args.content_type,
        timestamp: args.timestamp,
        mime_type: args.mime_type.or(loaded.mime_type.clone()),
        valid_until: args.valid_until,
        policy: args.policy,
        expected_signers,
        existing_envelope,
        file_version: args.file_version,
        message: args.message,
        tsa: args.tsa,
        trusted_tsa_signer,
    };
    let result =
        client.sign_session_file_v2(&loaded.bytes, &options, &args.context.to_context())?;
    Ok(json!({
        "protocolVersion": 2,
        "file": deliver(result.blob, args.output.as_ref())?,
        "envelopeFile": deliver(result.mjksig, args.envelope_output.as_ref())?,
        "envelope": result.envelope,
        "signature": result.signature,
        "handler": result.handler,
        "mimeType": result.mime_type,
        "sessionContextHash": result.session_context_hash,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifySessionFileArgs {
    pub input: FileInput,
    pub envelope: FileInput,
    #[serde(default)]
    pub expected_session_contexts: HashMap<String, SessionSigningContextDto>,
    #[serde(default)]
    pub expected_signer_public_keys: HashMap<String, V2SignerRefDto>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub trusted_tsa_public_keys: Option<V2SignerRefDto>,
    #[serde(default)]
    pub require_tsa: Option<bool>,
    #[serde(default)]
    pub require_trusted_tsa: Option<bool>,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn verify_session_file_v2(
    client: &mut SignatureClient,
    args: VerifySessionFileArgs,
) -> Res<Value> {
    let loaded = args.input.load_with(LoadLimits {
        max_bytes: MAX_BUFFERED_BYTES,
        allow_empty: false,
    })?;
    let envelope = load_envelope(&args.envelope)?;
    let contexts: HashMap<String, MajikSessionSigningContext> = args
        .expected_session_contexts
        .into_iter()
        .map(|(key, value)| (key, value.into_context()))
        .collect();
    if contexts.is_empty() || args.expected_signer_public_keys.is_empty() {
        return Err(invalid(
            "Session verification requires expectedSessionContexts and expectedSignerPublicKeys from the authoritative session state",
        ));
    }
    let mut trusted_signer_keys = HashMap::new();
    for (signer_id, signer_ref) in args.expected_signer_public_keys {
        let signer =
            resolve_one_v2_signer(client, Some(&signer_ref), None, "expectedSignerPublicKeys")?
                .ok_or_else(|| invalid("expectedSignerPublicKeys entry did not resolve"))?;
        trusted_signer_keys.insert(signer_id, signer);
    }
    let trusted_tsa_public_keys = resolve_one_v2_signer(
        client,
        args.trusted_tsa_public_keys.as_ref(),
        None,
        "trustedTsaPublicKeys",
    )?;
    let options = SessionFileVerifyOptionsV2 {
        expected_session_contexts: contexts,
        expected_signer_public_keys: trusted_signer_keys,
        mime_type: args.mime_type.or(loaded.mime_type),
        now: parse_now(args.now.as_deref())?,
        trusted_tsa_public_keys,
        require_tsa: args.require_tsa,
        require_trusted_tsa: args.require_trusted_tsa,
    };
    let result = client.verify_session_file_v2(
        &loaded.bytes,
        &envelope,
        &options,
        &args.context.to_context(),
    )?;
    session_verification_json(result)
}

fn session_verification_json(result: SessionFileVerificationResultV2) -> Res<Value> {
    let tsa_results = result
        .tsa_results
        .iter()
        .map(|item| {
            json!({
                "signerId": item.signer_id,
                "present": item.present,
                "valid": item.valid,
                "trusted": item.trusted,
                "reason": item.reason,
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "protocolVersion": 2,
        "valid": result.valid,
        "results": as_json(&result.results)?,
        "tsaResults": tsa_results,
        "policyIntegrity": as_json(&result.policy_integrity)?,
        "versionChainIntegrity": as_json(&result.version_chain_integrity)?,
        "sealIntegrity": as_json(&result.seal_integrity)?,
        "reason": result.reason,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TsaSignOptionsDto {
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub nonce: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub algorithms: Option<Vec<String>>,
    #[serde(default)]
    pub hash_algorithm: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignTsaV2Args {
    pub request: MajikTsaRequestV2,
    pub identity: TsaIdentityV2,
    #[serde(default)]
    pub options: Option<TsaSignOptionsDto>,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

pub fn sign_tsa_v2(client: &mut SignatureClient, args: SignTsaV2Args) -> Res<Value> {
    let options = args
        .options
        .map(|dto| {
            Ok::<SignTsaOptionsV2, SignatureClientError>(SignTsaOptionsV2 {
                timestamp: dto.timestamp,
                nonce: dto.nonce,
                id: dto.id,
                algorithms: dto.algorithms,
                hash_algorithm: parse_hash_algorithm(dto.hash_algorithm.as_deref())?,
            })
        })
        .transpose()?;
    let token = client.sign_tsa_v2(
        &args.request,
        args.identity,
        options.as_ref(),
        &args.context.to_context(),
    )?;
    as_json(&token)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyTsaV2Args {
    /// JSON text or the canonical Base64 serialized signature record.
    pub signature: String,
    #[serde(default)]
    pub trusted_tsa_signer: Option<V2SignerRefDto>,
}

pub fn verify_tsa_v2(client: &SignatureClient, args: VerifyTsaV2Args) -> Res<Value> {
    if args.signature.trim().is_empty() || args.signature.len() > 16 * 1024 * 1024 {
        return Err(invalid("signature must contain between 1 byte and 16 MiB"));
    }
    let trusted_tsa_signer = resolve_one_v2_signer(
        client,
        args.trusted_tsa_signer.as_ref(),
        None,
        "trustedTsaSigner",
    )?;
    let parsed = client.parse_versioned_signature_str(&args.signature)?;
    let signature = match parsed {
        majik_signature_client::majik_signature::MajikSignatureRecordInput::V2(signature) => {
            signature
        }
        majik_signature_client::majik_signature::MajikSignatureRecordInput::V1(_) => {
            return Err(invalid("verifyTsaV2 accepts only a V2 signature record"));
        }
    };
    let result: TsaVerificationResultV2 =
        client.verify_tsa_v2(&signature, trusted_tsa_signer.as_ref())?;
    as_json(&result)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetachedMapFileDto {
    pub path: String,
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignBatchDetachedV2OptionsDto {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub continue_on_error: bool,
    #[serde(default)]
    pub algorithms: Option<Vec<String>>,
    #[serde(default)]
    pub hash_algorithm: Option<String>,
    #[serde(default)]
    pub session_context_hash: Option<MajikHashJSON>,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub valid_until: Option<String>,
    #[serde(default)]
    pub policy: Option<
        majik_signature_client::majik_signature::protocol::v2::types::EnvelopePolicyOptionsV2,
    >,
    #[serde(default)]
    pub expected_signers: Option<Vec<V2SignerRefDto>>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignBatchDetachedV2Args {
    pub files: Vec<DetachedMapFileDto>,
    #[serde(default)]
    pub options: SignBatchDetachedV2OptionsDto,
    #[serde(default)]
    pub map_output: Option<OutputTarget>,
    #[serde(default)]
    pub output_directory: Option<String>,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default)]
    pub context: V2OperationContextDto,
}

fn safe_output_path(directory: &str, relative: &str) -> Res<String> {
    let path = Path::new(relative);
    if path.as_os_str().is_empty()
        || path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(invalid("MJKSMAP relative paths must not be empty, absolute, or contain parent-directory segments"));
    }
    let joined: PathBuf = Path::new(directory).join(path);
    Ok(joined.to_string_lossy().into_owned())
}

fn batch_failures_json(
    failures: &[majik_signature_client::majik_signature::protocol::v2::BatchSignFailureV2],
) -> Value {
    Value::Array(
        failures
            .iter()
            .map(|failure| {
                json!({
                    "path": failure.path,
                    "error": failure.error,
                })
            })
            .collect(),
    )
}

fn file_verification_json(
    result: &majik_signature_client::majik_signature::protocol::v2::FileVerificationV2,
) -> Res<Value> {
    use majik_signature_client::majik_signature::protocol::v2::VerificationKeySourceV2;
    let signer_results = result
        .results
        .iter()
        .map(|item| {
            Ok(json!({
                "verification": as_json(&item.verification)?,
                "keySource": match item.key_source {
                    VerificationKeySourceV2::Caller => "caller",
                    VerificationKeySourceV2::Embedded => "embedded",
                },
                "handler": item.handler,
                "commitmentOnly": item.commitment_only,
                "revisionVersion": item.revision_version,
            }))
        })
        .collect::<Res<Vec<_>>>()?;
    Ok(json!({
        "valid": result.valid,
        "revisionAware": result.revision_aware,
        "fileContentValid": result.file_content_valid,
        "results": signer_results,
        "envelope": result.envelope,
        "handler": result.handler,
        "mimeType": result.mime_type,
        "policyIntegrity": as_json(&result.policy_integrity)?,
        "versionChainIntegrity": as_json(&result.version_chain_integrity)?,
        "sealIntegrity": as_json(&result.seal_integrity)?,
        "reason": result.reason,
    }))
}

pub fn sign_batch_detached_v2(
    client: &mut SignatureClient,
    args: SignBatchDetachedV2Args,
) -> Res<Value> {
    if args.files.is_empty() || args.files.len() > MAX_BATCH_ITEMS {
        return Err(invalid(format!(
            "Detached V2 batch signing accepts 1 to {MAX_BATCH_ITEMS} files"
        )));
    }
    let mode = match args.options.mode.as_deref().unwrap_or("map") {
        "map" => BatchSignModeV2::Map,
        "separate" => BatchSignModeV2::Separate,
        _ => return Err(invalid("options.mode must be either 'map' or 'separate'")),
    };
    let hash_algorithm = parse_hash_algorithm(args.options.hash_algorithm.as_deref())?;
    let session_context_hash = parse_hash(
        args.options.session_context_hash.clone(),
        "sessionContextHash",
    )?;
    let mut remaining = MAX_BUFFERED_BYTES;
    let mut files = Vec::with_capacity(args.files.len());
    for item in &args.files {
        if item.path.trim().is_empty() || item.path.len() > 4096 {
            return Err(invalid(
                "Each detached batch path must be a non-empty relative path of at most 4096 bytes",
            ));
        }
        let loaded = load_bounded(&item.input, remaining)?;
        remaining = remaining.saturating_sub(loaded.bytes.len() as u64);
        files.push(
            majik_signature_client::majik_signature::protocol::v2::BatchFileInputV2 {
                path: item.path.clone(),
                blob: loaded.bytes,
                mime_type: item.mime_type.clone().or(loaded.mime_type),
            },
        );
    }
    let expected_signers = resolve_v2_signers(
        client,
        args.options.expected_signers.as_deref(),
        args.options.algorithms.as_deref(),
    )?;
    let options = BatchSignOptionsV2 {
        mode: Some(mode),
        continue_on_error: args.options.continue_on_error,
        algorithms: args.options.algorithms,
        hash_algorithm,
        content_type: args.options.content_type,
        timestamp: args.options.timestamp,
        valid_until: args.options.valid_until,
        session_context_hash,
        policy: args.options.policy,
        expected_signers,
        message: args.options.message,
        mime_type: args.options.mime_type,
        force_fallback: args.options.force_fallback,
    };
    let result = client.sign_batch_detached(&files, Some(&options), &args.context.to_context())?;
    match result {
        BatchSignResultV2::Map {
            map,
            map_blob,
            failures,
        } => Ok(json!({
            "protocolVersion": 2,
            "mode": "map",
            "map": map.to_json(),
            "mapFile": deliver(map_blob, args.map_output.as_ref())?,
            "failures": batch_failures_json(&failures),
        })),
        BatchSignResultV2::Separate {
            signatures,
            failures,
        } => {
            let mut results = Vec::with_capacity(signatures.len());
            for signature in signatures {
                let target = args
                    .output_directory
                    .as_deref()
                    .map(|directory| safe_output_path(directory, &signature.path))
                    .transpose()?
                    .map(|path| OutputTarget {
                        path: Some(path),
                        overwrite: args.overwrite,
                    });
                results.push(json!({
                    "path": signature.path,
                    "file": deliver(signature.blob, target.as_ref())?,
                }));
            }
            Ok(json!({
                "protocolVersion": 2,
                "mode": "separate",
                "signatures": results,
                "failures": batch_failures_json(&failures),
            }))
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MjksMapVerifyFileDto {
    pub path: String,
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyFilesFromV2MjksMapArgs {
    pub map: Value,
    pub files: Vec<MjksMapVerifyFileDto>,
    #[serde(default)]
    pub expected_signers: Option<Vec<V2SignerRefDto>>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub expected_signer_id: Option<String>,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub require_all_present: bool,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_files_from_v2_mjksmap(
    client: &SignatureClient,
    args: VerifyFilesFromV2MjksMapArgs,
) -> Res<Value> {
    if args.files.len() > MAX_BATCH_ITEMS {
        return Err(invalid(format!(
            "MJKSMAP verification accepts at most {MAX_BATCH_ITEMS} files"
        )));
    }
    if args.expected_signers.as_ref().is_none_or(Vec::is_empty) && !args.allow_embedded_signers {
        return Err(invalid("Independent expectedSigners are required unless allowEmbeddedSigners is explicitly enabled"));
    }
    let map_input: MjksMapV2Input = serde_json::from_value(args.map)
        .map_err(|error| invalid(format!("Invalid V2 MJKSMAP JSON: {error}")))?;
    let map = MajikSignatureMapV2::from_json(map_input)
        .map_err(|error| invalid(format!("V2 MJKSMAP validation failed: {error}")))?;
    let mut remaining = MAX_BUFFERED_BYTES;
    let mut files = Vec::with_capacity(args.files.len());
    for item in args.files {
        let loaded = load_bounded(&item.input, remaining)?;
        remaining = remaining.saturating_sub(loaded.bytes.len() as u64);
        files.push(BatchVerifyInputV2 {
            path: item.path,
            blob: loaded.bytes,
            mime_type: item.mime_type.or(loaded.mime_type),
        });
    }
    let expected_signers = resolve_v2_signers(client, args.expected_signers.as_deref(), None)?;
    let options = BatchVerifyOptionsV2 {
        expected_signers,
        allow_embedded_signers: args.allow_embedded_signers,
        expected_signer_id: args.expected_signer_id,
        now: parse_now(args.now.as_deref())?,
        require_all_present: args.require_all_present,
        mime_type: args.mime_type,
        force_fallback: args.force_fallback,
    };
    let results = client.verify_files_from_v2_mjksmap(&map, &files, Some(&options))?;
    let mut verified = 0usize;
    let mut invalid_count = 0usize;
    let mut tampered = 0usize;
    let mut not_in_map = 0usize;
    let mut output = Vec::with_capacity(results.len());
    for result in results {
        let status = match result.status {
            majik_signature_client::majik_signature::protocol::v2::FileVerifyStatusV2::Verified => {
                verified += 1;
                "verified"
            }
            majik_signature_client::majik_signature::protocol::v2::FileVerifyStatusV2::Invalid => {
                invalid_count += 1;
                "invalid"
            }
            majik_signature_client::majik_signature::protocol::v2::FileVerifyStatusV2::Tampered => {
                tampered += 1;
                "tampered"
            }
            majik_signature_client::majik_signature::protocol::v2::FileVerifyStatusV2::NotInMap => {
                not_in_map += 1;
                "not_in_map"
            }
        };
        output.push(json!({
            "path": result.path,
            "status": status,
            "verification": result.verification.as_ref().map(file_verification_json).transpose()?,
            "reason": result.reason,
            "relocatedFrom": result.relocated_from,
        }));
    }
    let total = output.len();
    Ok(json!({
        "protocolVersion": 2,
        "map": map.to_json(),
        "results": output,
        "summary": {
            "total": total,
            "verified": verified,
            "invalid": invalid_count,
            "tampered": tampered,
            "notInMap": not_in_map,
            "allValid": !output.is_empty() && verified == output.len(),
        },
    }))
}

pub fn get_contract_info() -> Value {
    json!({
        "apiVersion": "2.3.2",
        "contractVersion": "2.3.2",
        "commandCount": 198,
        "features": [
            "versioned-record-parse-verify",
            "v2-inspection-seal",
            "v2-chain-revision-order",
            "v2-buffered-batch-sign-verify",
            "v2-signroom-session",
            "v2-tsa-sign-verify",
            "v2-detached-mjksmap",
            "v2-detached-tsa-attachment",
            "v2-buffered-session-context",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_info_advertises_the_complete_198_command_surface() {
        let info = get_contract_info();
        assert_eq!(info["apiVersion"], "2.3.2");
        assert_eq!(info["contractVersion"], "2.3.2");
        assert_eq!(info["commandCount"], 198);
        for feature in [
            "versioned-record-parse-verify",
            "v2-inspection-seal",
            "v2-chain-revision-order",
            "v2-buffered-batch-sign-verify",
            "v2-signroom-session",
            "v2-tsa-sign-verify",
            "v2-detached-mjksmap",
            "v2-detached-tsa-attachment",
            "v2-buffered-session-context",
        ] {
            assert!(info["features"]
                .as_array()
                .is_some_and(|features| features.iter().any(|item| item == feature)));
        }
    }

    #[test]
    fn separate_batch_output_rejects_absolute_and_parent_paths() {
        assert!(safe_output_path("/tmp/out", "../outside.pdf").is_err());
        assert!(safe_output_path("/tmp/out", "/tmp/absolute.pdf").is_err());
        assert!(safe_output_path("/tmp/out", "folder/../../outside.pdf").is_err());
    }

    #[test]
    fn separate_batch_output_accepts_normal_relative_paths() {
        let output = safe_output_path("/tmp/out", "contracts/one.signed.pdf").unwrap();
        assert_eq!(
            PathBuf::from(output),
            Path::new("/tmp/out").join("contracts/one.signed.pdf")
        );
    }

    #[test]
    fn hash_algorithm_parser_accepts_only_registered_hash_ids() {
        assert_eq!(
            parse_hash_algorithm(Some("hash:sha-512")).unwrap(),
            Some(HashAlgorithmId::Sha512)
        );
        assert!(parse_hash_algorithm(Some("hash:unknown")).is_err());
        assert_eq!(parse_hash_algorithm(None).unwrap(), None);
    }

    #[test]
    fn verification_time_parser_rejects_invalid_timestamps() {
        assert!(parse_now(Some("not-a-timestamp")).is_err());
        assert!(parse_now(None).unwrap().is_none());
    }
}
