def bad(raw: str) -> None:
    try:
        int(raw)
    except Exception:
        pass


def nearest(raw: str) -> int:
    try:
        return int(raw)
    except ValueError as cause:
        raise ValueError("could not read") from cause
