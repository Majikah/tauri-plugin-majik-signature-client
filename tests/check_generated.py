#!/usr/bin/env python3
"""Verify that generated Tauri command artifacts match gen.py and the streaming module."""

from __future__ import annotations

import difflib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GENERATED = (
    Path("src/commands.rs"),
    Path("src/lib.rs"),
    Path("build.rs"),
    Path("permissions/default.toml"),
    Path("contract/commands.json"),
)


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> None:
    contract_path = ROOT / "contract/commands.json"
    contract = json.loads(contract_path.read_text(encoding="utf-8"))
    commands = contract["commands"]
    names = [item["name"] for item in commands]
    regular = [
        item["name"] for item in commands
        if item.get("module", "commands") == "commands"
    ]
    streaming = [
        item["name"] for item in commands
        if item.get("module") == "stream_commands"
    ]

    if contract.get("plugin") != "majik-signature-client":
        fail("unexpected plugin name in contract")
    if contract.get("version") != "2.3.2":
        fail("command contract version is not 2.3.2")
    if contract.get("eventChannel") != "majik-signature-client:event":
        fail("unexpected event channel")
    if contract.get("streamProgressEventChannel") != "majik-signature-client:stream-progress":
        fail("unexpected streaming progress event channel")
    if "stream-progress" in contract.get("eventTypes", []):
        fail("stream-progress must remain isolated from the snapshot-refresh event channel")
    required_versioned = {
        "sign_text_versioned",
        "verify_text_versioned",
        "sign_file_versioned",
        "sign_file_detached_versioned",
        "verify_file_versioned",
    }
    if not required_versioned.issubset(set(names)):
        fail("version-aware buffered IPC commands are missing from the contract")
    if len(names) != 198:
        fail("expected 198 registered commands for plugin 2.3.2")
    if len(names) != contract.get("commandCount"):
        fail("commandCount does not match commands array")
    if len(names) != len(set(names)):
        fail("duplicate command name in contract")
    if not streaming:
        fail("streaming command module has no commands")

    with tempfile.TemporaryDirectory(prefix="majik-plugin-gen-") as tmp:
        temp_root = Path(tmp)
        (temp_root / "src").mkdir(parents=True)
        (temp_root / "permissions").mkdir(parents=True)
        shutil.copy2(ROOT / "gen.py", temp_root / "gen.py")
        subprocess.run(
            [sys.executable, "gen.py"],
            cwd=temp_root,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

        # gen.py emits compact Rust source. Normalize both generated and checked-in
        # Rust before comparing so this check validates content, not formatting.
        # Repository formatting remains enforced separately by cargo fmt --check.
        rust_files = (Path("src/commands.rs"), Path("src/lib.rs"), Path("build.rs"))
        normalized_root = temp_root / "checked-in"
        for rust_file in rust_files:
            subprocess.run(
                [
                    "rustfmt",
                    "--edition",
                    "2021",
                    "--config",
                    "skip_children=true",
                    rust_file,
                ],
                cwd=temp_root,
                check=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )

            normalized = normalized_root / rust_file
            normalized.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / rust_file, normalized)
            subprocess.run(
                [
                    "rustfmt",
                    "--edition",
                    "2021",
                    "--config",
                    "skip_children=true",
                    rust_file,
                ],
                cwd=normalized_root,
                check=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )

        for relative in GENERATED:
            actual = (normalized_root / relative) if relative in rust_files else (ROOT / relative)
            regenerated = temp_root / relative
            if not actual.exists() or not regenerated.exists():
                fail(f"missing generated file: {relative}")
            if relative in rust_files:
                # Rustfmt may preserve the checked-in file's platform line endings.
                # Compare normalized text here; cargo fmt --check separately validates formatting.
                matches = (
                    actual.read_text(encoding="utf-8")
                    == regenerated.read_text(encoding="utf-8")
                )
            else:
                matches = actual.read_bytes() == regenerated.read_bytes()
            if not matches:
                if relative in rust_files:
                    actual_text = actual.read_text(encoding="utf-8").splitlines(keepends=True)
                    regenerated_text = regenerated.read_text(encoding="utf-8").splitlines(keepends=True)
                    diff = difflib.unified_diff(
                        actual_text,
                        regenerated_text,
                        fromfile=f"checked-in/{relative}",
                        tofile=f"generated/{relative}",
                    )
                    sys.stderr.writelines(diff)
                fail(f"generated file is stale: {relative}; run python3 gen.py")

    commands_source = (ROOT / "src/commands.rs").read_text(encoding="utf-8")
    command_functions = re.findall(r"pub async fn ([a-z0-9_]+)\s*\(", commands_source)
    if command_functions != regular:
        fail("commands.rs function list/order does not match the regular command contract")

    streaming_source = (ROOT / "src/stream_commands.rs").read_text(encoding="utf-8")
    streaming_functions = re.findall(r"pub (?:async )?fn ([a-z0-9_]+)(?:<[^>]+>)?\s*\(", streaming_source)
    if streaming_functions != streaming:
        fail("stream_commands.rs function list/order does not match the streaming command contract")

    library_source = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    registered = re.findall(r"(commands|stream_commands)::([a-z0-9_]+)", library_source)
    expected_registered = [("commands", name) for name in regular] + [
        ("stream_commands", name) for name in streaming
    ]
    if registered != expected_registered:
        fail("lib.rs handler registration does not match the command contract")

    build_source = (ROOT / "build.rs").read_text(encoding="utf-8")
    built = re.findall(r'^\s*"([a-z0-9_]+)",\s*$', build_source, re.MULTILINE)
    if built != names:
        fail("build.rs command manifest does not match the command contract")

    permission_source = (ROOT / "permissions/default.toml").read_text(encoding="utf-8")
    permitted = re.findall(r'"allow-([a-z0-9-]+)"', permission_source)
    permitted = [item.replace("-", "_") for item in permitted]
    if permitted != names:
        fail("default permission set does not match the command contract")

    reference_source = (ROOT / "permissions/autogenerated/reference.md").read_text(encoding="utf-8")
    reference_bullets = reference_source.split("## Permission Table", 1)[0]
    documented_allows = set(re.findall(r"`allow-([a-z0-9-]+)`", reference_bullets))
    expected_allows = {name.replace("_", "-") for name in names}
    if documented_allows != expected_allows:
        missing = sorted(expected_allows.difference(documented_allows))
        extra = sorted(documented_allows.difference(expected_allows))
        fail(f"permission reference default list is stale; missing={missing}, extra={extra}")

    documented_permissions = set(
        re.findall(r"majik-signature-client:(allow|deny)-([a-z0-9-]+)", reference_source)
    )
    expected_permissions = {
        (mode, name.replace("_", "-"))
        for name in names
        for mode in ("allow", "deny")
    }
    missing_permissions = sorted(expected_permissions.difference(documented_permissions))
    if missing_permissions:
        fail(f"permission reference table is missing entries: {missing_permissions}")

    required = {
        "snapshot",
        "get_snapshot",
        "verify_file_detached_chain",
        "verify_file_revisions_detached",
        "sign_file_embedded_stream",
        "sign_file_detached_stream",
        "sign_file_embedded_stream_with_prior",
        "sign_file_detached_stream_with_prior",
        "verify_file_embedded_stream",
        "verify_file_detached_stream",
        "cancel_stream",
        "get_system_profile",
        "get_recommended_streaming_config",
        "sign_batch_detached_paths_stream",
        "verify_mjks_map_paths_stream",
        "sign_file_embedded_stream_with_prior_v2",
        "sign_file_detached_stream_with_prior_v2",
        "sign_batch_detached_paths_stream_v2",
        "verify_v2_mjks_map_paths_stream",
        "parse_versioned_signature",
        "deserialize_versioned_signature",
        "parse_versioned_signature_cbor",
        "verify_versioned_signature",
        "verify_versioned_commitment",
        "verify_versioned_digest",
        "inspect_v2_file",
        "seal_v2_file",
        "can_anchor_v2_file",
        "register_v2_chain_anchor",
        "strip_v2_signature",
        "extract_v2_signatures",
        "verify_v2_file_chain",
        "verify_v2_detached_chain",
        "verify_v2_file_revisions",
        "verify_v2_detached_revisions",
        "verify_v2_file_order",
        "verify_v2_detached_order",
        "sign_file_versioned_with_session_context",
        "batch_sign_files_versioned",
        "batch_verify_files_versioned",
        "sign_file_detached_versioned_with_tsa",
        "sign_session_file_v2",
        "verify_session_file_v2",
        "sign_tsa_v2",
        "verify_tsa_v2",
        "sign_batch_detached_v2",
        "verify_files_from_v2_mjksmap",
        "get_contract_info",
    }
    missing = sorted(required.difference(names))
    if missing:
        fail(f"required compatibility/streaming commands missing: {missing}")

    print(f"OK: {len(names)} unique commands registered, generated and permitted.")


if __name__ == "__main__":
    main()
