# LD-02 · Library

**Combines:** low-level design [01 — class diagrams](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02 — patterns](../04-low-level-design/02_patterns_in_interviews.ipynb) and [06 — ticket booking](../04-low-level-design/06_ticket_booking_with_threads.ipynb) (holds that end) · ~60 min · Level: Core · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design the software of a public library.

- The library owns books, often several copies of the same title.
- A member may have **3 loans** at the same time, each for **21 days**. A loan can be renewed for another 21 days, unless somebody else is waiting for the title.
- Whoever is late pays 20 cents per day, at most 10 euros per book. A member with an overdue book can't borrow anything new.
- If all copies are lent, a member can **reserve** the title. When a copy comes back, it is put aside for the first person in the queue, for 3 days. If this person doesn't come, it's the next one's turn.

Out of scope for now: search, paying the fine, several branches, e-books.

**Deliver** (the minutes are a suggestion):
- questions and a short list of requirements (5 min);
- a table of classes with their jobs, and a class diagram (10 min);
- code for lending, giving back and reserving (30 min);
- 5 to 7 tests, and one sentence that must be true after every action (10 min);
- answers to two changes: *"we lend e-books too"* and *"send a message when a book is ready"* (5 min).

## Rubric

Score yourself with the points table in section 1 of [lesson 01](../04-low-level-design/01_method_and_class_diagrams.ipynb). This list shows what to look for in this task.

**Basics**

- [ ] A **title** and a **copy** are two different things. A loan is about a copy, a reservation is about a title.
- [ ] A loan knows the copy, the member and the day on which it ends.
- [ ] The day of today comes from outside, so a test can wait 22 days in no time.
- [ ] Each refusal has a name.

**Solid**

- [ ] A copy that comes back goes to the first person in the queue, and nobody else can take it from the shelf.
- [ ] A reservation that wasn't fetched ends, and the next person gets the copy.
- [ ] The fine is calculated when the book comes back. It isn't a number that somebody increases every night.
- [ ] Renewing is refused if somebody waits.

**Strong**

- [ ] The rule "nobody waits while a copy is free" is kept in **one** place, and a test checks it after every action.
- [ ] The state of a copy isn't stored twice.
- [ ] Limits and prices are data that can be exchanged, not numbers in the code.
- [ ] Says what must happen although nobody calls a method: the message to the next person in the queue.

## Hints

<details><summary>Hint 1 — a nudge</summary>

The library has three copies of "Emma". Ana has one at home. Which object knows that it's late? What exactly does Ben reserve: one of the three books, or any of them?
</details>

<details><summary>Hint 2 — where can a copy be?</summary>

Draw the states of one copy and the arrows between them. There are only three states. Which arrow is taken without any action of a person?
</details>

<details><summary>Hint 3 — one promise</summary>

Write down the sentence: "Nobody waits for a title while a copy of it stands on the shelf." Which events could break it? Instead of repairing it in each of these places, can one method make it true again?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Questions and answers**

| Question | Answer here | What it decides |
|---|---|---|
| Does one reserve a title or a certain copy? | a title | the queue belongs to the title |
| Can I reserve a title that is on the shelf? | no, just take it | a queue exists only if no copy is free |
| From which day on does a fine count? | from the day after the last day | 21 days later is still free |
| May a member with an overdue book fetch a reserved one? | no; after 3 days the next person gets it | `lend` checks the member first |
| Who sends the messages? | later, somebody else | our classes only have to know *when* |

**2. Objects**

| Word in the task | Becomes | Job in one sentence |
|---|---|---|
| library | class `Library` | lends, takes back, and keeps the queues |
| title, book | a text (`isbn`) | the lists of copies and the queues are sorted by it |
| copy | a text (the number on the sticker) | the thing that is carried home |
| loan | dataclass `Loan` | which copy, who, until when |
| book put aside | dataclass `Aside` | for whom, until when |
| limits, prices | dataclass `Rules` | numbers that the library may change |
| member | a text | in our task, a member has no data |
| fine | nothing | calculated when a copy comes back |

The most common mistake in this task is a single class `Book` with a field `is_lent`. With two copies of one title it breaks down. The name for the pair is *title and copy*, in other systems *product and item* or *film and show*.

```mermaid
classDiagram
    class Library {
        -copies: dict~title, copies~
        -loans: dict~copy, Loan~
        -aside: dict~copy, Aside~
        -waiting: dict~title, queue~
        +lend(member, isbn) Loan
        +give_back(copy) fine
        +reserve(member, isbn) place
        +renew(copy) Loan
        -tidy(isbn)
    }
    class Loan {
        copy, isbn, member: str
        due: date
    }
    class Aside {
        member: str
        until: date
    }
    class Rules {
        days, max_loans, pickup_days: int
        fine_per_day, max_fine: int
    }
    Library "1" *-- "many" Loan
    Library "1" *-- "many" Aside
    Library --> Rules
```

