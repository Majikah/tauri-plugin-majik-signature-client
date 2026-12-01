use anyhow::{anyhow, bail, Context, Result};
use chrono::Utc;
use clap::Parser;
use majik_signature_client::SharedConnection;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use sysinfo::{get_current_pid, Gpus, ProcessesToUpdate, System};
use tauri::ipc::{CallbackFn, CapabilityBuilder, InvokeBody};
use tauri::test::{get_ipc_response, MockRuntime, INVOKE_KEY};
use tauri::{Listener, Manager, WebviewWindowBuilder};

const PLUGIN_NAME: &str = "majik-signature-client";
const PROGRESS_CHANNEL: &str = "majik-signature-client:stream-progress";
const MIN_CHUNK_SIZE: usize = 64 * 1024;
const MAX_CHUNK_SIZE: usize = 64 * 1024 * 1024;
const DEFAULT_CHUNKS: &str = "65536,262144,1048576,4194304,16777216,67108864";
const TEST_MNEMONIC: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const TEST_PASSPHRASE: &str = "benchmark-only-passphrase";

#[derive(Debug, Parser)]
#[command(
    name = "plugin-benchmark",
    about = "Tauri plugin native streaming benchmark"
)]
struct Args {
    #[arg(long = "input", value_name = "NAME=PATH")]
    inputs: Vec<String>,
    #[arg(long = "format", value_name = "NAME=FORMAT")]
    formats: Vec<String>,
    #[arg(long, default_value = DEFAULT_CHUNKS)]
    chunks: String,
    #[arg(long, default_value_t = 1)]
    repeat: usize,
    #[arg(
        long,
        default_value = "system-profile,recommended-config,sign-embedded,sign-detached,verify-embedded,verify-detached"
    )]
    operations: String,
    #[arg(long, default_value = "benchmark/results/plugin-benchmark.json")]
    output: PathBuf,
    #[arg(long, default_value = "benchmark/results/artifacts")]
    output_dir: PathBuf,
    #[arg(long)]
    keep_artifacts: bool,
}

