from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from trellis import encode, decode


class TrellisTests(unittest.TestCase):
    def test_every_short_received_word(self):
        checked = 0
        for steps in range(2, 7):
            code = [(encode(bits), list(bits)) for bits in product((0, 1), repeat=steps - 2)]
            for y in product(range(4), repeat=steps):
                expected = min((sum((a ^ b).bit_count() for a, b in zip(x, y)), bits)
                               for x, bits in code)
                self.assertEqual(decode(y), expected)
                checked += 1
        self.assertEqual(checked, 5456)

    def test_reject_malformed_input(self):
        with self.assertRaises(ValueError):
            encode([2])
        for y in ([0], [0, 4]):
            with self.assertRaises(ValueError):
                decode(y)
