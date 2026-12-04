class Account:
    def __init__(self, balance: int) -> None:
        self.balance = balance

    @classmethod
    def create(cls) -> "Account":
        return cls(0)

    def get_balance(self) -> int:
        return self.balance

    def value(self) -> int:
        return self.balance

    def total(self) -> int:
        return self.balance
