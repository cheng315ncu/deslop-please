from abc import ABC, abstractmethod


class Shape(ABC):
    @abstractmethod
    def width(self) -> int: ...

    @abstractmethod
    def height(self) -> int: ...

    @abstractmethod
    def depth(self) -> int: ...

    @abstractmethod
    def label(self) -> int: ...


class Square(Shape):
    def __init__(self) -> None:
        self.side = 1

    def width(self) -> int:
        return self.side

    def height(self) -> int:
        return self.side

    def depth(self) -> int:
        return self.side

    def label(self) -> int:
        return self.side
