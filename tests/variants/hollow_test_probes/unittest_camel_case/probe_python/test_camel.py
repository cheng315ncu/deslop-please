import unittest

from probe_python.compute import total


class Totals(unittest.TestCase):
    def testAddsOne(self):
        total("1")
