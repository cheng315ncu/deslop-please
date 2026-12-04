import unittest

from sample_python.compute import total


class Cases(unittest.TestCase):
    def test_compares_local_data(self) -> None:
        counts = [1, 2]
        self.assertEqual(len(counts), 2)

    def test_checks_actual_behavior(self) -> None:
        with self.assertRaises(ValueError):
            total("bad")
