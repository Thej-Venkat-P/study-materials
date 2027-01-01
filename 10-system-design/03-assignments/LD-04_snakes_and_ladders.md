# LD-04 · Snakes and ladders

**Combines:** low-level design [01 — class diagrams](../04-low-level-design/01_method_and_class_diagrams.ipynb), [02 — patterns](../04-low-level-design/02_patterns_in_interviews.ipynb) (section 9, pass things in) and [07 — chess](../04-low-level-design/07_chess.ipynb) (a larger game) · ~45 min · Level: Core · updated: 2027-01-02 · [how to use the assignments](assignments.md)

**Prompt.** Design the software for the board game *snakes and ladders*.

- The board has 100 squares in a row. Two to six players start beside the board and take turns with one dice.
- Who lands at the foot of a **ladder** climbs up to its top. Who lands on the head of a **snake** slides down to its tail.
- A **six** gives another roll in the same turn. But three sixes in one turn take everything back: the piece returns to the square where the turn began.
- The last square must be hit **exactly**. If the number is too high, the piece stays where it is. The first player on square 100 wins.
- The screen wants to show every step of a turn.

Out of scope for now: drawing the board, playing over the internet, a computer that decides (there is nothing to decide).

**Deliver** (the minutes are a suggestion):
- questions and a short list of requirements (5 min);
- a table of classes with their jobs, and a class diagram (8 min);
- code for one turn and the whole game (20 min);
- 4 to 6 tests without any luck in them (7 min);
- answers to two changes: *"a square on which you wait for one turn"* and *"play online"* (5 min).

## Rubric

Score yourself with the points table in section 1 of [lesson 01](../04-low-level-design/01_method_and_class_diagrams.ipynb). This list shows what to look for in this task.

**Basics**

- [ ] Snakes and ladders are the **same thing** in the code: a jump from one square to another.
- [ ] The board knows squares and jumps, and nothing about players.
- [ ] The rules for the last square and for the six are right.
- [ ] The game knows whose turn it is and stops after a win.

**Solid**

- [ ] The dice is passed in from outside, so a test can decide every roll.
- [ ] A turn returns what happened. There is no `print` inside the classes.
- [ ] An impossible board is refused when it is created, and not in the middle of a game.
- [ ] The third six also takes back a ladder that was climbed in the same turn.

**Strong**

- [ ] A turn is calculated first and written down afterwards. So "take everything back" needs no special code.
- [ ] Says what happens when two jumps touch each other, or asks.
- [ ] Doesn't build classes that have no job: no `Square` with 100 objects, no `Snake` and `Ladder` with the same code.
- [ ] Tests one turn exactly and many games with random rolls.

## Hints

<details><summary>Hint 1 — a nudge</summary>

What is the difference between a snake and a ladder for the program? Write both as a pair of numbers.
</details>

<details><summary>Hint 2 — luck in a test</summary>

You want to test "three sixes". How long would you have to wait with a real dice? What must the game receive, so that the test can say: first a six, then a six, then a six?
</details>

<details><summary>Hint 3 — taking a turn back</summary>

Ana stands on 1, rolls a six, climbs a ladder from 7 to 50, rolls a six, stands on 56, and rolls the third six. How do you get her back to 1? It's easy if the game still believes that she is on 1. When does the game have to learn the new place?
</details>

## Reference outline

<details><summary>Reference outline (open after your attempt)</summary>

**1. Questions and answers**

| Question | Answer here | What it decides |
|---|---|---|
| May a jump end where another one begins? | no, such a board is refused | no chains, so also no endless circles |
| Does a six give another roll if it was too high to move? | yes | the roll and the move are two different things |
| Does the third six move the piece first? | no, the whole turn is taken back | calculate first, write afterwards |
| Can two players stand on one square? | yes, nothing happens | positions are independent |
| Does the game go on for the second place? | no | one `winner` is enough |

**2. Objects**

| Word in the task | Becomes | Job in one sentence |
|---|---|---|
| board | class `Board` | its size, and where you are after stepping on a square |
| snake, ladder | one entry in a dictionary | from → to |
| square | a number | 0 means "still beside the board" |
| dice | a function without arguments that returns a number | real dice, or a list of numbers in a test |
| player | a text (the name) | has neither data nor rules here |
| turn | dataclass `Turn` | who, which rolls, which way |
| game | class `Game` | the rules, the positions, and whose turn it is |

