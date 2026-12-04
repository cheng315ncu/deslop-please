import contextlib
import os


def forget(path: str) -> None:
    with contextlib.suppress(FileNotFoundError):
        os.remove(path)


def discard(path: str) -> None:
    try:
        os.remove(path)
    except FileNotFoundError:
        pass
