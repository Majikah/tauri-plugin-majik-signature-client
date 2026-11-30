from __future__ import annotations

import argparse
import json
import statistics
from collections import defaultdict
from pathlib import Path
from typing import Any


def format_bytes(value: Any) -> str:
    if value is None:
        return "n/a"
    size = float(value)
    units = ("B", "KiB", "MiB", "GiB", "TiB")
    for unit in units:
        if abs(size) < 1024 or unit == units[-1]:
            return f"{size:,.2f} {unit}" if unit != "B" else f"{size:,.0f} B"
        size /= 1024
    return "n/a"


def format_rate(value: Any) -> str:
    return "n/a" if value is None else f"{float(value):,.2f} MiB/s"


def format_ms(value: Any) -> str:
    return "n/a" if value is None else f"{float(value):,.2f} ms"


def cell(value: Any) -> str:
    return str(value if value is not None else "n/a").replace("|", "\\|").replace("\n", " ")


def summarize(results: list[dict[str, Any]]) -> list[dict[str, Any]]:
    groups: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
    for result in results:
        key = (
            result.get("input_name"),
            result.get("operation"),
            result.get("requested_chunk_size_bytes"),
        )
        groups[key].append(result)
    output = []
    for (name, operation, chunk), items in groups.items():
        successful = [item for item in items if item.get("success")]
        elapsed = [float(item["elapsed_ms"]) for item in successful if item.get("elapsed_ms") is not None]
        rates = [
            float(item["throughput_mib_per_second"])
            for item in successful
            if item.get("throughput_mib_per_second") is not None
        ]
        peaks = [
            int(item["resources"]["peak_rss_bytes"])
            for item in successful
            if item.get("resources", {}).get("peak_rss_bytes") is not None
        ]
        output.append(
            {
                "input": name or "system",
                "operation": operation,
                "chunk": chunk,
                "runs": len(items),
                "successes": len(successful),
                "median_ms": statistics.median(elapsed) if elapsed else None,
                "median_rate": statistics.median(rates) if rates else None,
                "peak_rss": max(peaks) if peaks else None,
            }
        )
    return output


def system_section(profile: dict[str, Any]) -> list[str]:
    plugin = profile.get("pluginSystemProfile") or {}
    rows = [
        ("Operating system", profile.get("operatingSystem")),
        ("OS version", profile.get("osVersion")),
        ("Kernel", profile.get("kernelVersion")),
        ("Architecture", profile.get("architecture")),
        ("CPU model", profile.get("cpuModel")),
        ("CPU vendor", profile.get("cpuVendor")),
        ("Physical cores", profile.get("physicalCores")),
        ("Logical threads", profile.get("logicalThreads")),
        ("CPU frequency", f"{profile.get('cpuFrequencyMhz')} MHz" if profile.get("cpuFrequencyMhz") else None),
        ("Total RAM", format_bytes(profile.get("totalMemoryBytes"))),
        ("Available RAM at capture", format_bytes(profile.get("availableMemoryBytes"))),
        ("Used RAM at capture", format_bytes(profile.get("usedMemoryBytes"))),
        ("Total swap", format_bytes(profile.get("totalSwapBytes"))),
        ("Used swap", format_bytes(profile.get("usedSwapBytes"))),
        ("Rust compiler", profile.get("rustcVersion")),
        ("Plugin architecture", plugin.get("architecture")),
        ("Plugin logical threads", plugin.get("cpuThreads")),
        ("Plugin total memory", format_bytes(plugin.get("totalMemoryBytes"))),
        ("Plugin available memory", format_bytes(plugin.get("availableMemoryBytes"))),
        ("Plugin cgroup memory limit", format_bytes(plugin.get("cgroupMemoryLimitBytes"))),
        ("Plugin memory probe succeeded", plugin.get("memoryProbeSucceeded")),
    ]
    lines = ["| Property | Captured value |", "|---|---|"]
    lines.extend(f"| {cell(name)} | {cell(value)} |" for name, value in rows)
    gpus = profile.get("gpus") or []
    lines.extend(["", "### GPU inventory", ""])
    if gpus:
        lines.extend(
            [
                "| Vendor | Model | Total VRAM | Used VRAM | Utilization |",
                "|---|---|---:|---:|---:|",
            ]
        )
        for gpu in gpus:
            lines.append(
                "| "
                + " | ".join(
                    [
                        cell(gpu.get("vendor")),
                        cell(gpu.get("model")),
                        format_bytes(gpu.get("totalVramBytes")),
                        format_bytes(gpu.get("usedVramBytes")),
                        f"{gpu.get('usagePercent')}%" if gpu.get("usagePercent") is not None else "n/a",
                    ]
                )
                + " |"
            )
    else:
        lines.append("No GPU details were returned by the inventory probe. This does not prove that the machine has no GPU.")
    lines.extend(["", cell(profile.get("gpuProbe")), ""])
    return lines