Three words of the task become no class: square, snake and ladder. A class `Square` would be right if squares had different behaviour. That comes in section 6.

```mermaid
classDiagram
    class Game {
        +positions: dict
        +winner: str or None
        -order: queue of names
        -roll: function
        +play_turn() Turn
        -move(player) Turn
    }
    class Board {
        +size: int
        -jumps: dict
        +land(square) square
    }
    class Turn {
        player: str
        rolls: list of int
        path: list of squares
    }
    Game --> Board
    Game ..> Turn : returns
```

**3. One turn**

```mermaid
flowchart TD
    R["roll"] --> T{"third six?"}
    T -->|yes| B["back to the start<br/>of this turn"]
    T -->|no| F{"too far?"}
    F -->|yes| A{"was it a six?"}
    F -->|no| M["move, then follow<br/>a snake or a ladder"]
    M --> W{"last square?"}
    W -->|yes| V["won"]
    W -->|no| A
    A -->|yes| R
    A -->|no| N["next player"]
    B --> N
```

Draw this before you write the loop. The order of the questions matters: "third six?" comes before the move, and "last square?" before "was it a six?". Otherwise somebody who wins with a six would have to roll again.

**4. Code**

```python
from collections import deque
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass


class GameOver(Exception):
    """Somebody has already won."""


class Board:
    """Squares 1 to `size`. A jump leads from one square to another: up is a ladder, down is a snake."""

    def __init__(self, size: int, jumps: Mapping[int, int]) -> None:
        for start, end in jumps.items():
            if not (1 <= start < size and 1 <= end <= size and start != end):
                raise ValueError(f"impossible jump: {start} → {end}")
            if end in jumps:
                raise ValueError(f"{start} → {end} ends where another jump begins")
        self.size, self._jumps = size, dict(jumps)

    def land(self, square: int) -> int:
        """Where you really are after stepping on this square."""
        return self._jumps.get(square, square)


@dataclass(frozen=True)
class Turn:
    """What happened in one turn, for the screen, the log and the tests."""
    player: str
    rolls: tuple[int, ...]
    path: tuple[int, ...]                         # every square that was touched, the first and the last one included


class Game:
    """Knows the rules and whose turn it is."""

    def __init__(self, board: Board, players: Sequence[str], roll: Callable[[], int]) -> None:
        if not 2 <= len(players) <= 6 or len(set(players)) < len(players):
            raise ValueError("2 to 6 players with different names, please")
        self._board, self._roll = board, roll
        self._order = deque(players)              # the next player stands in front
        self.positions = dict.fromkeys(players, 0)                # 0: still beside the board
        self.winner: str | None = None

    def play_turn(self) -> Turn:
        if self.winner:
            raise GameOver(self.winner)
        player = self._order[0]
        turn = self._move(player)
        self.positions[player] = turn.path[-1]
        if turn.path[-1] == self._board.size:
            self.winner = player
        else:
            self._order.rotate(-1)
        return turn

    def _move(self, player: str) -> Turn:
        """Works out one turn, but changes nothing in the game."""
        start = square = self.positions[player]
        rolls, path = [], [start]
        while True:
            rolls.append(self._roll())
            if rolls == [6, 6, 6]:
                path.append(start)                # the third six in a row: everything back
                break
            if square + rolls[-1] <= self._board.size:            # otherwise too far: stay
                path.append(square + rolls[-1])
                square = self._board.land(path[-1])
                if square != path[-1]:
                    path.append(square)
            if rolls[-1] != 6 or square == self._board.size:
                break
        return Turn(player, tuple(rolls), tuple(path))
```

*Calculate first, write afterwards:* `_move` works with the local variable `square` and returns a `Turn`. Only `play_turn` changes `positions`. So the rule "everything back" is a single line, and the ladder from hint 3 needs no extra treatment. If the program stops with an error in the middle of a turn, the game is still in the state before it.

*The dice is a function.* The game calls `self._roll()` and doesn't care where the number comes from. In a real game it's `lambda: random.randint(1, 6)`, in a test the next number of a list. Two dice, or a dice with ten sides, need no change in `Game`.

