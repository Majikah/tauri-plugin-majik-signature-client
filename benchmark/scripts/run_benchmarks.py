from __future__ import annotations

import argparse
import ast
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "benchmark" / "_sources.ts"
RESULTS = ROOT / "benchmark" / "results" / "plugin-benchmark.json"
DEFAULT_OPERATIONS = "system-profile,recommended-config,sign-embedded,sign-detached,verify-embedded,verify-detached"


def strip_typescript_comments(source: str) -> str:
    """Remove comments without modifying quoted path strings."""
    output: list[str] = []
    index = 0
    quote: str | None = None
    escaped = False
    while index < len(source):
        char = source[index]
        next_char = source[index + 1] if index + 1 < len(source) else ""
        if quote:
            output.append(char)
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = None
            index += 1
            continue
        if char in ("'", '"'):
            quote = char
            output.append(char)
            index += 1
            continue
        if char == "/" and next_char == "/":
            index += 2
            while index < len(source) and source[index] not in "\r\n":
                index += 1
            continue
        if char == "/" and next_char == "*":
            index += 2
            while index + 1 < len(source) and source[index:index + 2] != "*/":
                if source[index] in "\r\n":
                    output.append(source[index])
                index += 1
            index = min(len(source), index + 2)
            continue
        output.append(char)
        index += 1
    return "".join(output)


def decode_js_string(value: str) -> str:
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'"):
        return ast.literal_eval(value)
    raise ValueError(f"Expected a quoted string, got {value!r}")


def extract_array(source: str) -> str:
    match = re.search(r"\bBENCHMARK_FILES\s*=\s*\[", source)
    if not match:
        raise ValueError("Could not find BENCHMARK_FILES array in benchmark/_sources.ts")
    start = match.end() - 1
    depth = 0
    quote: str | None = None
    escaped = False
    for index in range(start, len(source)):
        char = source[index]
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = None
            continue
        if char in ("'", '"'):
            quote = char
        elif char == "[":
            depth += 1
        elif char == "]":
            depth -= 1
            if depth == 0:
                return source[start + 1:index]
    raise ValueError("BENCHMARK_FILES array is not closed")


def parse_benchmark_files(config_path: Path = CONFIG) -> list[dict[str, str]]:
    source = strip_typescript_comments(config_path.read_text(encoding="utf-8"))
    array_body = extract_array(source)
    entries: list[dict[str, str]] = []
    seen: set[str] = set()
    pattern = r"""([A-Za-z_]\w*)\s*:\s*("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')"""
    for object_match in re.finditer(r"\{([^{}]*)\}", array_body, flags=re.DOTALL):
        properties: dict[str, str] = {}
        for key, raw_value in re.findall(pattern, object_match.group(1)):
            if key in ("source", "name", "format"):
                properties[key] = decode_js_string(raw_value)
        missing = [key for key in ("source", "name") if not properties.get(key, "").strip()]
        if missing:
            raise ValueError("Each entry needs non-empty source and name; missing: " + ", ".join(missing))
        name = properties["name"].strip()
        if name in seen:
            raise ValueError(f"Duplicate benchmark input name: {name}")
        seen.add(name)
        entry = {"source": properties["source"], "name": name}
        if properties.get("format"):
            entry["format"] = properties["format"]
        entries.append(entry)
    return entries


def resolve_source(source: str) -> Path:
    candidate = Path(source).expanduser()
    if not candidate.is_absolute():
        candidate = ROOT / candidate
    return candidate.resolve()


def build_command(inputs, *, chunks, repeat, operations, output, keep_artifacts):
    command = [
        "cargo", "run", "--release", "--manifest-path",
        str(ROOT / "benchmark" / "Cargo.toml"), "--",
        "--chunks", chunks, "--repeat", str(repeat),
        "--operations", operations, "--output", str(output),
    ]
    if keep_artifacts:
        command.append("--keep-artifacts")
    for item in inputs:
        command.extend(["--input", f"{item['name']}={resolve_source(item['source'])}"])
        if item.get("format"):
            command.extend(["--format", f"{item['name']}={item['format']}"])
    return command


def main() -> int:
    parser = argparse.ArgumentParser(description="Run the opt-in Majik Signature Tauri plugin benchmark")
    parser.add_argument("--list", action="store_true", help="List configured files without running")
    parser.add_argument("--dry-run", action="store_true", help="Print the Cargo command without running")
    parser.add_argument("--chunks", default="65536,262144,1048576,4194304,16777216,67108864")
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--operations", default=DEFAULT_OPERATIONS)
    parser.add_argument("--output", type=Path, default=RESULTS)
    parser.add_argument("--keep-artifacts", action="store_true")
    parser.add_argument("--no-report", action="store_true")
    args = parser.parse_args()

    try:
        inputs = parse_benchmark_files()
        if args.list:
            print(json.dumps(inputs, indent=2))
            return 0
        if not 1 <= args.repeat <= 100:
            raise ValueError("--repeat must be between 1 and 100")
        file_operations = {"sign-embedded", "sign-detached", "verify-embedded", "verify-detached"}
        if file_operations.intersection(item.strip() for item in args.operations.split(",")) and not inputs:
            raise ValueError("Add at least one file to benchmark/_sources.ts before running file operations.")
        for item in inputs:
            source = resolve_source(item["source"])
            if not source.is_file():
                raise ValueError(f"Input {item['name']!r} does not exist: {source}")
            if source.stat().st_size <= 0:
                raise ValueError(f"Input {item['name']!r} is empty: {source}")
        output = args.output if args.output.is_absolute() else ROOT / args.output
        command = build_command(
            inputs, chunks=args.chunks, repeat=args.repeat,
            operations=args.operations, output=output, keep_artifacts=args.keep_artifacts,
        )
        if args.dry_run:
            print(subprocess.list2cmdline(command))
            return 0
        completed = subprocess.run(command, cwd=ROOT, check=False)
        if completed.returncode:
            return completed.returncode
        if not args.no_report:
            report_command = [
                sys.executable,
                str(ROOT / "benchmark" / "scripts" / "generate_report.py"),
                "--input", str(output),
            ]
            report = subprocess.run(report_command, cwd=ROOT, check=False)
            return report.returncode
        return 0
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"benchmark runner error: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
