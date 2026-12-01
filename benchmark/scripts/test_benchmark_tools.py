import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).parent
RUNNER_SPEC = importlib.util.spec_from_file_location("plugin_benchmark_runner", SCRIPTS / "run_benchmarks.py")
RUNNER = importlib.util.module_from_spec(RUNNER_SPEC)
assert RUNNER_SPEC and RUNNER_SPEC.loader
RUNNER_SPEC.loader.exec_module(RUNNER)

REPORT_SPEC = importlib.util.spec_from_file_location("plugin_benchmark_report", SCRIPTS / "generate_report.py")
REPORT = importlib.util.module_from_spec(REPORT_SPEC)
assert REPORT_SPEC and REPORT_SPEC.loader
REPORT_SPEC.loader.exec_module(REPORT)


class SourceParserTests(unittest.TestCase):
    def parse(self, text: str):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "_sources.ts"
            path.write_text(text, encoding="utf-8")
            return RUNNER.parse_benchmark_files(path)

    def test_parses_mapped_file_array_and_optional_format(self):
        entries = self.parse(
            '''
            export const BENCHMARK_FILES = [
              {
                source: "D:/Benchmark Files/video-10gb.mp4",
                name: "10 gb video",
                format: "video/mp4",
              },
              { source: "./assets/sample.pdf", name: "sample pdf" },
            ] as const;
            '''
        )
        self.assertEqual(len(entries), 2)
        self.assertEqual(entries[0]["format"], "video/mp4")
        self.assertNotIn("format", entries[1])
        self.assertEqual(entries[0]["name"], "10 gb video")

    def test_ignores_commented_entries_but_preserves_comment_markers_in_paths(self):
        entries = self.parse(
            '''
            export const BENCHMARK_FILES = [
              // { source: "D:/disabled.mp4", name: "disabled" },
              {
                source: "D:/media//archive/video.mp4",
                name: "enabled",
                /* format: "wrong/type", */
                format: "video/mp4",
              },
            ] as const;
            '''
        )
        self.assertEqual(len(entries), 1)
        self.assertEqual(entries[0]["source"], "D:/media//archive/video.mp4")
        self.assertEqual(entries[0]["format"], "video/mp4")

    def test_supports_escaped_windows_paths(self):
        entries = self.parse(
            r'''export const BENCHMARK_FILES = [
              { source: "D:\\Benchmark Files\\video.mp4", name: "video" },
            ] as const;'''
        )
        self.assertEqual(entries[0]["source"], "D:\\Benchmark Files\\video.mp4")

    def test_empty_array_is_valid_for_system_only_benchmarks(self):
        self.assertEqual(self.parse("export const BENCHMARK_FILES = [ ] as const;"), [])

    def test_duplicate_names_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            self.parse(
                '''
                export const BENCHMARK_FILES = [
                  { source: "a.mp4", name: "same" },
                  { source: "b.mp4", name: "same" },
                ] as const;
                '''
            )

    def test_required_source_and_name_are_enforced(self):
        with self.assertRaisesRegex(ValueError, "source and name"):
            self.parse('export const BENCHMARK_FILES = [{ source: "a.mp4" }] as const;')


class ReportTests(unittest.TestCase):
    def test_report_adapts_to_real_file_formats_operations_and_hardware(self):
        document = {
            "schema_version": 1,
            "benchmark": "tauri-plugin-majik-signature-client",
            "plugin_version": "1.6.0",
            "client_version": "1.6.0",
            "created_at_utc": "2026-12-01T00:00:00Z",
            "settings": {
                "repeat": 2,
                "chunkSizesBytes": [65536, 1048576],
                "operations": ["sign-detached"],
                "runtime": "tauri-mock-runtime",
            },
            "recommended_streaming_config": {"chunkSize": 4194304},
            "system_profile": {
                "cpuModel": "Benchmark CPU",
                "physicalCores": 8,
                "logicalThreads": 16,
                "totalMemoryBytes": 32 * 1024**3,
                "availableMemoryBytes": 12 * 1024**3,
                "gpus": [{"vendor": "Vendor", "model": "Benchmark GPU", "totalVramBytes": 8 * 1024**3}],
                "pluginSystemProfile": {
                    "architecture": "x86_64",
                    "cpuThreads": 16,
                    "memoryProbeSucceeded": True,
                },
            },
            "inputs": [{
                "name": "video",
                "file_name": "demo.mp4",
                "size_bytes": 10 * 1024**3,
                "configured_format": "video/mp4",
                "mime_type_used": "video/mp4",
            }],
            "results": [{
                "input_name": "video",
                "operation": "sign-detached",
                "requested_chunk_size_bytes": 1048576,
                "repetition": 1,
                "elapsed_ms": 1234.5,
                "throughput_mib_per_second": 812.5,
                "success": True,
                "resources": {"peak_rss_bytes": 512 * 1024**2},
                "progress": {"event_count": 4, "adaptive_fallback_count": 0},
            }],
            "notes": ["MockRuntime includes Tauri plugin dispatch."],
        }
        report = REPORT.build_report(document)
        self.assertIn("demo.mp4", report)
        self.assertIn("video/mp4", report)
        self.assertIn("Benchmark CPU", report)
        self.assertIn("Benchmark GPU", report)
        self.assertIn("12.00 GiB", report)
        self.assertIn("sign-detached", report)
        self.assertIn("MockRuntime includes Tauri plugin dispatch.", report)

    def test_report_handles_missing_gpu_and_no_file_inputs(self):
        document = {
            "schema_version": 1,
            "settings": {},
            "system_profile": {"gpus": []},
            "inputs": [],
            "results": [],
            "notes": [],
        }
        report = REPORT.build_report(document)
        self.assertIn("No GPU details were returned", report)
        self.assertIn("No file inputs were configured", report)
        self.assertIn("No benchmark results were recorded", report)


if __name__ == "__main__":
    unittest.main()