def build_report(document: dict[str, Any]) -> str:
    results = document.get("results") or []
    inputs = document.get("inputs") or []
    rows = summarize(results)
    total = len(results)
    succeeded = sum(1 for result in results if result.get("success"))
    failed = total - succeeded
    lines = [
        f"# {document.get('benchmark', 'Majik Signature plugin benchmark')} report",
        "",
        f"- **Plugin version:** {document.get('plugin_version', 'n/a')}",
        f"- **Client version:** {document.get('client_version', 'n/a')}",
        f"- **Run date (UTC):** {document.get('created_at_utc', 'n/a')}",
        f"- **Runtime:** {(document.get('settings') or {}).get('runtime', 'n/a')}",
        f"- **Results:** {succeeded} succeeded, {failed} failed or skipped, {total} total",
        "",
        "## Run configuration",
        "",
        f"- **Repetitions:** {(document.get('settings') or {}).get('repeat', 'n/a')}",
        f"- **Chunk sizes:** {', '.join(format_bytes(value) for value in (document.get('settings') or {}).get('chunkSizesBytes', [])) or 'n/a'}",
        f"- **Operations:** {', '.join((document.get('settings') or {}).get('operations', [])) or 'n/a'}",
        f"- **Plugin recommendation:** {format_bytes((document.get('recommended_streaming_config') or {}).get('chunkSize'))}",
        "",
        "## Input inventory",
        "",
    ]
    if inputs:
        lines.extend(
            [
                "| Name | File | Size | Configured format | MIME passed to plugin |",
                "|---|---|---:|---|---|",
            ]
        )
        for item in inputs:
            lines.append(
                "| "
                + " | ".join(
                    [
                        cell(item.get("name")),
                        cell(item.get("file_name")),
                        format_bytes(item.get("size_bytes")),
                        cell(item.get("configured_format") or item.get("detected_extension")),
                        cell(item.get("mime_type_used")),
                    ]
                )
                + " |"
            )
    else:
        lines.append("No file inputs were configured; only system-profile and recommendation commands can be measured.")
    lines.extend(["", "## Results by input, operation and chunk size", ""])
    if rows:
        lines.extend(
            [
                "| Input | Operation | Chunk | Successful runs | Median duration | Median throughput | Peak sampled RSS |",
                "|---|---|---:|---:|---:|---:|---:|",
            ]
        )
        for row in rows:
            lines.append(
                "| "
                + " | ".join(
                    [
                        cell(row["input"]),
                        cell(row["operation"]),
                        format_bytes(row["chunk"]),
                        f"{row['successes']}/{row['runs']}",
                        format_ms(row["median_ms"]),
                        format_rate(row["median_rate"]),
                        format_bytes(row["peak_rss"]),
                    ]
                )
                + " |"
            )
    else:
        lines.append("No benchmark results were recorded.")
    lines.extend(["", "## Individual runs", ""])
    if results:
        lines.extend(
            [
                "| Input | Operation | Repetition | Requested chunk | Duration | Throughput | Progress events | Fallbacks | Status |",
                "|---|---|---:|---:|---:|---:|---:|---:|---|",
            ]
        )
        for result in results:
            progress = result.get("progress") or {}
            status = "passed" if result.get("success") else f"failed: {result.get('error') or 'unknown error'}"
            lines.append(
                "| "
                + " | ".join(
                    [
                        cell(result.get("input_name") or "system"),
                        cell(result.get("operation")),
                        cell(result.get("repetition")),
                        format_bytes(result.get("requested_chunk_size_bytes")),
                        format_ms(result.get("elapsed_ms")),
                        format_rate(result.get("throughput_mib_per_second")),
                        cell(progress.get("event_count", 0)),
                        cell(progress.get("adaptive_fallback_count", 0)),
                        cell(status),
                    ]
                )
                + " |"
            )
    lines.extend(["", "## System profile", ""])
    lines.extend(system_section(document.get("system_profile") or {}))
    lines.extend(["", "## Methodology and limitations", ""])
    notes = document.get("notes") or []
    lines.extend(f"- {note}" for note in notes)
    lines.extend(
        [
            "- File paths in the JSON result are absolute local paths. Review before sharing the file.",
            "- The report aggregates only operation combinations actually present in the JSON; empty or skipped data is not interpreted as a zero-duration result.",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate the adaptive Markdown benchmark report")
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    document = json.loads(args.input.read_text(encoding="utf-8"))
    if document.get("schema_version") != 1:
        raise ValueError("Unsupported benchmark JSON schema version")
    output = args.output or args.input.with_suffix(".md")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(build_report(document), encoding="utf-8")
    print(f"Report written to {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
