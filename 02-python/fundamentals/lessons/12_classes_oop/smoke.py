"""Smoke: classes oop."""
class BankAccount:
    def __init__(self, owner, balance=0.0):
        self.owner = owner
        self._balance = float(balance)

    @property
    def balance(self):
        return self._balance

    def deposit(self, amount):
        if amount <= 0:
            raise ValueError("deposit must be positive")
        self._balance += amount

    def withdraw(self, amount):
        if amount <= 0:
            raise ValueError("withdraw must be positive")
        if amount > self._balance:
            raise ValueError("insufficient funds")
        self._balance -= amount

def main() -> None:
    a = BankAccount("Ada", 100)
    a.deposit(40)
    try:
        a.withdraw(200)
    except ValueError:
        pass
    assert a.balance == 140
    print("ok", a.balance)
if __name__ == "__main__":
    main()
