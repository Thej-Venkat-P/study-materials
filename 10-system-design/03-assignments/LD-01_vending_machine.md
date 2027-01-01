# LD-01 · Vending machine

**Combines:** low-level design [01 — class diagrams](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02 — patterns](../04-low-level-design/02_patterns_in_interviews.ipynb) and [03 — parking lot](../04-low-level-design/03_parking_lot.ipynb) · ~45 min · Level: Core · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design the software of a vending machine for snacks and drinks.

- The machine has numbered **slots** (A1, A2, B1 …). Each slot holds one kind of product, with a price and a count.
- A customer inserts **coins** of 10, 20, 50 cents, 1 euro and 2 euros, types the code of a slot, and gets the product and the **change**.
- The customer may **cancel** at any time before the product comes out, and gets the money back.
- The machine gives change only from coins that it really has. If it can't give the exact change, it doesn't sell.
- A product can get **stuck**. A sensor tells the software whether something fell down. The customer never pays for a product that didn't fall.

Out of scope for now: cards, banknotes, refilling, a display. Expect at least one of them as a change at the end.

**Deliver** (the minutes are a suggestion):
- questions and a short list of requirements (5 min);
- a table of classes, each with its job in one sentence, and a class diagram (10 min);
- code for the complete way from the coin to the product and the change (20 min);
- 4 to 6 tests, at least half of them for refusals (5 min);
- answers to two changes of the task: *"customers want to pay by card"* and *"every second drink costs half"* (5 min).

## Rubric

Score yourself with the points table in section 1 of [lesson 01](../04-low-level-design/01_method_and_class_diagrams.ipynb). This list shows what to look for in this task.

**Basics**

- [ ] Money is a whole number of cents. There is no `float`.
- [ ] Each refusal has a name: unknown slot, sold out, not enough money, no change, wrong coin, stuck.
- [ ] The coins in the machine are counted **by kind**, not only as a sum.
- [ ] The hardware (motor, coin outlet) is behind an interface, so the tests need no machine.

**Solid**

- [ ] A refusal changes nothing: the customer keeps the credit and can choose something else.
- [ ] The change is calculated **before** the motor turns.
- [ ] The numbers (stock, coins) change only **after** the sensor has seen the product fall.
- [ ] The change calculation finds a way if there is one. "Largest coin first" alone isn't enough.

**Strong**

- [ ] Says who owns the inserted coins until the sale, and keeps them apart.
- [ ] Explains why the State pattern is or isn't worth it here.
- [ ] Tests the sentence "money never appears or disappears" after every step of a random run.
- [ ] Names the classes that a card payment would change before changing them.

## Hints

<details><summary>Hint 1 — a nudge</summary>

Write down the three numbers that change in a sale: the credit, the stock of the slot, the coins of the machine. At which moment is each of them allowed to change? What does the customer see if the program stops one line earlier?
</details>

<details><summary>Hint 2 — the change</summary>

The machine must give back 60 cents. It has one coin of 50 and three coins of 20. What does "largest coin first" do? What would you do by hand?
</details>

<details><summary>Hint 3 — the order of a sale</summary>

Divide the method into three parts: questions that can say no; the one step in the real world that can fail; the new numbers. Nothing from the third part may happen in the first two.
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Questions and answers**

| Question | Answer here | What it decides |
|---|---|---|
| May inserted coins be used as change? | yes | the calculation gets both: the machine's coins and the inserted ones |
| What if the exact change isn't possible? | no sale, the credit stays | a refusal with a name, before the motor turns |
| Can the customer buy twice with one credit? | no: after a sale, the rest is paid out | after each sale the credit is 0 |
| What happens if a product is stuck? | the credit stays, and the slot is blocked until somebody repairs it | the slot has a flag `works` |
| Is there a highest credit? | 10 euros | limits what the machine must be able to give back |

**2. Objects**

| Word in the task | Becomes | Job in one sentence |
|---|---|---|
| machine | class `VendingMachine` | accepts coins, sells, cancels |
| slot | dataclass `Slot` | product, price, count, and whether it works |
| coins | `Counter` from value to number | no class: counting is all they do |
| change | function `make_change` | finds coins for an exact amount, or says that there is no way |
| motor, sensor, outlet | protocol `Hardware` | the border to the real world |
| customer | nothing | calls the methods |

