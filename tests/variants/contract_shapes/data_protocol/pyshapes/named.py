from typing import Protocol


class _Named(Protocol):
    name: str


class Person:
    name: str = "a"


class Pet:
    name: str = "b"
