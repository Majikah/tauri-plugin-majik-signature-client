# Tauri plugin benchmark lab

An opt-in benchmark suite for the plugin layer of Majik Signature. It exercises the actual Tauri plugin command handlers using Tauri MockRuntime, an in-memory SQLite database, an ephemeral signing identity and native file paths.

This is intentionally separate from the Rust core benchmark: measurements include plugin validation, per-operation resource probing, Tauri command dispatch, blocking-pool scheduling, shared-client mutex acquisition, native streaming I/O, progress-event emission and result serialization.

## Configure file inputs

Edit benchmark/_sources.ts:

```ts
export const BENCHMARK_FILES = [
  {
    source: "D:/Benchmark Files/video-10gb.mp4",
    name: "10 gb video",
    format: "video/mp4",
  },
  {
    source: "D:/Benchmark Files/contract.pdf",
    name: "contract pdf",
  },
] as const;
```

Each entry requires a unique name and source path. The format field is optional and can be a MIME type or extension. When omitted, the runner derives a known MIME type from the extension; for formats it does not recognize, it omits the MIME override and lets the plugin/client inspect the content and extension.

Paths are local to the machine running the benchmark. Relative paths resolve from the repository root. The inputs are read only; generated outputs go under benchmark/results/artifacts and are deleted after verification unless --keep-artifacts is passed.

Validate the mapped files and see the parsed configuration:

```bash
python benchmark/scripts/run_benchmarks.py --list
```

## Run the benchmark

The default command sweeps 64 KiB, 256 KiB, 1 MiB, 4 MiB, 16 MiB and 64 MiB chunks and measures:

- System profile and recommended streaming configuration command latency.
- Embedded streaming signing.
- Detached streaming signing.
- Embedded streaming verification.
- Detached streaming verification.

```bash
python benchmark/scripts/run_benchmarks.py
```

Useful focused runs:

```bash
# Only measure embedded and detached signing with 1 MiB and 4 MiB chunks.
python benchmark/scripts/run_benchmarks.py --chunks 1048576,4194304 --operations sign-embedded,sign-detached

# Repeat each case three times.
python benchmark/scripts/run_benchmarks.py --repeat 3

# Keep signed outputs and detached sidecars for inspection.
python benchmark/scripts/run_benchmarks.py --keep-artifacts

# Print the Cargo invocation without executing it.
python benchmark/scripts/run_benchmarks.py --dry-run
```

The Rust runner can also be invoked directly after configuring the inputs:

```bash
cargo run --release --manifest-path benchmark/Cargo.toml -- \
  --input "large-video=D:/Benchmark Files/video-10gb.mp4" \
  --format large-video=video/mp4 \
  --chunks 1048576,4194304 \
  --repeat 2
```

The Python runner is the recommended entry point because it parses the mapped file list, validates the local files and automatically generates the Markdown report after a successful run. The executable prints a `[benchmark] START` line before each command and a `[benchmark] DONE` line with elapsed time, status and throughput afterward, so long-running file operations remain visible in the terminal.

## What is measured

Every streaming call passes through the plugin command handler. The timer includes argument validation, dynamic resource recommendation, blocking-pool scheduling, waiting for the shared SignatureClient mutex, file streaming, progress events and return-value serialization.

The result records:
- Elapsed time and MiB/s based on the source size (embedded verification reports signed-file size).
- Requested chunk size and effective chunk sizes emitted in progress events.
- Number of progress notifications, highest attempt number and adaptive retry count.
- Output size where applicable.
- Process RSS and CPU samples captured every 100 ms.

The JSON contains a system profile with CPU model/vendor, physical cores, logical threads, reported frequency, total/available/used RAM, swap, OS, architecture, Rust compiler and best-effort GPU inventory. The plugin's own SystemProfile and RecommendedStreamingConfig are included alongside the host snapshot. GPU inventory is included for machine documentation; these signing and verification operations are not GPU-accelerated.

## Measurement boundaries

The suite uses Tauri MockRuntime and the real registered plugin command handlers. It measures the plugin and native command path without requiring a visible desktop window.

Because plugin IPC commands are ACL-protected in Tauri v2, the benchmark has its own minimal `tauri.conf.json` and `capabilities/benchmark.json`. Its `build.rs` runs `tauri-build` so the real plugin ACL manifest is embedded in the generated context. The capability grants only the eight plugin commands invoked by this harness and applies only to the synthetic `benchmark` window; it does not disable ACL checks or change permissions in a consuming application. The benchmark includes a neutral, non-branded `icons/icon.png` because `tauri::generate_context!()` still resolves a default window icon even when bundling is disabled. On Windows, the build script separately creates a temporary ICO under Cargo's `OUT_DIR` for the Windows resource compiler. The default Tauri application manifest remains enabled and is linked into the benchmark target. It does not measure a production WebView renderer, browser scheduling, operating-system IPC transport, window rendering or user input latency.

The benchmark signing account uses a public test mnemonic and a temporary in-memory SQLite connection. It is created before measured operations. No production database, account or secret key is read or changed. The benchmark does not write to source files.

Legacy FileInput commands are intentionally excluded from the large-file workload: those APIs load file content into memory, whereas this suite targets the native-path streaming commands. The streaming API's own supported file-format limits still apply. In particular, format-specific embedded rewriting restrictions are not bypassed by this benchmark. For large media where embedded rewriting is unsupported, measure detached signing and verification.

The OS filesystem cache is not flushed between repetitions. Later repetitions may be warm-cache runs. Resource samples are periodic and can miss short-lived peaks. Adaptive fallback events reset progress and are reported separately, so a fallback run can be identified rather than confused with a requested-chunk run.

The default suite can read each source multiple times. For a 10 GiB file, six chunk sizes and four file operations can process several hundred GiB of I/O, excluding repeats and output writes. Start with a small file or one chunk size before scheduling a large full sweep.

## Results and reports

The runner writes:

- benchmark/results/plugin-benchmark.json — structured measurements, system profile, file metadata and methodology notes.
- benchmark/results/plugin-benchmark.md — generated Markdown report, grouped by actual input, operation and chunk size.
- benchmark/results/artifacts/ — temporary output files, only retained with --keep-artifacts.

The report is data-driven: it displays only the input, operation and chunk combinations present in the JSON. Missing operations or unavailable GPU details are not treated as zero values.

Absolute local paths are included in the JSON for traceability. Review the JSON before sharing it publicly. Generated results and artifacts are ignored by Git.

## Development and CI

Run the benchmark tooling tests:

```bash
python -m unittest discover -s benchmark/scripts -p "test_*.py"
```

Check the independent benchmark crate:

```bash
cargo fmt --manifest-path benchmark/Cargo.toml -- --check
cargo clippy --manifest-path benchmark/Cargo.toml --all-targets --release -- -D warnings
cargo test --manifest-path benchmark/Cargo.toml --release
cargo check --manifest-path benchmark/Cargo.toml --release
```

CI runs the benchmark tooling tests and compile-checks the independent Rust benchmark workspace, but does not execute large-file workloads. Machine-specific inputs must be configured locally.

The benchmark crate is an independent Cargo workspace nested under benchmark. It depends on the plugin by local path and enables Tauri's test feature only for the benchmark target; this does not alter the plugin's production dependency feature set.
