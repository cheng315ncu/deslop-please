import pytest

from probe_python.compute import total


def test_rejects_bad_input():
    with pytest.raises(ValueError):
        total("bad")
