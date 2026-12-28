"""Synthetic host tests for the image audit. No device or private file used."""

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


if __name__ == "__main__":
    unittest.main()
