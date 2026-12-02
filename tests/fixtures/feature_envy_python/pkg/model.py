from pkg.dto import Dto


class Model:
    def __init__(self, total, spread):
        self.total = total
        self.spread = spread

    @classmethod
    def from_dto(cls, d: Dto):
        return cls(d.a + d.b, d.c - d.d)
