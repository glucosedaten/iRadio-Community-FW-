#!/usr/bin/env python3
"""Read-only comparison of first-screen ELF loads and known recovery reference.

Computes hypothetical padding/transfer coverage counts in memory. It does NOT
export a BIN, open a serial port, initiate a transfer, or infer erase semantics.
Reference bytes are not target-device readback. The 4 KiB journal is a linker
reserve, not a proved physical write boundary.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys

from audit_uv98_image import (
    BLOCK, MAX_ELF, VECTOR_BYTES, WINDOW, audit, read_limited,
)
from check_elf import FLASH_START, FLASH_END, RAM_START, RAM_END, LayoutError, check_layout

PROFILE = "diagnostic-0.1.8"
JOURNAL_BYTES = 4096
JOURNAL_START = FLASH_END - JOURNAL_BYTES
KNOWN_STOCK_SHA256 = "eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc"


def assess(elf: bytes, reference: bytes) -> dict:
    if len(reference) != WINDOW:
        raise ValueError("Reference must be the exact full application size, not a NOR backup")
    layout = check_layout(elf, profile=PROFILE)
    model = bytearray(b"\xff" * WINDOW)
    coverage = bytearray(WINDOW)
    high = 0
    ram_high = RAM_START
    for seg in layout["load_segments"]:
        virtual = int(seg["virtual_address"], 16)
        if RAM_START <= virtual < RAM_END:
            ram_high = max(ram_high, virtual + seg["memory_bytes"])
        n = seg["file_bytes"]
        if not n:
            continue
        physical = int(seg["physical_address"], 16)
        if not FLASH_START <= physical <= physical + n <= JOURNAL_START:
            raise ValueError("File-backed load intersects the reserved journal or loader")
        start, end = physical - FLASH_START, physical - FLASH_START + n
        pos = seg["file_offset"]
        model[start:end] = elf[pos:pos+n]
        coverage[start:end] = b"\x01" * n
        high = max(high, end)
    stack_margin = int(layout["initial_msp"], 16) - ram_high
    if stack_margin < 16384:
        raise ValueError("Static RAM leaves less than the existing exporter 16 KiB stack margin")

    # First-screen is intentionally stricter than the generic ELF checker.
    # No report claims a numerically compatible candidate unless all vector
    # entries and actual executable ELF membership match the reference shape.
    a = audit(elf, bytes(model[:high]), reference, profile=PROFILE)
    vc = a["candidate_vector_contract"]
    if not (a["linked_bytes_match"] and layout["vector_bytes"] == VECTOR_BYTES
            and vc["matches_reference_shape"] and vc["executable_segment_membership_checked"]
            and vc["reset_matches_observed_stock_entry"]):
        raise ValueError("First-screen complete reference-vector contract failed")

    rounded = ((high + BLOCK - 1) // BLOCK) * BLOCK
    ref_sha = hashlib.sha256(reference).hexdigest()
    populated = sum(coverage)
    ref_nonff = sum(v != 255 for v in reference)
    ref_nonff_gap = sum(reference[i] != 255 for i in range(high) if not coverage[i])
    ref_nonff_tail = sum(v != 255 for v in reference[high:])
    ref_nonff_round = sum(v != 255 for v in reference[high:rounded])
    ref_nonff_omitted = sum(v != 255 for v in reference[rounded:])
    ref_change_linked = sum(model[i] != reference[i] for i in range(high) if coverage[i])
    journal = reference[-JOURNAL_BYTES:]
    result = {
        "scope": "offline hypothetical container impact only; not a write plan",
        "hardware_qualified": False,
        "flash_authorized": False,
        "device_accessed": False,
        "physical_erase_boundaries_verified": False,
        "reference_is_target_mcu_readback": False,
        "candidate_file_created": False,
        "elf_sha256": hashlib.sha256(elf).hexdigest(),
        "linked_extent_with_ff_gaps_model_sha256": a["candidate_sha256"],
        "reference_sha256": ref_sha,
        "matches_documented_recovery_reference": ref_sha == KNOWN_STOCK_SHA256,
        "reference_vector_shape": a["reference_vector_shape_only"],
        "candidate_vector_contract": vc,
        "nominal_application_bytes": WINDOW,
        "file_backed_load_bytes": populated,
        "highest_file_backed_offset_exclusive": high,
        "static_stack_margin_bytes_not_measured_peak": stack_margin,
        "reference_non_ff_bytes": ref_nonff,
        "unlinked_gap_bytes_before_last_load": high - populated,
        "reference_non_ff_in_unlinked_gaps": ref_nonff_gap,
        "unlinked_tail_bytes_after_last_load": WINDOW - high,
        "reference_non_ff_in_unlinked_tail": ref_nonff_tail,
        "reference_bytes_different_inside_loads": ref_change_linked,
        "linker_reserved_journal": {
            "bytes": JOURNAL_BYTES,
            "reference_ff_bytes": journal.count(255),
            "reference_zero_bytes": journal.count(0),
            "reference_non_ff_bytes": sum(v != 255 for v in journal),
            "linker_loads_intersect": False,
            "full_ff_model_would_cover": True,
            "target_physical_preservation_verified": False,
        },
        "full_ff_model": {
            "bytes": WINDOW,
            "packet_blocks_of_1024_model": WINDOW // BLOCK,
            "unlinked_bytes_filled_ff": WINDOW - populated,
            "reference_non_ff_bytes_replaced_outside_loads": ref_nonff_gap + ref_nonff_tail,
            "total_reference_bytes_different": ref_change_linked + ref_nonff_gap + ref_nonff_tail,
            "fixed_length_cps_size_matches": True,
        },
        "short_block_rounded_model": {
            "bytes": rounded,
            "packet_blocks_of_1024_model": rounded // BLOCK,
            "unlinked_bytes_filled_ff": rounded - populated,
            "reference_non_ff_bytes_replaced_outside_loads": ref_nonff_gap + ref_nonff_round,
            "reference_bytes_omitted": WINDOW - rounded,
            "reference_non_ff_bytes_omitted": ref_nonff_omitted,
            "fixed_length_cps_size_matches": rounded == WINDOW,
            "loader_partial_image_erase_semantics_known": False,
        },
        # Do not export either model, or splice old stock executable bytes into
        # gaps. A hash/count cannot establish a permissible physical write.
        "bootloader_prefix_included_in_models": False,
        "external_nor_included_in_models": False,
    }
    return result


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("elf", type=Path)
    parser.add_argument("stock_reference", type=Path)
    args = parser.parse_args(argv)
    try:
        report = assess(read_limited(args.elf, MAX_ELF), read_limited(args.stock_reference, WINDOW))
    except (OSError, LayoutError, ValueError) as error:
        print(json.dumps({"scope": "offline comparison only", "hardware_qualified": False,
                          "flash_authorized": False, "candidate_file_created": False,
                          "error": str(error) if isinstance(error, ValueError) else type(error).__name__},
                         indent=2))
        return 2
    print(json.dumps(report, indent=2))
    print("NO FLASH APPROVAL: these are hypothetical file-coverage counts only.", file=sys.stderr)
    return 0 if report["matches_documented_recovery_reference"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
