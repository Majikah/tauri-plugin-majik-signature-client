//! Additive IPC adapters for versioned signature-record parsing and verification.
//!
//! These commands deliberately require an explicit expected signer. A record's embedded
//! public keys are not promoted to trusted identity material by parsing.

use jiff::Timestamp;
use majik_signature_client::ipc::input::{FileInput, LoadLimits};
use majik_signature_client::majik_signature::{
    ExpectedSignerInput, MajikSignatureRecordInput, SignatureDigestInput,
};
use majik_signature_client::{SignatureClient, SignatureClientError};
use serde::Deserialize;
use serde_json::{json, Value};

const MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;

type Res<T> = Result<T, SignatureClientError>;

fn invalid(message: impl Into<String>) -> SignatureClientError {
    SignatureClientError::Invalid(message.into())
}

fn as_json<T: serde::Serialize>(value: &T) -> Res<Value> {
    serde_json::to_value(value).map_err(|error| invalid(format!("Unable to serialize versioned signature data: {error}")))
}

fn parsed_record(client: &SignatureClient, record: MajikSignatureRecordInput) -> Res<Value> {
    let protocol_version = client.get_signature_protocol_version(&record);
    Ok(json!({
        "protocolVersion": protocol_version,
        "signature": as_json(&record)?,
    }))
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

fn parse_expected_signer(value: Value) -> Res<ExpectedSignerInput> {
    serde_json::from_value(value)
        .map_err(|error| invalid(format!("Invalid expectedSigner trust input: {error}")))
}

/// Parse a raw JSON or canonical Base64 versioned signature record.
pub fn parse_versioned_signature(client: &SignatureClient, input: &str) -> Res<Value> {
    parsed_record(client, client.parse_versioned_signature_str(input)?)
}

/// Parse a canonical Base64-serialized versioned signature record.
pub fn deserialize_versioned_signature(client: &SignatureClient, serialized: &str) -> Res<Value> {
    parsed_record(client, client.deserialize_versioned_signature(serialized)?)
}

/// Parse a bounded CBOR signature record from a path or inline base64 file input.
pub fn parse_versioned_signature_cbor(client: &SignatureClient, input: &FileInput) -> Res<Value> {
    let loaded = input.load_with(LoadLimits {
        max_bytes: MAX_RECORD_BYTES,
        allow_empty: false,
    })?;
    parsed_record(client, client.parse_versioned_signature_cbor(&loaded.bytes)?)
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
    let content = args.content.load()?;
    let signature = client.parse_versioned_signature_str(&args.signature)?;
    let protocol_version = client.get_signature_protocol_version(&signature);
    let expected_signer = parse_expected_signer(args.expected_signer)?;
    let now = parse_now(args.now.as_deref())?;
    let verification = client.verify_versioned_signature(
        &content.bytes,
        &signature,
        &expected_signer,
        now,
    )?;
    Ok(json!({
        "protocolVersion": protocol_version,
        "verification": as_json(&verification)?,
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
        "verification": as_json(&verification)?,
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
    let expected_digest: SignatureDigestInput = serde_json::from_value(args.expected_digest)
        .map_err(|error| invalid(format!("Invalid expectedDigest input: {error}")))?;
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
        "verification": as_json(&verification)?,
    }))
}