*The queue:* the front player has the turn. `rotate(-1)` sends them to the end. An index with `% len(players)` does the same job, but it gets difficult as soon as somebody leaves the game.

**5. Tests**

```python
import random
from collections import Counter

JUMPS = {4: 25, 13: 46, 33: 49, 42: 63, 50: 69, 62: 81, 74: 92,           # ladders
         27: 5, 40: 3, 43: 18, 54: 31, 66: 45, 76: 58, 89: 53, 99: 41}    # snakes


def game_with(*rolls: int, size: int = 100, jumps: Mapping[int, int] = JUMPS, players: Sequence[str] = ("Ana", "Ben")) -> Game:
    return Game(Board(size, jumps), players, iter(rolls).__next__)        # the dice show exactly these numbers


def refused(error: type[Exception], call, *args, **names) -> bool:
    try:
        call(*args, **names)
    except error:
        return True
    return False


def test_steps_ladders_and_snakes():
    game = game_with(3, 4, 2, 2)
    paths = [game.play_turn().path for _ in range(4)]
    assert paths == [(0, 3), (0, 4, 25), (3, 5), (25, 27, 5)] and game.positions == {"Ana": 5, "Ben": 5}


def test_six_rolls_again():
    game = game_with(6, 2, 1)
    assert game.play_turn() == Turn("Ana", (6, 2), (0, 6, 8)) and game.play_turn().player == "Ben"


def test_three_sixes_take_everything_back():
    game = game_with(1, 1, 6, 6, 6, 1, jumps={7: 50})
    game.play_turn()
    game.play_turn()
    assert game.play_turn().path == (1, 7, 50, 56, 1) and game.positions["Ana"] == 1      # the ladder doesn't count either


def test_the_last_square_must_be_hit_exactly():
    game = game_with(5, 1, 6, 4, 1, 5, size=10, jumps={})
    assert [game.play_turn().path for _ in range(2)] == [(0, 5), (0, 1)]
    assert game.play_turn().path == (5, 9)        # the six is too far, but it still gives another roll
    assert game.play_turn().path == (1, 2) and game.winner is None
    assert game.play_turn().path == (9,)          # a five is too far


def test_winning_ends_the_game():
    game = game_with(4, 1, 6, size=10, jumps={})
    game.play_turn()
    game.play_turn()
    assert game.play_turn().path == (4, 10) and game.winner == "Ana"      # no extra roll after winning
    assert refused(GameOver, game.play_turn)


def test_bad_boards_and_players():
    for jumps in ({100: 5}, {5: 5}, {0: 9}, {5: 101}, {5: 20, 20: 3}):
        assert refused(ValueError, Board, 100, jumps)
    assert refused(ValueError, game_with, players=["Ana"]) and refused(ValueError, game_with, players=["Ana", "Ana"])


def test_random_games():
    rng = random.Random(42)
    for count in (2, 4, 6):
        names, wins, turns = [f"player {n}" for n in range(1, count + 1)], Counter(), 0
        for _ in range(3000):
            game = Game(Board(100, JUMPS), names, lambda: rng.randint(1, 6))
            while game.winner is None:
                game.play_turn()
                turns += 1
                assert not set(game.positions.values()) & set(JUMPS) and max(game.positions.values()) <= 100
            wins[game.winner] += 1
        print(f"{count} players: {turns / 3000 / count:4.1f} rounds on average, the first player wins {wins[names[0]] / 30:.0f} %")


for name, test in list(globals().items()):
    if name.startswith("test_"):
        test()
        print("passed:", name.removeprefix("test_").replace("_", " "))
```

```text
passed: steps ladders and snakes
passed: six rolls again
passed: three sixes take everything back
passed: the last square must be hit exactly
passed: winning ends the game
passed: bad boards and players
2 players: 29.6 rounds on average, the first player wins 50 %
4 players: 20.7 rounds on average, the first player wins 26 %
6 players: 17.6 rounds on average, the first player wins 18 %
passed: random games
```

`game_with(6, 2, 1)` is a game in which the dice show 6, 2, 1. So each rule can be tested with a path that you can check with a finger on the board.

