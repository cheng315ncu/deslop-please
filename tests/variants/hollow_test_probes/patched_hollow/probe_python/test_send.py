import unittest
from unittest.mock import patch

from probe_python.compute import send


class Sending(unittest.TestCase):
    @patch("probe_python.compute.Notifier")
    def test_send_without_checking(self, notifier):
        send(notifier)
