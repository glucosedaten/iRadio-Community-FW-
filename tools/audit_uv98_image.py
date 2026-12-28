#!/usr/bin/env python3
"""Read-only UV-98 Plus candidate image audit; never a flash approval.

Reuses the existing ELF layout validator. Compares locally provided bytes only,
without creating an image, opening a serial port, running code, or accessing
hardware. The application base and block size remain related-board hypotheses.
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys

from check_elf import FLASH_START, FLASH_END, PROFILES, LayoutError, check_layout

WINDOW = FLASH_END - FLASH_START
BLOCK = 1024  # Observed host packet size, NOT a proven erase granularity.
MAX_ELF = 64 * 1024 * 1024


def audit(elf: bytes, candidate: bytes, reference: bytes | None = None,
          *, profile: str = "stage0") -> dict:
    layout = check_layout(elf, profile=profile)
    if not 0 < len(candidate) <= WINDOW:
        raise ValueError("Candidate is empty or outside the provisional image window")
    if reference is not None and len(reference) != WINDOW:
        raise ValueError("Reference must be an application BIN of the exact provisional window size")
    # This mask denotes ELF file-backed loads, including initialization data
    # stored in program Flash for RAM. It does NOT denote safe physical writes.
    covered = bytearray(len(candidate))
    highest = 0
    mismatched = 0
    loads = []
    for segment in layout["load_segments"]:
        count = segment["file_bytes"]
        if not count:
            continue
        physical = int(segment["physical_address"], 16)
        start = physical - FLASH_START
        end = start + count
        if start < 0 or end > len(candidate):
            raise ValueError("Candidate does not contain every file-backed ELF load")
        source = segment["file_offset"]
        mismatched += sum(a != b for a, b in zip(
            candidate[start:end], elf[source:source + count]))
        covered[start:end] = b"\x01" * count
        highest = max(highest, end)
        loads.append({"offset": start, "bytes": count})

    unbacked = [i for i, marker in enumerate(covered) if not marker]
    padded = ((len(candidate) + BLOCK - 1) // BLOCK) * BLOCK
    result = {
        "schema_version": 1,
        "scope": "offline ELF/BIN byte comparison only; provisional related-board mapping",
        "layout_profile": profile,
        "hardware_qualified": False,
        "flash_authorized": False,
        "device_accessed": False,
        "elf_sha256": hashlib.sha256(elf).hexdigest(),
        "candidate_sha256": hashlib.sha256(candidate).hexdigest(),
        "candidate_bytes": len(candidate),
        "nominal_application_window_bytes": WINDOW,
        "elf_file_backed_bytes": sum(covered),
        "file_backed_ranges_relative_to_image": loads,
        "highest_file_backed_offset_exclusive": highest,
        "linked_byte_mismatches": mismatched,
        "linked_bytes_match": mismatched == 0,
        "candidate_bytes_not_backed_by_elf": len(unbacked),
        "candidate_unbacked_not_ff": sum(candidate[i] != 0xff for i in unbacked),
        "candidate_bytes_after_last_load": len(candidate) - highest,
        "window_bytes_absent_from_candidate": WINDOW - len(candidate),
        "host_1024_byte_rounding_model_bytes": padded,
        "host_1024_byte_rounding_model_extra_bytes": padded - len(candidate),
        "physical_erase_or_write_ranges_verified": False,
        "reference_comparison_available": reference is not None,
        "reference_changed_bytes_outside_elf_loads_in_candidate": None,
        "reference_bytes_not_represented_in_candidate": None,
    }
    if reference is not None:
        result["reference_changed_bytes_outside_elf_loads_in_candidate"] = sum(
            candidate[i] != reference[i] for i in unbacked)
        result["reference_bytes_not_represented_in_candidate"] = WINDOW - len(candidate)
    # No raw reference bytes, filenames, or reference hash are emitted.
    return result


def read_limited(path: Path, limit: int) -> bytes:
    # Read at most limit + 1; never infer type from file extension alone.
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError("Input exceeds the audit size limit")
    return data


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("elf", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--reference", type=Path,
                        help="Optional exact-length STOCK APPLICATION BIN; not a NOR backup")
    parser.add_argument("--profile", choices=PROFILES, default="stage0")
    args = parser.parse_args(argv)
    try:
        report = audit(
            read_limited(args.elf, MAX_ELF),
            read_limited(args.candidate, WINDOW),
            None if args.reference is None else read_limited(args.reference, WINDOW),
            profile=args.profile,
        )
    except (OSError, LayoutError, ValueError) as error:
        print(json.dumps({"scope": "offline comparison only",
                          "hardware_qualified": False, "flash_authorized": False,
                          "error": type(error).__name__,
                          "message": str(error) if isinstance(error, ValueError) else "Cannot read input"},
                         indent=2))
        return 2
    print(json.dumps(report, indent=2))
    print("NO FLASH APPROVAL: linked byte equality does not prove memory preservation.",
          file=sys.stderr)
    return 0 if report["linked_bytes_match"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
