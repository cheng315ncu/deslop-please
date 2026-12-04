def bad(raw: str) -> int:
    try:
        return int(raw)
    except Exception:
        return 0


def nearest(raw: str) -> bool:
    try:
        int(raw)
    except ValueError:
        return False
    return True
