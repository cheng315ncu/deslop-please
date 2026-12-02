def a(cfg):
    return b(cfg)


def b(cfg):
    def helper(cfg):
        return cfg

    return c(cfg)


def c(cfg):
    return d(cfg)


def d(cfg):
    return cfg * 2