```mermaid
classDiagram
    class VendingMachine {
        -slots: dict~str, Slot~
        -box: Counter
        -inserted: Counter
        +credit: int
        +insert(coin)
        +choose(code)
        +cancel()
    }
    class Slot {
        product: str
        price: int
        count: int
        works: bool
    }
    class Hardware {
        <<interface>>
        push_out(code) bool
        pay_out(coins)
    }
    class make_change {
        <<function>>
        make_change(cents, box) Counter
    }
    VendingMachine "1" *-- "many" Slot
    VendingMachine --> Hardware
    VendingMachine ..> make_change
```

The machine has two stores of coins. `box` belongs to the owner. `inserted` still belongs to the **customer**. So `cancel` is simple, and it gives back the same coins.

**3. Code**

```python
from collections import Counter
from dataclasses import dataclass
from typing import Protocol

COINS = (200, 100, 50, 20, 10)                    # cents, the largest first


class VendingError(Exception):
    """Parent of everything that the machine refuses."""


class BadCoin(VendingError): ...
class UnknownSlot(VendingError): ...
class SoldOut(VendingError): ...
class NotEnoughMoney(VendingError): ...
class NoChange(VendingError): ...
class Stuck(VendingError): ...


def value(coins: Counter[int]) -> int:
    return sum(coin * count for coin, count in coins.items())


def make_change(cents: int, box: Counter[int], kinds: tuple[int, ...] = COINS) -> Counter[int] | None:
    """Coins from the box that are worth exactly `cents`; None if there is no way."""
    if cents == 0:
        return Counter()
    if not kinds:
        return None
    coin, *smaller = kinds
    for count in range(min(cents // coin, box[coin]), -1, -1):      # as many as possible first, then one less …
        rest = make_change(cents - count * coin, box, tuple(smaller))
        if rest is not None:
            return rest + Counter({coin: count})
    return None


@dataclass
class Slot:
    product: str
    price: int
    count: int
    works: bool = True


class Hardware(Protocol):
    def push_out(self, code: str) -> bool: ...    # False: the sensor saw nothing fall
    def pay_out(self, coins: Counter[int]) -> None: ...


class VendingMachine:
    def __init__(self, slots: dict[str, Slot], box: Counter[int], hardware: Hardware, max_credit: int = 1000) -> None:
        self._slots, self._box, self._hardware, self._max_credit = slots, box, hardware, max_credit
        self._inserted: Counter[int] = Counter()  # these coins still belong to the customer

    @property
    def credit(self) -> int:
        return value(self._inserted)

    def insert(self, coin: int) -> None:
        if coin not in COINS or self.credit + coin > self._max_credit:
            raise BadCoin(coin)
        self._inserted[coin] += 1

    def cancel(self) -> None:
        coins, self._inserted = self._inserted, Counter()
        self._hardware.pay_out(coins)

    def choose(self, code: str) -> None:
        slot = self._slots.get(code)              # first all questions …
        if slot is None:
            raise UnknownSlot(code)
        if slot.count == 0 or not slot.works:
            raise SoldOut(code)
        if self.credit < slot.price:
            raise NotEnoughMoney(slot.price - self.credit)
        change = make_change(self.credit - slot.price, self._box + self._inserted)
        if change is None:
            raise NoChange(self.credit - slot.price)
        if not self._hardware.push_out(code):     # … then the one step that can fail …
            slot.works = False
            raise Stuck(code)
        slot.count -= 1                           # … and only now the numbers
        self._box = self._box + self._inserted - change
        self._inserted = Counter()
        self._hardware.pay_out(change)
```

*The change.* `make_change` takes as many large coins as possible. If the rest can't be paid, it goes back and takes one large coin less. This is [backtracking](../../08-dsa/10_recursion_and_backtracking.ipynb). For 60 cents from one 50 and three 20s, it tries the 50 first, can't pay the last 10, and then finds 20 + 20 + 20. We compared 20,000 random cases with a slow method that tries all sums. In about 1 % of the cases that have a solution, "largest coin first" alone finds none ([greedy algorithms](../../08-dsa/19_greedy_algorithms.ipynb) has more about this trap). That's rare enough to survive every demo.

*The sale.* `choose` has three parts, in this order:

