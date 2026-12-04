def first(table: dict, key: str):
    try:
        return table[key][0]
    except (KeyError, IndexError):
        return None
