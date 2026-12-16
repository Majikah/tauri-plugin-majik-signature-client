//! Additive IPC adapters for versioned signature-record parsing and verification.
//!
//! These commands deliberately require an explicit expected signer. A record's embedded
//! public keys are not promoted to trusted identity material by parsing.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use jiff::Timestamp;
use majik_signature_client::ipc::input::{deliver, FileInput, LoadLimits, OutputTarget};
use majik_signature_client::majik_signature::core::hash::{
    HashAlgorithmId, MajikHash, MajikHashJSON,
};
use majik_signature_client::majik_signature::protocol::v1::types::MajikSignerPublicKeys;
use majik_signature_client::majik_signature::{
    ExpectedSignerInput, ExpectedSignerV2, MajikSignatureRecordInput, SignatureDigestInput,
};
use majik_signature_client::{SignatureClient, SignatureClientError};
use serde::Deserialize;
use serde_json::{json, Map, Value};

const MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RECORD_TEXT_BYTES: usize = 16 * 1024 * 1024;
const MAX_TRUST_INPUT_BYTES: usize = 1024 * 1024;

type Res<T> = Result<T, SignatureClientError>;

fn invalid(message: impl Into<String>) -> SignatureClientError {
    SignatureClientError::Invalid(message.into())
}

fn as_json<T: serde::Serialize>(value: &T) -> Res<Value> {
    serde_json::to_value(value).map_err(|error| {
        invalid(format!(
            "Unable to serialize versioned signature data: {error}"
        ))
    })
}

fn camelize_key(key: &str) -> String {
    let mut output = String::with_capacity(key.len());
    let mut uppercase_next = false;
    for character in key.chars() {
        if character == '_' {
            uppercase_next = true;
        } else if uppercase_next {
            output.extend(character.to_uppercase());
            uppercase_next = false;
        } else {
            output.push(character);
        }
    }
    output
}

fn camelize_value(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut converted = Map::with_capacity(object.len());
            for (key, value) in object {
                converted.insert(camelize_key(&key), camelize_value(value));
            }
            Value::Object(converted)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(camelize_value).collect()),
        scalar => scalar,
    }
}

fn as_camel_json<T: serde::Serialize>(value: &T) -> Res<Value> {
    Ok(camelize_value(as_json(value)?))
}

fn verification_output_json(
    output: majik_signature_client::majik_signature::VerificationOutput,
) -> Res<Value> {
    use majik_signature_client::majik_signature::VerificationOutput;
    match output {
        VerificationOutput::V1(result) => as_json(&result),
        VerificationOutput::V2(result) => as_json(&result),
    }
}

fn commitment_output_json(
    output: majik_signature_client::majik_signature::CommitmentVerificationOutput,
) -> Res<Value> {
    use majik_signature_client::majik_signature::CommitmentVerificationOutput;
    match output {
        CommitmentVerificationOutput::V1(result) => as_json(&result),
        CommitmentVerificationOutput::V2(result) => as_json(&result),
    }
}

fn digest_output_json(
    output: majik_signature_client::majik_signature::DigestVerificationOutput,
) -> Res<Value> {
    use majik_signature_client::majik_signature::DigestVerificationOutput;
    match output {
        DigestVerificationOutput::V1(result) => as_json(&result),
        // RevisionCommitmentResultV2 is a flattened core wire struct without
        // serde rename_all; normalize its snake_case fields at the IPC boundary.
        DigestVerificationOutput::V2(result) => as_camel_json(&result),
    }
}

fn parsed_record(client: &SignatureClient, record: MajikSignatureRecordInput) -> Res<Value> {
    let protocol_version = client.get_signature_protocol_version(&record);
    let signature = match record {
        MajikSignatureRecordInput::V1(record) => as_json(&record.to_json())?,
        MajikSignatureRecordInput::V2(record) => as_json(&record.to_json())?,
    };
    Ok(json!({
        "protocolVersion": protocol_version,
        "signature": signature,
    }))
}

