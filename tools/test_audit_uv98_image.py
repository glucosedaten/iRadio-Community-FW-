"""Synthetic host tests for the image audit. No device or private file used."""

import struct
import unittest

import audit_uv98_image as audit
from test_check_elf import fixture


def image():
    elf = bytes(fixture())
    # Existing fixture has 8 vector + 8 text + 4 RAM-init file-backed bytes.
    return elf, elf[0x100:0x114]


class ImageAuditTests(unittest.TestCase):
    def test_short_candidate_is_not_a_flash_approval(self):
        elf, candidate = image()
        report = audit.audit(elf, candidate)
        self.assertTrue(report["linked_bytes_match"])
        self.assertEqual(report["elf_file_backed_bytes"], 20)
        self.assertEqual(report["candidate_bytes_not_backed_by_elf"], 0)
        self.assertEqual(report["host_1024_byte_rounding_model_bytes"], 1024)
        self.assertEqual(report["window_bytes_absent_from_candidate"], audit.WINDOW - 20)
        self.assertFalse(report["physical_erase_or_write_ranges_verified"])
        self.assertFalse(report["flash_authorized"])

    def test_full_ff_padding_may_replace_unmapped_reference_bytes(self):
        elf, head = image()
        candidate = head + b"\xff" * (audit.WINDOW - len(head))
        reference = head + b"\x00" + b"\xff" * (audit.WINDOW - len(head) - 1)
        report = audit.audit(elf, candidate, reference)
        self.assertTrue(report["linked_bytes_match"])
        self.assertEqual(report["candidate_unbacked_not_ff"], 0)
        self.assertEqual(report["reference_changed_bytes_outside_elf_loads_in_candidate"], 1)
        self.assertFalse(report["flash_authorized"])

    def test_reference_cannot_silently_hide_absent_tail(self):
        elf, head = image()
        reference = head + b"\x00" * (audit.WINDOW - len(head))
        report = audit.audit(elf, head, reference)
        self.assertEqual(report["reference_changed_bytes_outside_elf_loads_in_candidate"], 0)
        self.assertEqual(report["reference_bytes_not_represented_in_candidate"], audit.WINDOW - 20)
        self.assertFalse(report["flash_authorized"])

    def test_linked_byte_mismatch_is_detected(self):
        elf, candidate = image()
        modified = bytearray(candidate)
        modified[-1] ^= 1
        report = audit.audit(elf, bytes(modified))
        self.assertEqual(report["linked_byte_mismatches"], 1)
        self.assertFalse(report["linked_bytes_match"])

    def test_truncation_oversize_and_wrong_reference_rejected(self):
        elf, candidate = image()
        for bad in (b"", candidate[:-1], bytes(audit.WINDOW + 1)):
            with self.subTest(length=len(bad)), self.assertRaises(ValueError):
                audit.audit(elf, bad)
        with self.assertRaises(ValueError):
            audit.audit(elf, candidate, bytes(4 * 1024 * 1024))


class VectorContractTests(unittest.TestCase):
    @staticmethod
    def vectors():
        # Synthetic address pattern; no stock instructions or private bytes.
        target = audit.FLASH_START + audit.VECTOR_BYTES
        words = [audit.RAM_END] + [
            0 if i in audit.RESERVED_VECTORS else target | 1
            for i in range(1, audit.VECTOR_WORDS)
        ]
        return bytearray(struct.pack(f"<{audit.VECTOR_WORDS}I", *words) + b"\x00\xbf\x00\xbf")

    def test_short_fixture_is_not_full_vector_contract(self):
        elf, candidate = image()
        report = audit.audit(elf, candidate)["candidate_vector_contract"]
        self.assertFalse(report["complete_reference_shape_checked"])
        self.assertFalse(report["matches_reference_shape"])
        self.assertFalse(report["flash_authorized"])

    def test_full_vector_shape_and_reference_bounds_are_distinct(self):
        candidate = self.vectors()
        start = audit.FLASH_START + audit.VECTOR_BYTES
        linked = audit.vector_contract(candidate, audit.VECTOR_BYTES, [(start, start + 4)])
        self.assertTrue(linked["matches_reference_shape"])
        self.assertTrue(linked["executable_segment_membership_checked"])
        self.assertFalse(linked["reset_matches_observed_stock_entry"])
        ref = audit.vector_contract(candidate, audit.VECTOR_BYTES)
        self.assertTrue(ref["matches_reference_shape"])
        self.assertFalse(ref["executable_segment_membership_checked"])
        self.assertFalse(ref["hardware_qualified"])
        self.assertFalse(ref["flash_authorized"])

    def test_reserved_missing_even_vector_and_outside_exec_fail(self):
        candidate = self.vectors()
        start = audit.FLASH_START + audit.VECTOR_BYTES
        for index, value in [(7, start | 1), (2, 0), (3, start),
                             (4, audit.FLASH_START | 1), (5, (start + 2) | 1)]:
            struct.pack_into("<I", candidate, index * 4, value)
        report = audit.vector_contract(candidate, audit.VECTOR_BYTES, [(start, start + 2)])
        self.assertFalse(report["matches_reference_shape"])
        self.assertEqual(report["nonzero_reserved_indices"], [7])
        self.assertEqual(report["missing_active_indices"], [2])
        self.assertEqual(report["invalid_target_indices"], [3, 4])
        self.assertEqual(report["outside_executable_segment_indices"], [5])

    def test_wrong_msp_truncated_and_different_length_fail(self):
        candidate = self.vectors()
        struct.pack_into("<I", candidate, 0, audit.RAM_END + 8)
        self.assertFalse(audit.vector_contract(candidate, audit.VECTOR_BYTES)["matches_reference_shape"])
        self.assertFalse(audit.vector_contract(candidate[:479], audit.VECTOR_BYTES)["complete_reference_shape_checked"])
        self.assertFalse(audit.vector_contract(candidate, 8)["complete_reference_shape_checked"])


if __name__ == "__main__":
    unittest.main()