The last test plays 9,000 games and checks after each turn that nobody stands on the head of a snake, at the foot of a ladder, or behind square 100. And it answers a question: **is it an advantage to begin?** With two players it's hardly visible here, because 3,000 games leave an uncertainty of about two percentage points. In 80,000 games the first player won 50.9 %. With six players it was 18.4 % instead of the fair 16.7 %.

**6. The task changes**

| Wish | What changes | What stays |
|---|---|---|
| "wait for one turn" | the game remembers who has to wait, and `play_turn` passes over them. The board must say more than a number: `land` returns an *effect* (question 2) | dice, `Turn`, order |
| two dice | another function; "a six" must be explained anew, for example "two equal numbers" | nearly everything |
| other house rules (begin only with a six, no extra roll) | a dataclass `Rules` with these switches, as in [LD-02](LD-02_library.md) | `Board`, `Turn` |
| play online | the server holds the `Game` and rolls the dice. The devices send only "I roll" and receive the `Turn` | all classes: none of them knows a screen |
| somebody leaves | remove the name from the queue and from `positions`; one player left wins | `_move` |

**7. Trade-offs**

| Decision | Alternative | When you would switch |
|---|---|---|
| one dictionary for snakes and ladders | classes `Snake` and `Ladder` | if they behave differently, for example a snake that sleeps after each bite |
| refuse boards with chains | follow chains until the end | if the board needs them; then check for circles when it is created |
| a player is a name | a class `Player` | as soon as there are colours, points or a computer player |
| `Turn` is returned | inform listeners (observer) | if several parts want to know: screen, sound, statistics |
</details>

## Follow-up questions

**Q1. Two friends play online, and one of them gets three sixes suspiciously rarely. How do you make the game fair, and how can players check it?**

<details><summary>Answer</summary>

The dice must be rolled on the server. A device that reports "I have a five" can report anything. The server also checks that the right player asks, and that a request which is sent twice doesn't roll twice, so each request carries the number of the turn. To let players check the *server*, it can commit itself before the game: it chooses a secret random start value (a *seed*), and publishes its hash. After the game it publishes the seed. Everybody can calculate the hash and all the rolls again. If the players add random numbers of their own to the seed, the server can't choose a seed that it likes. The program must use a cryptographic random generator here, because the numbers of a normal one can be predicted from earlier ones.
</details>

**Q2. Ten new kinds of squares are planned: wait, roll again, swap places with the leader … Where do they go?**

<details><summary>Answer</summary>

Not into a long `if` chain in `_move`. Now squares have different behaviour, so each kind gets an object with one method, for example `apply(state, player)` which returns the changed state. The board has a dictionary from square to effect, and an ordinary square has none. A jump is one of these effects. This is the strategy pattern. The difficult part is the order and the limits: may an effect lead to a square with another effect? I'd allow exactly one effect per landing, as now, so that no circle can arise. And because "swap with the leader" touches two players, an effect must receive all positions, not only one square.
</details>

**Q3. The product team wants to watch a finished game again, and to continue an interrupted one. What do you store?**

<details><summary>Answer</summary>

The start and the list of rolls: board, names in their order, and for each turn the numbers. The game has no other source of luck, so the same rolls always give the same game. For watching, I play them again with a dice that reads from the list, as in my tests. For continuing, I play the list to its end and then switch to the real dice. That is small, and it's a complete log if somebody complains. The danger: if we change a rule later, old games come out differently. So I also store the version of the rules, or the finished `Turn` objects, which contain the whole way.
</details>

## More practice

- [LeetCode 909 — Snakes and Ladders](https://leetcode.com/problems/snakes-and-ladders/) (Medium) — the other question about this game: the smallest number of rolls. A breadth-first search, see [DSA lesson 14](../../08-dsa/14_graphs_fundamentals.ipynb).
- [LeetCode 1275 — Find Winner on a Tic Tac Toe Game](https://leetcode.com/problems/find-winner-on-a-tic-tac-toe-game/) (Easy) — turns, a winner, and a game that can end without one.
- [Wikipedia — Snakes and ladders](https://en.wikipedia.org/wiki/Snakes_and_ladders) — the Indian origin of the game, and its description as a Markov chain.
- [07 — Chess](../04-low-level-design/07_chess.ipynb) — a game in which the pieces have rules of their own.
