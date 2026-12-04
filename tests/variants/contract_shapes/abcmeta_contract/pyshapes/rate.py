from abc import ABCMeta, abstractmethod


class _Rate(metaclass=ABCMeta):
    @abstractmethod
    def rate(self) -> int: ...


class Local(_Rate):
    def rate(self) -> int:
        return 1