fn validate_signature_text(value: &str) -> Res<()> {
    if value.trim().is_empty() || value.len() > MAX_RECORD_TEXT_BYTES {
        return Err(invalid("signature must contain between 1 byte and 16 MiB"));
    }
    Ok(())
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpectedSignerV1Dto {
    signer_id: String,
    ed_public_key: String,
    ml_dsa_public_key: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ExpectedSignerDto {
    V2(ExpectedSignerV2),
    V1(ExpectedSignerV1Dto),
}

fn parse_expected_signer(value: Value) -> Res<ExpectedSignerInput> {
    let serialized = serde_json::to_vec(&value)
        .map_err(|error| invalid(format!("Invalid expectedSigner input: {error}")))?;
    if serialized.len() > MAX_TRUST_INPUT_BYTES {
        return Err(invalid("expectedSigner exceeds the 1 MiB input limit"));
    }
    match serde_json::from_value::<ExpectedSignerDto>(value)
        .map_err(|error| invalid(format!("Invalid expectedSigner trust input: {error}")))?
    {
        ExpectedSignerDto::V2(expected) => Ok(ExpectedSignerInput::V2(expected)),
        ExpectedSignerDto::V1(expected) => {
            let ed_public_key = BASE64
                .decode(expected.ed_public_key)
                .map_err(|_| invalid("expectedSigner.edPublicKey must be standard Base64"))?;
            let ml_dsa_public_key = BASE64
                .decode(expected.ml_dsa_public_key)
                .map_err(|_| invalid("expectedSigner.mlDsaPublicKey must be standard Base64"))?;
            Ok(ExpectedSignerInput::V1(MajikSignerPublicKeys {
                signer_id: expected.signer_id,
                ed_public_key,
                ml_dsa_public_key,
            }))
        }
    }
}

fn parse_expected_digest(value: Value) -> Res<SignatureDigestInput> {
    match value {
        Value::String(base64_digest) => Ok(SignatureDigestInput::V1(base64_digest)),
        value @ Value::Object(_) => {
            let json_hash: MajikHashJSON = serde_json::from_value(value)
                .map_err(|error| invalid(format!("Invalid V2 expectedDigest: {error}")))?;
            let hash = MajikHash::from_json(&json_hash)
                .map_err(|error| invalid(format!("Invalid V2 expectedDigest: {error}")))?;
            Ok(SignatureDigestInput::V2(hash))
        }
        _ => Err(invalid(
            "expectedDigest must be a V1 Base64 string or a V2 { alg, hash } object",
        )),
    }
}

/// Parse a raw JSON or canonical Base64 versioned signature record.
pub fn parse_versioned_signature(client: &SignatureClient, input: &str) -> Res<Value> {
    validate_signature_text(input)?;
    parsed_record(client, client.parse_versioned_signature_str(input)?)
}

/// Parse a canonical Base64-serialized versioned signature record.
pub fn deserialize_versioned_signature(client: &SignatureClient, serialized: &str) -> Res<Value> {
    validate_signature_text(serialized)?;
    parsed_record(client, client.deserialize_versioned_signature(serialized)?)
}

/// Parse a bounded CBOR signature record from a path or inline base64 file input.
pub fn parse_versioned_signature_cbor(client: &SignatureClient, input: &FileInput) -> Res<Value> {
    let loaded = input.load_with(LoadLimits {
        max_bytes: MAX_RECORD_BYTES,
        allow_empty: false,
    })?;
    parsed_record(
        client,
        client.parse_versioned_signature_cbor(&loaded.bytes)?,
    )
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyVersionedSignatureArgs {
    pub content: FileInput,
    /// Raw JSON or canonical Base64 serialization of a V1/V2 signature record.
    pub signature: String,
    /// Independently trusted V1 or V2 expected-signer input.
    pub expected_signer: Value,
    #[serde(default)]
    pub now: Option<String>,
}

/// Verify the parsed record against the original content and independent signer material.
pub fn verify_versioned_signature(
    client: &SignatureClient,
    args: VerifyVersionedSignatureArgs,
) -> Res<Value> {
    validate_signature_text(&args.signature)?;
    let content = args.content.load()?;
    validate_signature_text(&args.signature)?;
    let signature = client.parse_versioned_signature_str(&args.signature)?;
    let protocol_version = client.get_signature_protocol_version(&signature);
    let expected_signer = parse_expected_signer(args.expected_signer)?;
    let now = parse_now(args.now.as_deref())?;
    let verification =
        client.verify_versioned_signature(&content.bytes, &signature, &expected_signer, now)?;
    Ok(json!({
        "protocolVersion": protocol_version,
        "verification": verification_output_json(verification)?,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyVersionedCommitmentArgs {
    /// Raw JSON or canonical Base64 serialization of a V1/V2 signature record.
    pub signature: String,
    /// Independently trusted V1 or V2 expected-signer input.
    pub expected_signer: Value,
    #[serde(default)]
    pub now: Option<String>,
}

/// Verify a signed commitment only; this does not verify the original content bytes.
pub fn verify_versioned_commitment(
    client: &SignatureClient,
    args: VerifyVersionedCommitmentArgs,
) -> Res<Value> {
    let signature = client.parse_versioned_signature_str(&args.signature)?;
    let protocol_version = client.get_signature_protocol_version(&signature);
    let expected_signer = parse_expected_signer(args.expected_signer)?;
    let now = parse_now(args.now.as_deref())?;
    let verification = client.verify_versioned_commitment(&signature, &expected_signer, now)?;
    Ok(json!({
        "protocolVersion": protocol_version,
        "verification": commitment_output_json(verification)?,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyVersionedDigestArgs {
    /// Raw JSON or canonical Base64 serialization of a V1/V2 signature record.
    pub signature: String,
    /// Independently established digest in the protocol-specific wire shape.
    pub expected_digest: Value,
    /// Independently trusted V1 or V2 expected-signer input.
    pub expected_signer: Value,
    #[serde(default)]
    pub expected_session_context_hash: Option<String>,
    #[serde(default)]
    pub now: Option<String>,
}

/// Verify an independently established digest against the versioned commitment.
pub fn verify_versioned_digest(
    client: &SignatureClient,
    args: VerifyVersionedDigestArgs,
) -> Res<Value> {
    let signature = client.parse_versioned_signature_str(&args.signature)?;
    let protocol_version = client.get_signature_protocol_version(&signature);
    let expected_digest = parse_expected_digest(args.expected_digest)?;
    let expected_signer = parse_expected_signer(args.expected_signer)?;
    let now = parse_now(args.now.as_deref())?;
    let verification = client.verify_versioned_digest(
        &expected_digest,
        &signature,
        &expected_signer,
        args.expected_session_context_hash.as_deref(),
        now,
    )?;
    Ok(json!({
        "protocolVersion": protocol_version,
        "verification": digest_output_json(verification)?,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectV2FileArgs {
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

/// Return V2 envelope, signer, chain-anchor, status and seal information.
/// Inspection is structural; only the sealIntegrity member is a cryptographic seal check.
pub fn inspect_v2_file(client: &SignatureClient, args: InspectV2FileArgs) -> Res<Value> {
    let loaded = args.input.load()?;
    let mime_type = args.mime_type.as_deref().or(loaded.mime_type.as_deref());
    let file = loaded.bytes.as_slice();
    let envelope = client.get_v2_envelope(file, mime_type, args.force_fallback)?;
    let envelope_info = client
        .get_v2_envelope_info(file, mime_type, args.force_fallback)?
        .as_ref()
        .map(as_camel_json)
        .transpose()?;
    let allowlist = client.get_v2_allowlist(file, mime_type, args.force_fallback)?;
    let signatories = client
        .get_v2_signatories(file, mime_type, args.force_fallback, None)?
        .as_ref()
        .map(as_camel_json)
        .transpose()?;
    let all_signatories = client
        .get_v2_all_signatories(file, mime_type, args.force_fallback)?
        .as_ref()
        .map(as_camel_json)
        .transpose()?;
    let issuer = client
        .get_v2_issuer(file, mime_type, args.force_fallback)?
        .as_ref()
        .map(as_camel_json)
        .transpose()?;
    let chain_anchors = client.get_v2_chain_anchors(file, mime_type, args.force_fallback)?;
    let signatures = client.extract_v2_signatures(file, mime_type, args.force_fallback)?;
    let seal_info = client
        .get_seal_info_v2(file, mime_type, args.force_fallback)?
        .as_ref()
        .map(as_camel_json)
        .transpose()?;
    let seal_integrity = client.verify_seal_v2(file, mime_type, args.force_fallback)?;

    Ok(json!({
        "protocolVersion": 2,
        "envelope": envelope,
        "envelopeInfo": envelope_info,
        "allowlist": allowlist,
        "signatories": signatories,
        "allSignatories": all_signatories,
        "issuer": issuer,
        "chainAnchors": as_camel_json(&chain_anchors)?,
        "signatures": signatures
            .iter()
            .map(|signature| as_camel_json(&signature.to_json()))
            .collect::<Res<Vec<_>>>()?,
        "status": {
            "multiSig": client.is_v2_multi_sig(file, mime_type, args.force_fallback)?,
            "hasSignature": client.has_v2_signature(file, mime_type, args.force_fallback)?,
            "signed": client.is_v2_signed(file, mime_type, args.force_fallback)?,
            "sealed": client.is_sealed_v2(file, mime_type, args.force_fallback)?,
        },
        "sealInfo": seal_info,
        "sealIntegrity": as_camel_json(&seal_integrity)?,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SealV2FileArgs {
    pub input: FileInput,
    pub sealed_by: String,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    #[serde(default)]
    pub hash_algorithm: Option<String>,
    #[serde(default)]
    pub output: Option<OutputTarget>,
}

/// Seal a V2 file and optionally write the sealed bytes to a native output path.
pub fn seal_v2_file(client: &SignatureClient, args: SealV2FileArgs) -> Res<Value> {
    if args.sealed_by.trim().is_empty()
        || args.sealed_by.len() > 256
        || args.sealed_by.chars().any(char::is_control)
    {
        return Err(invalid(
            "sealedBy must contain between 1 and 256 UTF-8 bytes",
        ));
    }
    let loaded = args.input.load()?;
    let mime_type = args.mime_type.as_deref().or(loaded.mime_type.as_deref());
    let hash_algorithm = args
        .hash_algorithm
        .as_deref()
        .map(|value| HashAlgorithmId::parse(value).map_err(|error| invalid(error.to_string())))
        .transpose()?;
    let result = client.seal_v2_file(
        &loaded.bytes,
        &args.sealed_by,
        args.timestamp.as_deref(),
        mime_type,
        args.force_fallback,
        hash_algorithm,
    )?;
    let file = deliver(result.blob, args.output.as_ref())?;
    Ok(json!({
        "file": file,
        "envelope": result.envelope,
        "handler": result.handler,
        "mimeType": result.mime_type,
    }))
}
