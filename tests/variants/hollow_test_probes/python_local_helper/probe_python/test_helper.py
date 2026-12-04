from probe_python.compute import total


def check(got):
    assert got == 2


def test_checks_through_helper():
    check(total("1"))
