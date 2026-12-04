def reset():
    # set count
    count = 0
    return count


def reset_if(flag):
    count = 1
    if flag:
        # set count
        count = 0
    return count


def reset_late():
    # set count before the lock so readers never see a stale total
    count = 0
    return count
