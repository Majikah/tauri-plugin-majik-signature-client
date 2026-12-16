//! Additional buffered V2 file workflows backed by the Rust client's versioned API.

use jiff::Timestamp;
use majik_signature_client::ipc::input::{deliver, FileInput, LoadLimits, OutputTarget};
use majik_signature_client::majik_signature::protocol::v2::embed::{
    EnvelopeInputV2, VerifyFileOrderV2Options, VerifyFileRevisionsV2Options, VerifyFileV2Options,
};
use majik_signature_client::majik_signature::protocol::v2::types::{
    ChainAnchorV2, ExpectedSignerV2, MultiSigEnvelopeV2JSON,
};
use majik_signature_client::{SignatureClient, SignatureClientError};
use serde::Deserialize;
use serde_json::{json, Map, Value};

const MAX_REVISION_FILES: usize = 1_000;
const MAX_TOTAL_REVISION_BYTES: u64 = 1024 * 1024 * 1024;

type Res<T> = Result<T, SignatureClientError>;

fn invalid(message: impl Into<String>) -> SignatureClientError {
    SignatureClientError::Invalid(message.into())
}

fn as_json<T: serde::Serialize>(value: &T) -> Res<Value> {
    serde_json::to_value(value)
        .map_err(|error| invalid(format!("Unable to serialize V2 workflow result: {error}")))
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

fn parse_now(value: Option<&str>) -> Res<Option<Timestamp>> {
    value
        .map(|value| {
            value
                .parse::<Timestamp>()
                .map_err(|error| invalid(format!("Invalid verification timestamp: {error}")))
        })
        .transpose()
}

fn load_revisions(inputs: &[FileInput]) -> Res<Vec<Vec<u8>>> {
    if inputs.len() > MAX_REVISION_FILES {
        return Err(invalid(format!(
            "A V2 revision set accepts at most {MAX_REVISION_FILES} archived files"
        )));
    }
    let mut remaining = MAX_TOTAL_REVISION_BYTES;
    let mut result = Vec::with_capacity(inputs.len());
    for input in inputs {
        let loaded = input.load_with(LoadLimits {
            max_bytes: remaining,
            allow_empty: false,
        })?;
        remaining = remaining.saturating_sub(loaded.bytes.len() as u64);
        result.push(loaded.bytes);
    }
    Ok(result)
}

fn verification_options(
    expected_signers: Vec<ExpectedSignerV2>,
    allow_embedded_signers: bool,
    now: Option<String>,
    mime_type: Option<String>,
    force_fallback: bool,
) -> Res<VerifyFileV2Options> {
    if expected_signers.len() > 10_000 {
        return Err(invalid("expectedSigners cannot exceed 10000 entries"));
    }
    if expected_signers.is_empty() && !allow_embedded_signers {
        return Err(invalid(
            "Supply independently trusted expectedSigners or explicitly set allowEmbeddedSigners",
        ));
    }
    Ok(VerifyFileV2Options {
        expected_signers: (!expected_signers.is_empty()).then_some(expected_signers),
        allow_embedded_signers,
        now: parse_now(now.as_deref())?,
        mime_type,
        force_fallback,
    })
}

fn envelope_input(input: &FileInput) -> Res<EnvelopeInputV2> {
    let loaded = input.load_with(LoadLimits {
        max_bytes: 64 * 1024 * 1024,
        allow_empty: false,
    })?;
    if let Ok(envelope) = serde_json::from_slice::<MultiSigEnvelopeV2JSON>(&loaded.bytes) {
        return Ok(EnvelopeInputV2::Json(Box::new(envelope)));
    }
    Ok(EnvelopeInputV2::Mjksig(loaded.bytes))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanAnchorV2FileArgs {
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn can_anchor_v2_file(client: &SignatureClient, args: CanAnchorV2FileArgs) -> Res<Value> {
    let loaded = args.input.load()?;
    as_camel_json(&client.can_anchor_v2_file(
        &loaded.bytes,
        args.mime_type.as_deref().or(loaded.mime_type.as_deref()),
        args.force_fallback,
    )?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterV2ChainAnchorArgs {
    pub input: FileInput,
    pub anchor: ChainAnchorV2,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    #[serde(default)]
    pub output: Option<OutputTarget>,
}

pub fn register_v2_chain_anchor(
    client: &SignatureClient,
    args: RegisterV2ChainAnchorArgs,
) -> Res<Value> {
    let loaded = args.input.load()?;
    let (blob, handler, mime_type) = client.register_v2_chain_anchor(
        &loaded.bytes,
        args.anchor,
        args.mime_type.as_deref().or(loaded.mime_type.as_deref()),
        args.force_fallback,
    )?;
    Ok(json!({
        "file": deliver(blob, args.output.as_ref())?,
        "handler": handler,
        "mimeType": mime_type,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StripV2SignatureArgs {
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
    #[serde(default)]
    pub output: Option<OutputTarget>,
}

pub fn strip_v2_signature(client: &SignatureClient, args: StripV2SignatureArgs) -> Res<Value> {
    let loaded = args.input.load()?;
    let bytes = client.strip_v2_signature(
        &loaded.bytes,
        args.mime_type.as_deref().or(loaded.mime_type.as_deref()),
        args.force_fallback,
    )?;
    as_json(&deliver(bytes, args.output.as_ref())?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractV2SignaturesArgs {
    pub input: FileInput,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn extract_v2_signatures(
    client: &SignatureClient,
    args: ExtractV2SignaturesArgs,
) -> Res<Value> {
    let loaded = args.input.load()?;
    let signatures = client.extract_v2_signatures(
        &loaded.bytes,
        args.mime_type.as_deref().or(loaded.mime_type.as_deref()),
        args.force_fallback,
    )?;
    let records = signatures
        .iter()
        .map(|record| as_json(&record.to_json()))
        .collect::<Res<Vec<_>>>()?;
    Ok(Value::Array(records))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2FileChainArgs {
    pub input: FileInput,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_file_chain(client: &SignatureClient, args: VerifyV2FileChainArgs) -> Res<Value> {
    let loaded = args.input.load()?;
    let options = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(loaded.mime_type.clone()),
        args.force_fallback,
    )?;
    as_camel_json(&client.verify_v2_file_chain(&loaded.bytes, Some(&options))?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2DetachedChainArgs {
    pub input: FileInput,
    pub envelope: FileInput,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_detached_chain(
    client: &SignatureClient,
    args: VerifyV2DetachedChainArgs,
) -> Res<Value> {
    let loaded = args.input.load()?;
    let envelope = envelope_input(&args.envelope)?;
    let options = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(loaded.mime_type.clone()),
        args.force_fallback,
    )?;
    as_camel_json(&client.verify_v2_detached_chain(&loaded.bytes, &envelope, Some(&options))?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2FileRevisionsArgs {
    pub final_file: FileInput,
    #[serde(default)]
    pub revisions: Vec<FileInput>,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_file_revisions(
    client: &SignatureClient,
    args: VerifyV2FileRevisionsArgs,
) -> Res<Value> {
    let final_file = args.final_file.load()?;
    let revisions = load_revisions(&args.revisions)?;
    let revision_refs = revisions.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let verification = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(final_file.mime_type.clone()),
        args.force_fallback,
    )?;
    let options = VerifyFileRevisionsV2Options { verification };
    as_camel_json(&client.verify_v2_file_revisions(
        &final_file.bytes,
        &revision_refs,
        Some(&options),
    )?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2DetachedRevisionsArgs {
    pub final_file: FileInput,
    pub envelope: FileInput,
    #[serde(default)]
    pub revisions: Vec<FileInput>,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_detached_revisions(
    client: &SignatureClient,
    args: VerifyV2DetachedRevisionsArgs,
) -> Res<Value> {
    let final_file = args.final_file.load()?;
    let envelope = envelope_input(&args.envelope)?;
    let revisions = load_revisions(&args.revisions)?;
    let revision_refs = revisions.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let verification = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(final_file.mime_type.clone()),
        args.force_fallback,
    )?;
    let options = VerifyFileRevisionsV2Options { verification };
    as_camel_json(&client.verify_v2_detached_revisions(
        &final_file.bytes,
        &revision_refs,
        &envelope,
        Some(&options),
    )?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2FileOrderArgs {
    pub input: FileInput,
    pub expected_order: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub strict: bool,
    #[serde(default)]
    pub trusted_tsa_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_file_order(client: &SignatureClient, args: VerifyV2FileOrderArgs) -> Res<Value> {
    let loaded = args.input.load()?;
    let verification = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(loaded.mime_type.clone()),
        args.force_fallback,
    )?;
    let options = VerifyFileOrderV2Options {
        verification,
        strict: args.strict,
        trusted_tsa_signers: (!args.trusted_tsa_signers.is_empty())
            .then_some(args.trusted_tsa_signers),
    };
    as_camel_json(&client.verify_v2_file_order(
        &loaded.bytes,
        &args.expected_order,
        Some(&options),
    )?)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyV2DetachedOrderArgs {
    pub input: FileInput,
    pub envelope: FileInput,
    pub expected_order: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub expected_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub allow_embedded_signers: bool,
    #[serde(default)]
    pub strict: bool,
    #[serde(default)]
    pub trusted_tsa_signers: Vec<ExpectedSignerV2>,
    #[serde(default)]
    pub now: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    #[serde(default)]
    pub force_fallback: bool,
}

pub fn verify_v2_detached_order(
    client: &SignatureClient,
    args: VerifyV2DetachedOrderArgs,
) -> Res<Value> {
    let loaded = args.input.load()?;
    let envelope = envelope_input(&args.envelope)?;
    let verification = verification_options(
        args.expected_signers,
        args.allow_embedded_signers,
        args.now,
        args.mime_type.or(loaded.mime_type.clone()),
        args.force_fallback,
    )?;
    let options = VerifyFileOrderV2Options {
        verification,
        strict: args.strict,
        trusted_tsa_signers: (!args.trusted_tsa_signers.is_empty())
            .then_some(args.trusted_tsa_signers),
    };
    as_camel_json(&client.verify_v2_detached_order(
        &loaded.bytes,
        &envelope,
        &args.expected_order,
        Some(&options),
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camelize_response_keys_recursively_normalizes_nested_objects() {
        let input = json!({
            "chain_valid": true,
            "history": [
                {
                    "commitment_only": true,
                    "revision_version": 3,
                    "content_hash": { "alg": "hash:sha-512", "hash": "abcd" }
                }
            ],
            "version_chain_integrity": {
                "valid": false,
                "failure_reason": "test"
            }
        });

        assert_eq!(
            camelize_value(input),
            json!({
                "chainValid": true,
                "history": [
                    {
                        "commitmentOnly": true,
                        "revisionVersion": 3,
                        "contentHash": { "alg": "hash:sha-512", "hash": "abcd" }
                    }
                ],
                "versionChainIntegrity": {
                    "valid": false,
                    "failureReason": "test"
                }
            })
        );
    }
}