**3. Where can a copy be?**

```mermaid
stateDiagram-v2
    [*] --> Shelf: new copy
    Shelf --> Lent: lend
    Lent --> Shelf: give back, nobody waits
    Lent --> Aside: give back, somebody waits
    Aside --> Lent: the right person comes
    Aside --> Aside: 3 days are over, next person
    Aside --> Shelf: 3 days are over, nobody waits
```

We don't store this state as a field. A copy is *lent* if it has an entry in `loans`, *put aside* if it has one in `aside`, and otherwise on the *shelf*. A field `state` beside the two dictionaries would be a second copy of the same fact, and one day they would disagree.

**4. Code**

```python
from collections import defaultdict, deque
from collections.abc import Callable
from dataclasses import dataclass
from datetime import date, timedelta


class LibraryError(Exception):
    """Parent of everything that the library refuses."""


class UnknownTitle(LibraryError): ...
class NotLent(LibraryError): ...
class TooManyLoans(LibraryError): ...
class HasOverdue(LibraryError): ...
class NoCopyFree(LibraryError): ...
class TakeItNow(LibraryError): ...                # no reservation needed: a copy is free
class AlreadyYours(LibraryError): ...
class SomebodyWaits(LibraryError): ...


@dataclass(frozen=True)
class Loan:
    copy: str                                     # the number on the sticker of this one book
    isbn: str                                     # the title
    member: str
    due: date


@dataclass(frozen=True)
class Aside:
    member: str
    until: date                                   # the last day on which the member can fetch it


@dataclass(frozen=True)
class Rules:
    days: int = 21
    max_loans: int = 3
    pickup_days: int = 3
    fine_per_day: int = 20                        # cents
    max_fine: int = 1000


class Library:
    def __init__(self, today: Callable[[], date], rules: Rules = Rules()) -> None:
        self._today, self._rules = today, rules
        self._copies: dict[str, list[str]] = {}                         # title → its copies
        self._loans: dict[str, Loan] = {}                               # copy → loan
        self._aside: dict[str, Aside] = {}                              # copy → for whom
        self._waiting: dict[str, deque[str]] = defaultdict(deque)       # title → members, the first one first

    def add_copy(self, isbn: str, copy: str) -> None:
        self._copies.setdefault(isbn, []).append(copy)
        self._tidy(isbn)

    def lend(self, member: str, isbn: str) -> Loan:
        self._tidy(isbn)
        mine = self._loans_of(member)
        if any(loan.due < self._today() for loan in mine):
            raise HasOverdue(member)
        if len(mine) >= self._rules.max_loans:
            raise TooManyLoans(member)
        copy = self._kept_for(member, isbn) or self._on_shelf(isbn)
        if copy is None:
            raise NoCopyFree(isbn)
        self._aside.pop(copy, None)
        loan = self._loans[copy] = Loan(copy, isbn, member, self._today() + timedelta(self._rules.days))
        return loan

    def give_back(self, copy: str) -> int:
        """Returns the fine in cents."""
        if copy not in self._loans:
            raise NotLent(copy)
        loan = self._loans.pop(copy)
        self._tidy(loan.isbn)
        days_late = max(0, (self._today() - loan.due).days)
        return min(days_late * self._rules.fine_per_day, self._rules.max_fine)

    def reserve(self, member: str, isbn: str) -> int:
        """Returns the place in the queue, starting with 1."""
        self._tidy(isbn)
        has_it = any(loan.isbn == isbn for loan in self._loans_of(member))
        if has_it or member in self._waiting[isbn] or self._kept_for(member, isbn):
            raise AlreadyYours(isbn)
        if self._on_shelf(isbn):
            raise TakeItNow(isbn)
        self._waiting[isbn].append(member)
        return len(self._waiting[isbn])

    def renew(self, copy: str) -> Loan:
        if copy not in self._loans:
            raise NotLent(copy)
        loan = self._loans[copy]
        if loan.due < self._today():
            raise HasOverdue(loan.member)
        if self._waiting[loan.isbn]:
            raise SomebodyWaits(loan.isbn)
        self._loans[copy] = Loan(copy, loan.isbn, loan.member, self._today() + timedelta(self._rules.days))
        return self._loans[copy]

    def _tidy(self, isbn: str) -> None:
        """Keeps one promise: nobody waits for a title while a copy of it stands on the shelf."""
        if isbn not in self._copies:
            raise UnknownTitle(isbn)
        for copy in self._copies[isbn]:
            if copy in self._aside and self._aside[copy].until < self._today():
                del self._aside[copy]                                   # not fetched in time
            if self._waiting[isbn] and copy not in self._loans and copy not in self._aside:
                self._aside[copy] = Aside(self._waiting[isbn].popleft(), self._today() + timedelta(self._rules.pickup_days))

    def _on_shelf(self, isbn: str) -> str | None:
        return next((c for c in self._copies[isbn] if c not in self._loans and c not in self._aside), None)

    def _kept_for(self, member: str, isbn: str) -> str | None:
        return next((c for c in self._copies[isbn] if c in self._aside and self._aside[c].member == member), None)

    def _loans_of(self, member: str) -> list[Loan]:
        return [loan for loan in self._loans.values() if loan.member == member]
```

