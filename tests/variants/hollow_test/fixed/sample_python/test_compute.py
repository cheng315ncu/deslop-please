import unittest

from sample_python.compute import total


class Cases(unittest.TestCase):
    def test_compares_local_data(self) -> None:
        self.assertEqual(total("3"), 4)

    def test_checks_actual_behavior(self) -> None:
        with self.assertRaises(ValueError):
            total("bad")
