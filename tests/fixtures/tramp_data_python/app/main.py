class Svc:
    @staticmethod
    def build(cfg):
        return finish(cfg)


def finish(cfg):
    return cfg * 2


def a(cfg):
    return b(cfg)


def b(cfg):
    return Svc.build(cfg)
