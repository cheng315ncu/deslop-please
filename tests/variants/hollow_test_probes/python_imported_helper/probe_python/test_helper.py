from probe_python.compute import total
from probe_python.helpers import assert_total


def test_checks_through_imported_helper():
    assert_total(total("1"), 2)