*The method `_tidy`* is the centre. A copy can become free in three ways: it comes back, it's new, or somebody didn't fetch it. In all three cases the same thing must happen, so one method does it. Every public method that needs the order calls it first. This is the idea of [ticket booking](../04-low-level-design/06_ticket_booking_with_threads.ipynb): a hold that is over doesn't need a timer. It's enough to look at the calendar before the next decision.

*The fine* isn't stored while the book is away. As long as Ana keeps it, the amount changes every day by itself, and a number that changes by itself should be calculated.

*Costs:* `_loans_of` looks at all loans. That's fine for an interview and for some thousand loans. If it gets slow, add a dictionary from member to loans, or use a database with an index.

**5. Tests**

```python
import random
from collections import Counter


class FakeCalendar:
    def __init__(self) -> None:
        self.day = date(2027, 3, 1)

    def __call__(self) -> date:
        return self.day

    def wait(self, days: int) -> None:
        self.day += timedelta(days)


def library_with(**copies: int) -> tuple[Library, FakeCalendar]:
    calendar = FakeCalendar()
    library = Library(calendar)
    for isbn, count in copies.items():
        for n in range(1, count + 1):
            library.add_copy(isbn, f"{isbn}-{n}")
    return library, calendar


def refused(error: type[LibraryError], call, *args) -> bool:
    try:
        call(*args)
    except error:
        return True
    return False


def test_two_copies_of_one_title():
    library, _ = library_with(emma=2)
    assert {library.lend("Ana", "emma").copy, library.lend("Ben", "emma").copy} == {"emma-1", "emma-2"}
    assert refused(NoCopyFree, library.lend, "Cem", "emma") and refused(UnknownTitle, library.lend, "Cem", "dune")


def test_fine_starts_on_the_day_after():
    library, calendar = library_with(emma=1)
    for days, fine in ((21, 0), (22, 20), (400, 1000)):
        library.lend("Ana", "emma")
        calendar.wait(days)
        assert library.give_back("emma-1") == fine
    assert refused(NotLent, library.give_back, "emma-1")


def test_returned_copy_goes_to_the_first_in_the_queue():
    library, _ = library_with(emma=1)
    library.lend("Ana", "emma")
    assert library.reserve("Ben", "emma") == 1 and library.reserve("Cem", "emma") == 2
    assert refused(SomebodyWaits, library.renew, "emma-1")
    library.give_back("emma-1")
    assert refused(NoCopyFree, library.lend, "Cem", "emma") and library.lend("Ben", "emma").copy == "emma-1"


def test_not_fetched_in_time():
    library, calendar = library_with(emma=1)
    library.lend("Ana", "emma")
    library.reserve("Ben", "emma")
    library.reserve("Cem", "emma")
    library.give_back("emma-1")
    calendar.wait(4)                              # Ben had three days
    assert refused(NoCopyFree, library.lend, "Ben", "emma") and library.lend("Cem", "emma").member == "Cem"


def test_limits_of_a_member():
    library, calendar = library_with(a=1, b=1, c=1, d=1)
    for isbn in "abc":
        library.lend("Ana", isbn)
    assert refused(TooManyLoans, library.lend, "Ana", "d") and refused(TakeItNow, library.reserve, "Ben", "d")
    calendar.wait(22)
    library.give_back("a-1")
    assert refused(HasOverdue, library.lend, "Ana", "a") and refused(HasOverdue, library.renew, "b-1")


def check_rules(library: Library) -> None:
    for isbn, copies in library._copies.items():
        library._tidy(isbn)
        waiting = library._waiting[isbn]
        assert not (waiting and library._on_shelf(isbn)), "somebody waits although a copy is free"
        assert len(set(waiting)) == len(waiting), "somebody waits twice"
        assert not any(c in library._loans and c in library._aside for c in copies), "a copy is at two places"
    assert all(count <= 3 for count in Counter(loan.member for loan in library._loans.values()).values())


def test_random_actions_keep_the_rules():
    rng, results = random.Random(42), Counter()
    library, calendar = library_with(a=1, b=2, c=3, d=1)
    for _ in range(4000):
        action = rng.choice(["lend", "lend", "give_back", "reserve", "renew", "wait"])
        member, isbn = rng.choice(["Ana", "Ben", "Cem", "Dina", "Eli", "Fay"]), rng.choice("abcd")
        try:
            if action == "wait":
                calendar.wait(rng.randint(0, 3))
            elif action in ("lend", "reserve"):
                getattr(library, action)(member, isbn)
            else:
                getattr(library, action)(f"{isbn}-1")
            results[action] += 1
        except LibraryError as error:
            results[type(error).__name__] += 1
        check_rules(library)
    print(dict(results.most_common()))


for name, test in list(globals().items()):
    if name.startswith("test_"):
        test()
        print("passed:", name.removeprefix("test_").replace("_", " "))
```

