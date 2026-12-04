class Svc:
    def __init__(self, v):
        self.v = v

    @classmethod
    def build(cls, cfg):
        return cls(cfg * 2)


def a(cfg):
    return b(cfg)


def b(cfg):
    return c(cfg)


def c(cfg):
    return Svc.build(cfg)
