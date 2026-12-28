"""Synthetic tests for the read-only package coverage assessment."""
import contextlib
import io
import json
from pathlib import Path
import struct
import tempfile
import unittest

import audit_first_screen_package as package
import audit_uv98_image as audit
import check_elf as elf


def fixture():
    # 480-byte synthetic vector table, 8-byte code, 4-byte RAM initializer.
    # No stock instructions, device data or flashable file.
    data = bytearray(0x700)
    names = b"\x00.vector_table\x00.text\x00.data\x00.shstrtab\x00"
    data[0x400:0x400+len(names)] = names
    ident = b"\x7fELF\x01\x01\x01" + bytes(9)
    elf.ELF_HEADER.pack_into(data,0,ident,2,40,1,elf.DIAGNOSTIC_RESET,
                            52,0x500,0x05000000,52,32,3,40,5,4)
    for i, words in enumerate([
        (1,0x100,0x08002800,0x08002800,480,480,4,4),
        (1,0x300,0x08002AC0,0x08002AC0,8,8,5,4),
        (1,0x308,0x20000000,0x08002AC8,4,8,6,4),
    ]):
        elf.PROGRAM_HEADER.pack_into(data,52+i*32,*words)
    words = [elf.DIAGNOSTIC_MSP] + [
        0 if i in audit.RESERVED_VECTORS else elf.DIAGNOSTIC_RESET
        for i in range(1,120)
    ]
    struct.pack_into("<120I",data,0x100,*words)
    data[0x300:0x308] = b"\x00\xbf\xfe\xe7" * 2
    data[0x308:0x30c] = b"DATA"
    for i, words in enumerate([
        (0,)*10,
        (1,1,2,0x08002800,0x100,480,0,0,4,0),
        (15,1,6,0x08002AC0,0x300,8,0,0,4,0),
        (21,1,3,0x20000000,0x308,4,0,0,4,0),
        (27,3,0,0,0x400,len(names),0,0,1,0),
    ]):
        elf.SECTION_HEADER.pack_into(data,0x500+i*40,*words)
    stock = bytearray(b"\xff"*audit.WINDOW)
    stock[:480] = data[0x100:0x2e0]
    for index in (480,700,716,1023,1024,len(stock)-1):
        stock[index]=0
    return data,stock


class PackageTests(unittest.TestCase):
    def test_exact_gap_tail_and_short_rounding_counts(self):
        image, stock = fixture()
        original=(bytes(image),bytes(stock))
        r=package.assess(bytes(image),bytes(stock))
        self.assertEqual((bytes(image),bytes(stock)),original)
        self.assertEqual(r["file_backed_load_bytes"],492)
        self.assertEqual(r["highest_file_backed_offset_exclusive"],716)
        self.assertEqual(r["unlinked_gap_bytes_before_last_load"],224)
        self.assertEqual(r["reference_non_ff_in_unlinked_gaps"],2)
        self.assertEqual(r["reference_non_ff_in_unlinked_tail"],4)
        self.assertEqual(r["full_ff_model"]["reference_non_ff_bytes_replaced_outside_loads"],6)
        self.assertEqual(r["full_ff_model"]["packet_blocks_of_1024_model"],246)
        self.assertEqual(r["short_block_rounded_model"]["bytes"],1024)
        self.assertEqual(r["short_block_rounded_model"]["reference_non_ff_bytes_replaced_outside_loads"],4)
        self.assertEqual(r["short_block_rounded_model"]["reference_non_ff_bytes_omitted"],2)
        self.assertFalse(r["short_block_rounded_model"]["fixed_length_cps_size_matches"])
        self.assertEqual(r["linker_reserved_journal"]["reference_zero_bytes"],1)
        self.assertTrue(r["linker_reserved_journal"]["full_ff_model_would_cover"])

    def test_synthetic_reference_cannot_authorize_or_claim_known_recovery(self):
        image,stock=fixture()
        r=package.assess(bytes(image),bytes(stock))
        self.assertFalse(r["matches_documented_recovery_reference"])
        self.assertFalse(r["flash_authorized"])
        self.assertFalse(r["hardware_qualified"])
        self.assertFalse(r["physical_erase_boundaries_verified"])
        self.assertFalse(r["reference_is_target_mcu_readback"])
        self.assertFalse(r["candidate_file_created"])

    def test_rejects_bad_reference_size_and_short_vector_or_reserved_word(self):
        image,stock=fixture()
        with self.assertRaises(ValueError):
            package.assess(bytes(image),bytes(stock[:-1]))
        struct.pack_into("<I",image,0x100+7*4,elf.DIAGNOSTIC_RESET)
        with self.assertRaisesRegex(ValueError,"vector"):
            package.assess(bytes(image),bytes(stock))

    def test_explicit_rejection_of_load_inside_journal(self):
        image,stock=fixture()
        struct.pack_into("<I",image,116+12,package.JOURNAL_START)
        with self.assertRaisesRegex(ValueError,"journal"):
            package.assess(bytes(image),bytes(stock))

    def test_cli_writes_no_files_and_unknown_reference_is_not_a_pass(self):
        image,stock=fixture()
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); a=root/"input.elf"; b=root/"synthetic.bin"
            a.write_bytes(image); b.write_bytes(stock)
            with contextlib.redirect_stdout(io.StringIO()) as out, contextlib.redirect_stderr(io.StringIO()):
                code=package.main([str(a),str(b)])
            self.assertEqual(code,1)
            self.assertFalse(json.loads(out.getvalue())["candidate_file_created"])
            self.assertEqual(sorted(p.name for p in root.iterdir()),["input.elf","synthetic.bin"])
            self.assertEqual(a.read_bytes(),bytes(image))
            self.assertEqual(b.read_bytes(),bytes(stock))


if __name__=="__main__":
    unittest.main()
