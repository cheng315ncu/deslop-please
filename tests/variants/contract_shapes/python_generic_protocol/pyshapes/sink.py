from typing import Protocol, TypeVar

T = TypeVar("T", contravariant=True)


class _Sink(Protocol[T]):
    def write(self, item: T) -> None: ...


class IntSink:
    def write(self, item: int) -> None:
        print(item)


class TextSink:
    def write(self, item: str) -> None:
        print(item)
