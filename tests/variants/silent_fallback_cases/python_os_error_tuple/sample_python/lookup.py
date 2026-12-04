def snapshot_size(path):
    try:
        return path.stat().st_size
    except (OSError, ValueError):
        return 0