```mermaid
flowchart TD
    A["choose(code)"] --> Q{"slot known? in stock?<br/>enough money? change possible?"}
    Q -- "no" --> R["refuse, nothing changes"]
    Q -- "yes" --> M["motor turns"]
    M --> S{"did something fall?"}
    S -- "no" --> T["block the slot<br/>the credit stays"]
    S -- "yes" --> N["count − 1<br/>coins into the box<br/>pay out the change"]
```

If you swap the last two parts and the product gets stuck, you need code that takes everything back. In this order there is nothing to take back.

**4. Tests**

The hardware is a class that writes down what it was asked to do.

```python
import random


class FakeHardware:
    def __init__(self) -> None:
        self.stuck: set[str] = set()
        self.fell: list[str] = []
        self.paid: list[Counter[int]] = []

    def push_out(self, code: str) -> bool:
        if code in self.stuck:
            return False
        self.fell.append(code)
        return True

    def pay_out(self, coins: Counter[int]) -> None:
        self.paid.append(coins)


def machine_with(box: dict[int, int], credit: tuple[int, ...] = ()) -> tuple[VendingMachine, FakeHardware]:
    hardware = FakeHardware()
    slots = {"A1": Slot("water", 140, 2), "A2": Slot("nuts", 250, 1), "B1": Slot("gum", 70, 0)}
    machine = VendingMachine(slots, Counter(box), hardware)
    for coin in credit:
        machine.insert(coin)
    return machine, hardware


def refused(error: type[VendingError], call, *args) -> bool:
    try:
        call(*args)
    except error:
        return True
    return False


def test_sale_with_change():
    machine, hardware = machine_with({20: 3, 10: 1}, credit=(200,))
    machine.choose("A1")
    assert hardware.fell == ["A1"] and hardware.paid == [{20: 3}] and machine.credit == 0


def test_largest_coin_first_is_not_enough():
    assert make_change(60, Counter({50: 1, 20: 3})) == {20: 3}


def test_refusals_change_nothing():
    machine, hardware = machine_with({50: 1}, credit=(200,))
    assert refused(NoChange, machine.choose, "A1") and refused(NotEnoughMoney, machine.choose, "A2")
    assert refused(SoldOut, machine.choose, "B1") and refused(UnknownSlot, machine.choose, "Z9") and refused(BadCoin, machine.insert, 5)
    machine.cancel()
    assert hardware.fell == [] and hardware.paid == [{200: 1}]


def test_stuck_product_costs_nothing():
    machine, hardware = machine_with({20: 3}, credit=(200,))
    hardware.stuck.add("A1")
    assert refused(Stuck, machine.choose, "A1") and machine.credit == 200
    assert refused(SoldOut, machine.choose, "A1")           # nobody else gets trapped by this slot


def test_money_never_appears_or_disappears():
    rng, prices = random.Random(42), {"A1": 140, "A2": 250, "B1": 70}
    results = Counter()
    for _ in range(300):
        machine, hardware = machine_with({coin: rng.randint(0, 3) for coin in COINS})
        start, put_in = value(machine._box), 0
        for _ in range(30):
            try:
                action = rng.choice(["insert", "insert", "insert", "choose", "cancel"])
                if action == "insert":
                    coin = rng.choice(COINS)
                    machine.insert(coin)
                    put_in += coin
                elif action == "choose":
                    machine.choose(rng.choice(list(prices)))
                else:
                    machine.cancel()
                results[action] += 1
            except VendingError as error:
                results[type(error).__name__] += 1
            earned = sum(prices[code] for code in hardware.fell)
            assert value(machine._box) == start + earned
            assert put_in == machine.credit + earned + sum(map(value, hardware.paid))
    print(dict(results))


for name, test in list(globals().items()):
    if name.startswith("test_"):
        test()
        print("passed:", name.removeprefix("test_").replace("_", " "))
```

```text
passed: sale with change
passed: largest coin first is not enough
passed: refusals change nothing
passed: stuck product costs nothing
{'insert': 5353, 'cancel': 1787, 'NotEnoughMoney': 806, 'SoldOut': 711, 'BadCoin': 28, 'choose': 265, 'NoChange': 50}
passed: money never appears or disappears
```

The last test makes 9,000 random steps and checks two sentences after each one. First: the coins of the owner are the coins from the start plus the prices of all products that fell. Second: what customers put in is their credit, plus the prices, plus what was paid out. The printed line shows that all important refusals really happened. `UnknownSlot` and `Stuck` have tests of their own.