```text
passed: two copies of one title
passed: fine starts on the day after
passed: returned copy goes to the first in the queue
passed: not fetched in time
passed: limits of a member
{'NotLent': 741, 'wait': 674, 'HasOverdue': 646, 'NoCopyFree': 415, 'lend': 282, 'give_back': 277, 'reserve': 274, 'AlreadyYours': 214, 'TakeItNow': 211, 'renew': 135, 'SomebodyWaits': 119, 'TooManyLoans': 12}
passed: random actions keep the rules
```

`check_rules` contains the promise from hint 3. The random test runs 4,000 actions, and the printed line proves that it reached every refusal except `UnknownTitle`, which the first test covers. So the rules were really tested at their borders.

**6. The task changes**

| Wish | What changes | What stays |
|---|---|---|
| e-books | a licence is a copy: "we may lend this file 5 times at once" means five copies. But nobody gives an e-book back, so the loan ends by itself: `_tidy` also removes loans of e-books whose last day is over | `lend`, `reserve`, the queue |
| message "your book is ready" | `_tidy` reports each new `Aside` to a list of functions (observer). **And** a job must call `_tidy` for every title each morning. Otherwise the next person hears nothing until somebody happens to ask for this title | all rules |
| students may keep 10 books for 42 days | `rules_for(member)` instead of one `Rules` object | everything that reads the rules |
| several branches | a copy has a place, and a new state "on the way" appears between `give_back` and `Aside` | titles, queues, loans |

**7. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| `Library` does everything | a class per title, with its copies and its queue | if titles get their own rules; then `_tidy`, `_on_shelf` and `_kept_for` move there |
| members and titles are texts | classes `Member` and `Title` | as soon as they have data or rules, for example an address or an age limit |
| a loan is replaced when it's renewed | change `due` in the object | never mind in memory; for a history, keep old loans and mark them as ended |
| look at the calendar before each decision | a timer for each reserved copy | if something must happen at the exact moment |
</details>

## Follow-up questions

**Q1. Two desks lend the last copy at the same moment. Where can it go wrong, and how do you prevent it in a database?**

<details><summary>Answer</summary>

In memory, both threads could find the same free copy before one of them writes the loan. One lock around each public method solves it. In a database I let a rule of the table decide. The table `loans` has a column `returned_on`, and a *partial unique index* allows only one row per copy in which it is empty. The second desk gets an error, looks for another copy, or says that none is free. So the guard works even if a programmer forgets the lock.
</details>

**Q2. Where would you put the search by author and title words?**

<details><summary>Answer</summary>

Not into `Library`. Searching is about descriptions, lending is about copies, and they change for different reasons. I add a class `Catalogue` that knows for each ISBN the title, the authors and the words, with a dictionary from word to ISBNs (an *inverted index*, [lesson 17](../01-fundamentals/17_search_systems.md)). It returns ISBNs, and the library says how many copies are free. The two classes only share the ISBN.
</details>

**Q3. Ana says: "I gave the book back last week, and you still want money." What does your design lack?**

<details><summary>Answer</summary>

A memory. My loans disappear when the book comes back, so I can't show who did what and when. I'd never delete a loan but give it an end day, the desk, and the fine as it was calculated on that day. The fine itself becomes an entry in a list of payments and debts, as in [Splitwise](../04-low-level-design/05_expense_sharing_splitwise.ipynb): "fine for copy emma-1: 1.40", later "paid: 1.40", or "cancelled by Ben, reason: our mistake". Then the sum is always explainable.
</details>

## More practice

- [LeetCode 1912 — Design Movie Rental System](https://leetcode.com/problems/design-movie-rental-system/) (Hard) — copies in many shops, rent and drop, with fast questions for the cheapest one.
- [LeetCode 1845 — Seat Reservation Manager](https://leetcode.com/problems/seat-reservation-manager/) (Medium) — give out the smallest free number and take numbers back.
- [PostgreSQL documentation — Partial indexes](https://www.postgresql.org/docs/current/indexes-partial.html) — the unique rule of question 1; example 11.3 is nearly the same case.
- [LD-01 — Vending machine](LD-01_vending_machine.md) — if you want a smaller task first.
