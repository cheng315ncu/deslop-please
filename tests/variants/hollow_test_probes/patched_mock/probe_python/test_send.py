import unittest
from unittest.mock import patch

from probe_python.compute import send


class Sending(unittest.TestCase):
    @patch("probe_python.compute.Notifier")
    def test_send_notifies(self, notifier):
        send(notifier)
        notifier.notify.assert_called_once()