**5. Why no State pattern?**

Many solutions on the internet use four classes: `IdleState`, `HasMoneyState`, `DispensingState`, `SoldOutState`. Look at the table of what may happen:

| | credit is 0 | credit above 0 |
|---|---|---|
| `insert` | more credit | more credit |
| `choose` | refused: not enough money | sale, or a refusal |
| `cancel` | pays out nothing | pays out the coins |

There is hardly a difference between the columns, and the state can be read from a number that we have anyway. A second copy of it could be wrong. "Sold out" belongs to a slot, not to the machine. The pattern becomes useful when the states really differ: for example with a service mode, a mode without network, or a motor that runs in the background while buttons are pressed. Then use one enum field and a table of allowed steps ([lesson 02](../04-low-level-design/02_patterns_in_interviews.ipynb), section 2).

**6. The task changes**

| Wish | What changes | What stays |
|---|---|---|
| pay by card | a protocol `Payment` with three methods: *covers this price?*, *take it*, *give everything back*. The coins move into the class `CoinPayment`, together with `make_change`. `CardPayment` **reserves** the amount before the motor turns, and **collects** it after the product fell | the three parts of `choose`, `Slot`, `Hardware` |
| every second drink costs half | a function `price(slot, already_sold)` is passed in, like the price rules of the [parking lot](../04-low-level-design/03_parking_lot.ipynb) | everything else; `slot.price` is the normal price |
| a message when a slot is empty | a list of functions that are called after a sale (observer) | the sale itself; a listener that fails must not stop it |
| refill and take money out | two methods for the operator, both only possible while the credit is 0 | the methods for customers |

**7. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| refuse if the exact change is impossible | ask "keep the rest as credit?" | if the owner prefers sales to simple rules |
| try coin combinations | a table of reachable sums ([dynamic programming](../../08-dsa/20_dynamic_programming_fundamentals.ipynb)) | many kinds of coins and large amounts, or if you need the **fewest** coins: our method doesn't promise that |
| block a stuck slot at once | try the motor a second time | if the sensor often misses a product; but then a customer may get two |
</details>

## Follow-up questions

**Q1. The power fails after the product fell and before the numbers change. What is wrong afterwards, and how do you repair it?**

<details><summary>Answer</summary>

The stock is one too high, the inserted coins count as credit, and the next person could cancel and take them. The repair is a small log in permanent memory. Before the motor turns, write "sale started: A1, credit 200". After the numbers have changed, write "done". If the machine starts and finds a sale without "done", it doesn't know whether the product fell. So it must decide by a rule, for example: keep the coins, block the slot, and report it to the operator. It's the same problem as a card payment without an answer in [DP-05](DP-05_ticket_booking_ticketmaster.md).
</details>

**Q2. When should the lamp "exact change only" be on?**

<details><summary>Answer</summary>

When a normal customer would probably be refused. I calculate it after each sale: for every price, and for every single coin that is larger than the price, is `make_change` possible? If one answer is no, the lamp goes on. That's a few dozen calls. It's a hint and no guarantee, because people can also pay with many coins. So `choose` must still check.
</details>

**Q3. Coins, buttons and a service connection arrive in different threads. What changes?**

<details><summary>Answer</summary>

All public methods need the same lock, because "check the credit, then sell" must be one step. But the motor needs some seconds, and the lock would be held all that time. A coin that falls in meanwhile would wait, and after the sale it would be a new credit. That's acceptable. A button must not wait, otherwise it starts a second sale seconds later. So I add a flag `busy`: it's set under the lock before the motor turns, and `choose` refuses at once while it's set. Here a real state has appeared.
</details>

## More practice

- [LeetCode 2241 — Design an ATM Machine](https://leetcode.com/problems/design-an-atm-machine/) (Medium) — pay out with a limited number of banknotes. There the rule *is* "largest first, otherwise refuse": read it carefully and compare.
- [LeetCode 322 — Coin Change](https://leetcode.com/problems/coin-change/) (Medium) — the fewest coins if you have as many as you like.
- [Low-level design 05 — Splitwise](../04-low-level-design/05_expense_sharing_splitwise.ipynb) — more about money that must add up.
- [Python documentation — Counter](https://docs.python.org/3/library/collections.html#collections.Counter) — adding and subtracting; note what happens to zero and negative counts.