#[derive(Debug, Clone)]
struct InputSpec {
    name: String,
    path: PathBuf,
    configured_format: Option<String>,
    mime_type: Option<String>,
    size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
struct InputRecord {
    name: String,
    source_path: String,
    file_name: String,
    size_bytes: u64,
    configured_format: Option<String>,
    detected_extension: Option<String>,
    mime_type_used: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
struct ResourceSummary {
    sample_count: usize,
    initial_rss_bytes: Option<u64>,
    peak_rss_bytes: Option<u64>,
    average_rss_bytes: Option<f64>,
    peak_cpu_percent: Option<f64>,
    average_cpu_percent: Option<f64>,
    sample_interval_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
struct ProgressSummary {
    event_count: usize,
    max_attempt: usize,
    adaptive_fallback_count: usize,
    effective_chunk_sizes: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
struct BenchmarkResult {
    input_name: Option<String>,
    operation: String,
    operation_id: String,
    repetition: usize,
    requested_chunk_size_bytes: Option<usize>,
    input_size_bytes: Option<u64>,
    auxiliary_input_size_bytes: Option<u64>,
    output_size_bytes: Option<u64>,
    output_path: Option<String>,
    elapsed_ms: f64,
    throughput_mib_per_second: Option<f64>,
    success: bool,
    error: Option<String>,
    progress: ProgressSummary,
    resources: ResourceSummary,
}

#[derive(Debug, Serialize)]
struct RunDocument {
    schema_version: u32,
    benchmark: &'static str,
    plugin_version: &'static str,
    client_version: &'static str,
    created_at_utc: String,
    settings: Value,
    system_profile: Value,
    recommended_streaming_config: Value,
    inputs: Vec<InputRecord>,
    results: Vec<BenchmarkResult>,
    notes: Vec<String>,
}

#[derive(Debug, Clone)]
struct ProgressSample {
    operation_id: String,
    attempt: usize,
    effective_chunk_size: usize,
    adaptive_fallback: bool,
}

#[derive(Clone, Default)]
struct ProgressCapture {
    samples: Arc<Mutex<Vec<ProgressSample>>>,
}

impl ProgressCapture {
    fn record(&self, payload: &str) {
        let Ok(value) = serde_json::from_str::<Value>(payload) else {
            return;
        };
        if value.get("type").and_then(Value::as_str) != Some("stream-progress") {
            return;
        }
        let Some(body) = value.get("payload") else {
            return;
        };
        let Some(operation_id) = body.get("operationId").and_then(Value::as_str) else {
            return;
        };
        let sample = ProgressSample {
            operation_id: operation_id.to_owned(),
            attempt: body.get("attempt").and_then(Value::as_u64).unwrap_or(1) as usize,
            effective_chunk_size: body
                .get("effectiveChunkSize")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize,
            adaptive_fallback: body
                .get("adaptiveFallback")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        if let Ok(mut values) = self.samples.lock() {
            values.push(sample);
        }
    }

    fn summary(&self, operation_id: &str) -> ProgressSummary {
        let Ok(values) = self.samples.lock() else {
            return ProgressSummary::default();
        };
        let matched: Vec<_> = values
            .iter()
            .filter(|value| value.operation_id == operation_id)
            .collect();
        let mut sizes: Vec<usize> = matched
            .iter()
            .map(|value| value.effective_chunk_size)
            .filter(|size| *size > 0)
            .collect();
        sizes.sort_unstable();
        sizes.dedup();
        ProgressSummary {
            event_count: matched.len(),
            max_attempt: matched.iter().map(|value| value.attempt).max().unwrap_or(0),
            adaptive_fallback_count: matched
                .iter()
                .filter(|value| value.adaptive_fallback)
                .count(),
            effective_chunk_sizes: sizes,
        }
    }
}

struct ResourceSampler {
    stop: Arc<AtomicBool>,
    values: Arc<Mutex<Vec<(u64, f64)>>>,
    worker: Option<JoinHandle<()>>,
}

impl ResourceSampler {
    fn start() -> Option<Self> {
        let pid = get_current_pid().ok()?;
        let stop = Arc::new(AtomicBool::new(false));
        let values = Arc::new(Mutex::new(Vec::new()));
        let worker_stop = Arc::clone(&stop);
        let worker_values = Arc::clone(&values);
        let worker = thread::Builder::new()
            .name("plugin-benchmark-resource-sampler".into())
            .spawn(move || {
                let Ok(mut system) = System::new() else {
                    return;
                };
                loop {
                    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                    if let Some(process) = system.process(pid) {
                        if let Ok(mut samples) = worker_values.lock() {
                            samples.push((process.memory(), f64::from(process.cpu_usage())));
                        }
                    }
                    if worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            })
            .ok()?;
        Some(Self {
            stop,
            values,
            worker: Some(worker),
        })
    }

    fn finish(mut self) -> ResourceSummary {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let values = self
            .values
            .lock()
            .map(|items| items.clone())
            .unwrap_or_default();
        if values.is_empty() {
            return ResourceSummary {
                sample_interval_ms: 100,
                ..ResourceSummary::default()
            };
        }
        let rss: Vec<u64> = values.iter().map(|item| item.0).collect();
        let cpu: Vec<f64> = values.iter().map(|item| item.1).collect();
        ResourceSummary {
            sample_count: values.len(),
            initial_rss_bytes: rss.first().copied(),
            peak_rss_bytes: rss.iter().copied().max(),
            average_rss_bytes: Some(
                rss.iter().map(|value| *value as f64).sum::<f64>() / rss.len() as f64,
            ),
            peak_cpu_percent: cpu.iter().copied().reduce(f64::max),
            average_cpu_percent: Some(cpu.iter().sum::<f64>() / cpu.len() as f64),
            sample_interval_ms: 100,
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let inputs = parse_inputs(&args.inputs, &args.formats)?;
    let chunks = parse_chunks(&args.chunks)?;
    let operations = parse_operations(&args.operations)?;
    validate_workload(&inputs, &operations, args.repeat)?;

    fs::create_dir_all(&args.output_dir)?;
    if let Some(parent) = args.output.parent() {
        fs::create_dir_all(parent)?;
    }

    let connection = Arc::new(Mutex::new(Connection::open_in_memory()?));
    let shared_connection: SharedConnection = connection;
    let app = tauri::test::mock_builder()
        .plugin(tauri_plugin_majik_signature_client::init(shared_connection))
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .context("building Tauri MockRuntime app")?;

    // MockRuntime does not load the host application's capability files.
    // Grant only the commands exercised by this benchmark, and only to its
    // synthetic "benchmark" window. This keeps the real plugin ACL enforced.
    app.handle()
        .add_capability(
            CapabilityBuilder::new("majik-signature-plugin-benchmark")
                .window("benchmark")
                .permission("majik-signature-client:allow-open-session")
                .permission("majik-signature-client:allow-create-account")
                .permission("majik-signature-client:allow-get-system-profile")
                .permission("majik-signature-client:allow-get-recommended-streaming-config")
                .permission("majik-signature-client:allow-sign-file-embedded-stream")
                .permission("majik-signature-client:allow-sign-file-detached-stream")
                .permission("majik-signature-client:allow-verify-file-embedded-stream")
                .permission("majik-signature-client:allow-verify-file-detached-stream"),
        )
        .context("registering benchmark-only plugin ACL capability")?;

    let progress = ProgressCapture::default();
    let capture = progress.clone();
    let listener_id = app.handle().listen(PROGRESS_CHANNEL, move |event| {
        capture.record(event.payload());
    });
    let webview = WebviewWindowBuilder::new(&app, "benchmark", Default::default())
        .build()
        .context("creating MockRuntime webview")?;

    // Session hydration and account creation are setup, not timed workload.
    invoke(&webview, "open_session", json!({}))?;
    let created = invoke(
        &webview,
        "create_account",
        json!({"args":{
            "mnemonic":TEST_MNEMONIC,
            "passphrase":TEST_PASSPHRASE,
            "label":"Benchmark-only ephemeral account"
        }}),
    )?;
    let account_id = created
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("create_account response omitted id: {created}"))?
        .to_owned();

    let plugin_profile = invoke(&webview, "get_system_profile", json!({}))?;
    let recommendation = invoke(&webview, "get_recommended_streaming_config", json!({}))?;
    let system_profile = capture_hardware_profile(plugin_profile);
    let created_at = Utc::now();
    let run_tag = created_at.format("%Y%m%dT%H%M%SZ").to_string();
    let mut results = Vec::new();

    for operation in ["system-profile", "recommended-config"] {
        if !operations.contains(operation) {
            continue;
        }
        for repetition in 1..=args.repeat {
            let command = if operation == "system-profile" {
                "get_system_profile"
            } else {
                "get_recommended_streaming_config"
            };
            let operation_id = format!("bench-system-{repetition}");
            results.push(measure(
                &webview,
                &progress,
                command,
                json!({}),
                operation,
                &operation_id,
                None,
                None,
                None,
                None,
                None,
                repetition,
            ));
        }
    }

    for input in &inputs {
        for chunk_size in &chunks {
            for repetition in 1..=args.repeat {
                let suffix = format!("{run_tag}-c{chunk_size}-r{repetition}");
                let embedded_output = output_path(&args.output_dir, input, &suffix, false);
                let detached_output = output_path(&args.output_dir, input, &suffix, true);

                if operations.contains("sign-embedded") {
                    let operation_id = format!("bench-{}", results.len() + 1);
                    let body = sign_body(&operation_id, input, &embedded_output, *chunk_size);
                    results.push(measure(
                        &webview,
                        &progress,
                        "sign_file_embedded_stream",
                        body,
                        "sign-embedded",
                        &operation_id,
                        Some(input.name.clone()),
                        Some(*chunk_size),
                        Some(input.size_bytes),
                        None,
                        Some(embedded_output.clone()),
                        repetition,
                    ));
                }

                if operations.contains("sign-detached") {
                    let operation_id = format!("bench-{}", results.len() + 1);
                    let body = sign_body(&operation_id, input, &detached_output, *chunk_size);
                    results.push(measure(
                        &webview,
                        &progress,
                        "sign_file_detached_stream",
                        body,
                        "sign-detached",
                        &operation_id,
                        Some(input.name.clone()),
                        Some(*chunk_size),
                        Some(input.size_bytes),
                        None,
                        Some(detached_output.clone()),
                        repetition,
                    ));
                }

                if operations.contains("verify-embedded") {
                    if let Ok(metadata) = fs::metadata(&embedded_output) {
                        let operation_id = format!("bench-{}", results.len() + 1);
                        let body = verify_body(
                            &operation_id,
                            &embedded_output,
                            &account_id,
                            *chunk_size,
                            None,
                        );
                        results.push(measure(
                            &webview,
                            &progress,
                            "verify_file_embedded_stream",
                            body,
                            "verify-embedded",
                            &operation_id,
                            Some(input.name.clone()),
                            Some(*chunk_size),
                            Some(metadata.len()),
                            None,
                            None,
                            repetition,
                        ));
                    } else {
                        results.push(skipped(
                            &input.name,
                            "verify-embedded",
                            *chunk_size,
                            repetition,
                            "Embedded output unavailable; include sign-embedded in --operations.",
                        ));
                    }
                }

                if operations.contains("verify-detached") {
                    if let Ok(metadata) = fs::metadata(&detached_output) {
                        let operation_id = format!("bench-{}", results.len() + 1);
                        let body = verify_body(
                            &operation_id,
                            &input.path,
                            &account_id,
                            *chunk_size,
                            Some(&detached_output),
                        );
                        results.push(measure(
                            &webview,
                            &progress,
                            "verify_file_detached_stream",
                            body,
                            "verify-detached",
                            &operation_id,
                            Some(input.name.clone()),
                            Some(*chunk_size),
                            Some(input.size_bytes),
                            Some(metadata.len()),
                            None,
                            repetition,
                        ));
                    } else {
                        results.push(skipped(
                            &input.name,
                            "verify-detached",
                            *chunk_size,
                            repetition,
                            "Detached output unavailable; include sign-detached in --operations.",
                        ));
                    }
                }

                if !args.keep_artifacts {
                    let _ = fs::remove_file(embedded_output);
                    let _ = fs::remove_file(detached_output);
                }
            }
        }
    }

    app.handle().unlisten(listener_id);
    let document = RunDocument {
        schema_version: 1,
        benchmark: "tauri-plugin-majik-signature-client",
        plugin_version: "1.6.0",
        client_version: "1.6.0",
        created_at_utc: created_at.to_rfc3339(),
        settings: json!({
            "repeat":args.repeat,
            "chunkSizesBytes":chunks,
            "operations":operations,
            "runtime":"tauri-mock-runtime",
            "keepArtifacts":args.keep_artifacts
        }),
        system_profile,
        recommended_streaming_config: recommendation,
        inputs: inputs.iter().map(input_record).collect(),
        results,
        notes: vec![
            "Commands run through Tauri MockRuntime and actual plugin command handlers; this is not a production webview renderer or operating-system IPC benchmark.".into(),
            "File measurements include plugin validation, system-resource probing, blocking-pool scheduling, shared client mutex acquisition, native file I/O, progress events, and result serialization.".into(),
            "An ephemeral signing identity is created in an in-memory SQLite database. Session hydration and account creation are excluded from measured intervals.".into(),
            "The OS filesystem cache is not flushed. Repetitions can become warm-cache measurements.".into(),
            "RSS and CPU are sampled every 100 ms; very short operations may complete before transient peaks are sampled.".into(),
            "Only native-path streaming commands are measured. Legacy FileInput commands materialize file bytes in memory and are not part of this large-file suite.".into(),
            "GPU inventory is informational; this signing and verification workload does not claim GPU acceleration.".into(),
        ],
    };
    fs::write(&args.output, serde_json::to_vec_pretty(&document)?)
        .with_context(|| format!("writing results to {}", args.output.display()))?;

    let failed = document
        .results
        .iter()
        .filter(|result| !result.success)
        .count();
    println!(
        "Benchmark completed: {} succeeded, {} failed or skipped. Results: {}",
        document.results.len().saturating_sub(failed),
        failed,
        args.output.display()
    );
    Ok(())
}

fn invoke(
    webview: &tauri::WebviewWindow<MockRuntime>,
    command: &str,
    body: Value,
) -> Result<Value> {
    let origin = if cfg!(any(target_os = "windows", target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    let request = tauri::webview::InvokeRequest {
        cmd: format!("plugin:{PLUGIN_NAME}|{command}"),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: origin.parse()?,
        body: InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    let response = get_ipc_response(webview, request)
        .map_err(|error| anyhow!("Tauri command {command} failed: {error}"))?;
    response
        .deserialize::<Value>()
        .context("decoding Tauri response")
}

#[allow(clippy::too_many_arguments)]
fn measure(
    webview: &tauri::WebviewWindow<MockRuntime>,
    progress: &ProgressCapture,
    command: &str,
    body: Value,
    operation: &str,
    operation_id: &str,
    input_name: Option<String>,
    chunk_size: Option<usize>,
    input_bytes: Option<u64>,
    auxiliary_bytes: Option<u64>,
    output_path: Option<PathBuf>,
    repetition: usize,
) -> BenchmarkResult {
    let sampler = ResourceSampler::start();
    let start = Instant::now();
    let response = invoke(webview, command, body);
    let elapsed = start.elapsed();
    let resources = sampler.map(ResourceSampler::finish).unwrap_or_default();
    let output_bytes = output_path
        .as_ref()
        .and_then(|path| fs::metadata(path).ok().map(|metadata| metadata.len()));
    let success = response.is_ok() && output_path.as_ref().is_none_or(|_| output_bytes.is_some());
    let error = match response {
        Ok(_) if !success => {
            Some("Command returned but expected output file was not found.".to_owned())
        }
        Ok(_) => None,
        Err(error) => Some(format!("{error:#}")),
    };
    let throughput = input_bytes.and_then(|bytes| {
        let seconds = elapsed.as_secs_f64();
        (seconds > 0.0).then_some(bytes as f64 / 1_048_576.0 / seconds)
    });
    BenchmarkResult {
        input_name,
        operation: operation.to_owned(),
        operation_id: operation_id.to_owned(),
        repetition,
        requested_chunk_size_bytes: chunk_size,
        input_size_bytes: input_bytes,
        auxiliary_input_size_bytes: auxiliary_bytes,
        output_size_bytes: output_bytes,
        output_path: output_path.map(|path| path.to_string_lossy().into_owned()),
        elapsed_ms: elapsed.as_secs_f64() * 1000.0,
        throughput_mib_per_second: throughput,
        success,
        error,
        progress: progress.summary(operation_id),
        resources,
    }
}

fn skipped(
    name: &str,
    operation: &str,
    chunk_size: usize,
    repetition: usize,
    reason: &str,
) -> BenchmarkResult {
    BenchmarkResult {
        input_name: Some(name.to_owned()),
        operation: operation.to_owned(),
        operation_id: String::new(),
        repetition,
        requested_chunk_size_bytes: Some(chunk_size),
        input_size_bytes: None,
        auxiliary_input_size_bytes: None,
        output_size_bytes: None,
        output_path: None,
        elapsed_ms: 0.0,
        throughput_mib_per_second: None,
        success: false,
        error: Some(format!("Skipped: {reason}")),
        progress: ProgressSummary::default(),
        resources: ResourceSummary::default(),
    }
}

fn sign_body(operation_id: &str, input: &InputSpec, output: &Path, chunk_size: usize) -> Value {
    let mut options = serde_json::Map::new();
    if let Some(mime) = &input.mime_type {
        options.insert("mimeType".into(), Value::String(mime.clone()));
    }
    json!({"args":{
        "operationId":operation_id,
        "inputPath":input.path,
        "outputPath":output,
        "options":Value::Object(options),
        "streaming":{"chunkSize":chunk_size},
        "overwrite":true
    }})
}

fn verify_body(
    operation_id: &str,
    input: &Path,
    account_id: &str,
    chunk_size: usize,
    sidecar: Option<&Path>,
) -> Value {
    let mut args = json!({
        "operationId":operation_id,
        "inputPath":input,
        "target":{"accountId":account_id},
        "streaming":{"chunkSize":chunk_size}
    });
    if let Some(sidecar) = sidecar {
        args["envelopePath"] = json!(sidecar);
    }
    json!({"args":args})
}

fn output_path(directory: &Path, input: &InputSpec, suffix: &str, detached: bool) -> PathBuf {
    let label: String = input
        .name
        .chars()
        .take(40)
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect();
    let file_stem = input
        .path
        .file_stem()
        .and_then(|item| item.to_str())
        .unwrap_or("benchmark-input");
    let stem = format!("{label}-{file_stem}");
    if detached {
        directory.join(format!("{stem}.{suffix}.mjksig"))
    } else {
        let extension = input
            .path
            .extension()
            .and_then(|item| item.to_str())
            .map(|item| format!(".{item}"))
            .unwrap_or_default();
        directory.join(format!("{stem}.{suffix}.signed{extension}"))
    }
}

fn parse_inputs(raw: &[String], raw_formats: &[String]) -> Result<Vec<InputSpec>> {
    let formats = parse_named(raw_formats, "format")?;
    let mut seen = HashSet::new();
    let mut inputs = Vec::new();
    for entry in raw {
        let (name, raw_path) = split_named(entry, "input")?;
        if !seen.insert(name.clone()) {
            bail!("duplicate input name: {name}");
        }
        let source = PathBuf::from(raw_path);
        if !source.is_file() {
            bail!("input {name} is not a readable file: {}", source.display());
        }
        let path = source.canonicalize()?;
        let size_bytes = fs::metadata(&path)?.len();
        let configured_format = formats.get(&name).cloned();
        let effective_format = configured_format
            .as_deref()
            .or_else(|| path.extension().and_then(|value| value.to_str()));
        let mime_type = effective_format.and_then(mime_from_format);
        inputs.push(InputSpec {
            name,
            path,
            configured_format,
            mime_type,
            size_bytes,
        });
    }
    for name in formats.keys() {
        if !seen.contains(name) {
            bail!("format override names unknown input: {name}");
        }
    }
    Ok(inputs)
}

fn parse_named(values: &[String], label: &str) -> Result<HashMap<String, String>> {
    let mut result = HashMap::new();
    for value in values {
        let (name, item) = split_named(value, label)?;
        if result.insert(name.clone(), item).is_some() {
            bail!("duplicate {label} for input {name}");
        }
    }
    Ok(result)
}

fn split_named(value: &str, label: &str) -> Result<(String, String)> {
    let (name, item) = value
        .split_once('=')
        .ok_or_else(|| anyhow!("{label} must use NAME=VALUE syntax: {value}"))?;
    let name = name.trim();
    let item = item.trim();
    if name.is_empty() || item.is_empty() {
        bail!("{label} name and value must not be empty");
    }
    Ok((name.to_owned(), item.to_owned()))
}

fn parse_chunks(value: &str) -> Result<Vec<usize>> {
    let mut chunks = Vec::new();
    for raw in value.split(',') {
        let size = raw
            .trim()
            .parse::<usize>()
            .with_context(|| format!("invalid chunk size: {raw}"))?;
        if !(MIN_CHUNK_SIZE..=MAX_CHUNK_SIZE).contains(&size) {
            bail!("chunk sizes must be between 64 KiB and 64 MiB");
        }
        if !chunks.contains(&size) {
            chunks.push(size);
        }
    }
    if chunks.is_empty() {
        bail!("at least one chunk size is required");
    }
    Ok(chunks)
}

fn parse_operations(value: &str) -> Result<HashSet<String>> {
    const ALLOWED: &[&str] = &[
        "system-profile",
        "recommended-config",
        "sign-embedded",
        "sign-detached",
        "verify-embedded",
        "verify-detached",
    ];
    let operations: HashSet<String> = value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect();
    if operations.is_empty()
        || operations
            .iter()
            .any(|value| !ALLOWED.contains(&value.as_str()))
    {
        bail!("operations must be selected from: {}", ALLOWED.join(", "));
    }
    Ok(operations)
}

fn validate_workload(
    inputs: &[InputSpec],
    operations: &HashSet<String>,
    repeat: usize,
) -> Result<()> {
    if repeat == 0 || repeat > 100 {
        bail!("repeat must be between 1 and 100");
    }
    let file_workload = operations.iter().any(|value| {
        matches!(
            value.as_str(),
            "sign-embedded" | "sign-detached" | "verify-embedded" | "verify-detached"
        )
    });
    if file_workload && inputs.is_empty() {
        bail!("configure at least one input in benchmark/_sources.ts");
    }
    if operations.contains("verify-embedded") && !operations.contains("sign-embedded") {
        bail!("verify-embedded requires sign-embedded in the same run");
    }
    if operations.contains("verify-detached") && !operations.contains("sign-detached") {
        bail!("verify-detached requires sign-detached in the same run");
    }
    Ok(())
}

fn mime_from_format(format: &str) -> Option<String> {
    if format.contains('/') {
        return Some(format.to_owned());
    }
    let extension = format.trim().trim_start_matches('.').to_ascii_lowercase();
    let mime = match extension.as_str() {
        "pdf" => "application/pdf",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => return None,
    };
    Some(mime.to_owned())
}

fn input_record(input: &InputSpec) -> InputRecord {
    InputRecord {
        name: input.name.clone(),
        source_path: input.path.to_string_lossy().into_owned(),
        file_name: input
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("unknown")
            .to_owned(),
        size_bytes: input.size_bytes,
        configured_format: input.configured_format.clone(),
        detected_extension: input
            .path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_ascii_lowercase),
        mime_type_used: input.mime_type.clone(),
    }
}

fn capture_hardware_profile(plugin_profile: Value) -> Value {
    let system = System::new_all().ok();
    let cpu = system.as_ref().and_then(|value| value.cpus().first());
    let gpus = Gpus::new_with_refreshed_list()
        .map(|devices| {
            devices
                .iter()
                .map(|gpu| {
                    json!({
                        "vendor":gpu.vendor(),
                        "model":gpu.model(),
                        "totalVramBytes":gpu.total_memory(),
                        "usedVramBytes":gpu.used_memory(),
                        "usagePercent":gpu.usage(),
                        "pci":format!("{:?}",gpu.pci())
                    })
                })
                .collect::<Vec<Value>>()
        })
        .unwrap_or_default();
    let gpu_probe = if gpus.is_empty() {
        "No GPU details returned by sysinfo; this is not proof that no GPU exists."
    } else {
        "Detected by sysinfo 0.40.4 GPU inventory."
    };
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .filter(|value| value.status.success())
        .map(|value| String::from_utf8_lossy(&value.stdout).trim().to_owned());
    json!({
        "capturedAtUtc":Utc::now().to_rfc3339(),
        "operatingSystem":System::name().ok(),
        "osVersion":System::os_version().ok(),
        "kernelVersion":System::kernel_version().ok(),
        "architecture":std::env::consts::ARCH,
        "cpuModel":cpu.map(|value|value.brand()),
        "cpuVendor":cpu.map(|value|value.vendor_id()),
        "logicalThreads":system.as_ref().map(|value|value.cpus().len()),
        "physicalCores":System::physical_core_count().ok(),
        "cpuFrequencyMhz":cpu.map(|value|value.frequency()),
        "totalMemoryBytes":system.as_ref().map(|value|value.total_memory()),
        "availableMemoryBytes":system.as_ref().map(|value|value.available_memory()),
        "usedMemoryBytes":system.as_ref().map(|value|value.used_memory()),
        "totalSwapBytes":system.as_ref().map(|value|value.total_swap()),
        "usedSwapBytes":system.as_ref().map(|value|value.used_swap()),
        "gpus":gpus,
        "gpuProbe":gpu_probe,
        "rustcVersion":rustc,
        "pluginSystemProfile":plugin_profile
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_value_splits_only_on_first_equals() {
        let (name, value) = split_named("movie=D:/Benchmark Folder/a=b.mp4", "input").unwrap();
        assert_eq!(name, "movie");
        assert_eq!(value, "D:/Benchmark Folder/a=b.mp4");
    }

    #[test]
    fn chunk_sizes_are_unique_and_bounded() {
        assert_eq!(
            parse_chunks("65536,1048576,65536").unwrap(),
            vec![65536, 1048576]
        );
        assert!(parse_chunks("1024").is_err());
        assert!(parse_chunks("67108865").is_err());
    }

    #[test]
    fn output_paths_include_input_names_to_avoid_same_stem_collisions() {
        let input = InputSpec {
            name: "video A".into(),
            path: PathBuf::from("clip.mp4"),
            configured_format: None,
            mime_type: None,
            size_bytes: 128,
        };
        let output = output_path(Path::new("/tmp/output"), &input, "run-tag", true);
        assert_eq!(
            output.file_name().and_then(|value| value.to_str()),
            Some("video-A-clip.run-tag.mjksig")
        );
    }

    #[test]
    fn extension_mapping_accepts_mime_and_extension() {
        assert_eq!(mime_from_format("mp4").as_deref(), Some("video/mp4"));
        assert_eq!(mime_from_format(".MOV").as_deref(), Some("video/quicktime"));
        assert_eq!(
            mime_from_format("application/pdf").as_deref(),
            Some("application/pdf")
        );
        assert_eq!(mime_from_format("unknown"), None);
    }

    #[test]
    fn verification_requires_the_matching_sign_operation() {
        let operations = parse_operations("verify-embedded").unwrap();
        assert!(validate_workload(&[], &operations, 1).is_err());
    }
}
