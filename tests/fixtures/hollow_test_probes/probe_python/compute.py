def total(raw):
    return int(raw) + 1


def send(notifier):
    notifier.notify("sent")
