from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from an_code import encode, decode, coded_add


class ArithmeticTests(unittest.TestCase):
    def test_all_pairs_and_single_bit_errors(self):
        for x in range(37):
            for y in range(37):
                got = coded_add(encode(x), encode(y))
                self.assertEqual(None if got is None else decode(got), x + y if x + y <= 36 else None)
            for i in range(8):
                self.assertIsNone(decode(encode(x) ^ (1 << i)))
        for x in (-1, 37):
            with self.assertRaises(ValueError):
                encode(x)
        self.assertIsNone(coded_add(1, 7))

    def test_confirm_counterexamples(self):
        self.assertEqual(decode(49 ^ 0b00100100), 3)
        self.assertIsNone(decode((encode(30) + encode(20)) % 256))
