class Svc:
    @classmethod
    def build(cls, cfg, extra):
        return finish(extra, cfg)


def finish(extra, cfg):
    return cfg * 2 + extra


def a(cfg, extra):
    return b(cfg, extra)


def b(cfg, extra):
    return Svc.build(cfg, extra)
