# café: this comment is Latin-1, not UTF-8
def load(path: str):
    try:
        return open(path).read()
    except Exception:
        return ""
