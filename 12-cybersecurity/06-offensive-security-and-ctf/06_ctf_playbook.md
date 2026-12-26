# CTF playbook — the categories, a method for being stuck, and how to practise fairly

**12 · Cybersecurity › Offensive security and CTF · Lesson 06** · ~75 min · Level: Core · Prerequisites: [Ethics, law and rules of engagement](01_ethics_law_and_rules_of_engagement.md), [Reconnaissance and enumeration](02_reconnaissance_and_enumeration.ipynb) · updated: 2026-12-27

> **The rule:** test only systems that you own or for which you have explicit written permission. A capture-the-flag game (CTF) *is* that permission — the organisers built the challenges to be broken, inside their scope and their rules. The skills are the same ones attackers use, which is exactly why you practise them where it is legal. The [ethics lesson](01_ethics_law_and_rules_of_engagement.md) sets the boundary.

## What you'll learn

- Recognise the main CTF **categories** and what each one asks of you, with a tiny solved example of each.
- Build a small **toolkit** so you are not searching for a tool mid-challenge.
- Work a **method for being stuck** instead of staring, and climb a **hint ladder** that keeps the puzzle intact.
- Read other people's **write-ups** to learn, without spoiling the challenge you are on.
- Keep a **write-up** of your own, from a template, so a solve teaches you twice.
- Plan **team play and time** for a 24-hour event, find events on **CTFtime**, and play by the rules.
- Say honestly what CTFs **do and don't** prepare you for.

## Big picture

A CTF is a game where you solve security puzzles and each solution is a short string called a **flag**, usually in the form `flag{...}`. You submit the flag for points. The challenges are deliberately vulnerable and entirely legal to attack — a sealed playground with the real tools.

There are two shapes. In a **jeopardy** CTF (by far the most common) a board lists challenges by category and point value; you solve whichever you like, in any order. In an **attack–defence** CTF each team runs the same vulnerable services and must patch their own copy while exploiting everyone else's, live. This lesson is about jeopardy play, which is where you learn.

| | A CTF challenge | A real engagement |
|---|---|---|
| Scope | one small, self-contained puzzle | a whole system, messy and alive |
| Goal | find the flag | find and *report* risk, then help fix it |
| Permission | built in: you are meant to break it | a signed contract and a defined scope |
| Noise | none; everything on the board is solvable | mostly dead ends; much of it is not a bug |
| Reward | points, fast feedback | a safer system, slowly |

**Running example of this section.** The *Lakeside Library's* two-person IT team practises on a CTF most months. It is the cheapest security training they have: it sharpens exactly the eyes they need to look at their own kiosk, logs and website. The worked examples below are the kind of small challenges they warm up on.

Why bother, as a defender or a developer? Because solving a thing teaches you how it breaks in a way that reading never will. After you have pulled one flag out of an SQL-injectable form, you never write that form the same way again.

## 1. The categories, one small example each

Most jeopardy boards use a handful of categories. Here is each one with a tiny challenge solved using only tools from this track. They are warm-ups, not hard problems — the point is to recognise the *shape*.

```mermaid
flowchart LR
    C["A CTF challenge"]
    C --> W["web: a site with a flaw"]
    C --> R["crypto: a broken or misused cipher"]
    C --> V["rev: read a binary's logic"]
    C --> P["pwn: make a binary misbehave"]
    C --> F["forensics: find data in a file or capture"]
    C --> O["osint: find it in public sources"]
    C --> M["misc: encodings, scripting, puzzles"]
```

**Web.** A form, a cookie or a URL that trusts the user too much. The classic is SQL injection — input spliced straight into a query. Using an in-memory database (the full story is in the [injection lesson](../03-web-application-security/02_injection.ipynb)):

```python
import sqlite3
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE members (name, note)")
db.execute("INSERT INTO members VALUES ('mochi', 'flag{one_quote_reads_every_row}')")

def lookup(name):
    q = "SELECT note FROM members WHERE name = '%s'" % name   # vulnerable: spliced in
    return db.execute(q).fetchall()

print(lookup("nobody"))          # []
print(lookup("' OR '1'='1"))     # the injection
```
```text
[]
[('flag{one_quote_reads_every_row}',)]
```
The single quote closes the string, `OR '1'='1'` makes the condition always true, and every row comes back. The fix is a parameterised query — never build SQL by hand.

**Crypto.** A cipher used wrongly. Here a flag was XOR-ed with a single repeating byte and base64-encoded. One byte has only 256 possibilities, so you try them all and keep the result that starts with `flag{` (the ideas are in the [hashes and randomness](../02-cryptography/01_hashes_macs_and_randomness.ipynb) and [symmetric encryption](../02-cryptography/02_symmetric_encryption.ipynb) lessons):

```python
import base64
data = base64.b64decode("JC4jJTktLCcdIDs2Jx06LTAdKzEdLC02HScsITA7MjYrLSw/")
for k in range(256):
    guess = bytes(b ^ k for b in data)
    if guess.startswith(b"flag{"):
        print(hex(k), guess.decode())
```
```text
0x42 flag{one_byte_xor_is_not_encryption}
```
A known or guessable piece of the plaintext — here the `flag{` prefix — is the lever that breaks weak crypto.

**Reverse engineering (rev).** Read a program's logic without the source. The [previous lesson](05_reverse_engineering_and_binary_exploitation_intro.md) did exactly this: the `gate` binary checks a code one character at a time, and the expected characters sit in the disassembly as `cmp` immediates:

```text
  cmp al,0x4c      ; 'L'
  cmp al,0x49      ; 'I'
  cmp al,0x42      ; 'B'
  cmp al,0x2d      ; '-'
  cmp al,0x32      ; '2'
  cmp al,0x36      ; '6'
```
Read the hex as ASCII and the code is `LIB-26` — recovered from the instructions, never stored as text.

**Binary exploitation (pwn).** Make a program do something it shouldn't. Again from the [previous lesson](05_reverse_engineering_and_binary_exploitation_intro.md): `kiosk` copies a name into a 16-byte buffer with no length check, so a 40-byte filler plus the address of a hidden `vault()` function overwrites the return address and runs it:

```text
./kiosk "$(python3 -c 'import sys; sys.stdout.buffer.write(b"A"*40 + b"\x66\x11\x40")')"
flag{lakeside_remembers_every_byte}
```
No injected code, no tricks — one overflow into one existing function.

**Forensics.** Find data hidden in a file or a network capture. The first move is always `file` (what is this really?) and `strings` (what readable text is inside?). A file can claim to be a photo but carry a flag after the image ends:

```python
blob = b"\x89PNG\r\n\x1a\n" + b"\x00"*32 + b"IEND\xaeB`\x82" + b"flag{look_past_the_end_marker}"
print(blob[:4])                            # magic bytes
end = blob.index(b"IEND") + 8
print(blob[end:].decode())                 # anything appended after the real end
```
```text
b'\x89PNG'
flag{look_past_the_end_marker}
```
The magic bytes `\x89PNG` say it is a PNG; the flag was stapled on after the `IEND` marker, where a viewer stops but a reader doesn't. (The [forensics lesson](04_forensics_and_steganography_for_ctf.ipynb) goes further, into metadata and packet captures.)

**OSINT** (open-source intelligence). Find the answer in public sources, contacting nothing. The [reconnaissance lesson](02_reconnaissance_and_enumeration.ipynb) showed that certificate transparency logs make every host name public. Filtering a log for names that were never meant for visitors:

```python
ct_log = [{"names": ["lakeside-library.example", "www.lakeside-library.example"]},     # two made-up log entries
          {"names": ["admin.lakeside-library.example"]}]
public = {"lakeside-library.example", "www.lakeside-library.example"}
for entry in ct_log:
    for name in entry["names"]:
        if name not in public:
            print("worth a look:", name)
```
```text
worth a look: admin.lakeside-library.example
```
The finding is the hidden admin host — and no packet was ever sent to it.

**Misc.** Everything else: layered encodings, scripting puzzles, small programming tasks. The staple is peeling encodings until text appears. This one is base64 wrapped around ROT13:

```python
import base64, codecs
s = base64.b64decode("c3ludHtjcnJ5X3JpcmVsX3lubHJlfQ==").decode()
print(s)                        # still scrambled
print(codecs.decode(s, "rot13"))
```
```text
synt{crry_rirel_ynlre}
flag{peel_every_layer}
```
When a string looks almost readable, you are usually one more decode away.

## 2. A toolkit by category

Have these ready before the event, so you spend the time thinking, not installing. Everything here is free and, where it matters, already in this course's labs.

| Category | Reach for | From this track |
|---|---|---|
| Web | browser dev tools, an intercepting proxy, `curl` | [web security](../03-web-application-security/01_web_security_model.ipynb), [injection](../03-web-application-security/02_injection.ipynb) |
| Crypto | Python with `base64`, `hashlib`, a bignum calculator | [cryptography section](../02-cryptography/01_hashes_macs_and_randomness.ipynb) |
| Rev | `file`, `strings`, `objdump`, a disassembler, `gdb` | [reverse engineering intro](05_reverse_engineering_and_binary_exploitation_intro.md) |
| Pwn | `gdb`, `readelf`, Python to build inputs | [reverse engineering intro](05_reverse_engineering_and_binary_exploitation_intro.md), [memory safety](../04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md) |
| Forensics | `file`, `strings`, `xxd`, an image/metadata viewer, a packet reader | [lesson 04](04_forensics_and_steganography_for_ctf.ipynb) |
| OSINT | a search engine, certificate-transparency search, public archives | [reconnaissance](02_reconnaissance_and_enumeration.ipynb) |
| Misc | a scratch Python shell, an encoding reference | the whole track |

Two habits matter more than any tool. Keep a **scratch folder per challenge** (the files you downloaded, the inputs you tried, your notes). And treat everything the challenge gives you as **untrusted data** — open unknown binaries only inside a throwaway container with no network, as the workbench does.

## 3. A method for being stuck

Being stuck is the normal state of a CTF; the skill is having a routine for it instead of staring. Work down this ladder, and only move to the next rung when the current one is exhausted:

1. **Re-read the prompt, word by word.** The title, the hint and the filename are often the clue. "We left the back door open" is pointing at something.
2. **Enumerate everything.** List every file, every endpoint, every parameter, every string. `file` and `strings` on every download. You cannot use what you have not seen.
3. **Name the category and the likely bug.** A `.pcap` is forensics; a login form is probably injection or auth; a tiny binary is rev or pwn. That narrows the tools.
4. **Shrink the problem.** Solve a smaller version. Can you decode *one* layer? Reach *one* page you shouldn't? Each small win is information.
5. **Change the representation.** Hex, base64, ASCII, an image, a graph. Many puzzles are obvious in one form and invisible in another.
6. **Step away.** Ten minutes on another challenge, or a walk, breaks the fixation that keeps you re-reading the same wrong idea.
7. **Climb the hint ladder** (next section) only when the above is spent — and in order, so you keep as much of the puzzle as you can.

Write down what you have ruled out as you go. Half of being stuck is forgetting what you already tried.

## 4. Learning from write-ups without spoiling the puzzle

A **write-up** is someone's account of how they solved a challenge. They are the best way to learn — and the fastest way to waste a challenge if you read the answer at the first sign of difficulty. The trick is a **hint ladder**: take the smallest nudge that unsticks you, then go back to solving.

- **During the event:** use the organisers' hints first (often worth a few points), then teammates, then only the *category* of the technique — not the solution. Resist searching the exact prompt.
- **After the event:** read write-ups generously. For every challenge you *did* solve, read someone else's to find a faster path. For every one you *didn't*, read the solution, then **redo it yourself from a blank page** — understanding you cannot reproduce is not yet yours.
- **Respect the author's wishes.** Some platforms ask you not to publish solutions at all so the challenges stay useful for the next person — [pwn.college](https://pwn.college/), for instance, asks learners not to post write-ups. Honour that.

A good personal rule: a hint may tell you *where to look*, never *what you will find*.

## 5. A write-up template, and a filled example

Writing up a solve forces you to understand it, and your past write-ups become your own reference. Keep it short and reproducible. A template:

```text
Challenge:  <name>  (category, points)
Files:      <what you were given>
Recon:      <what you noticed first>
Idea:       <the hypothesis that worked, and why>
Solution:   <exact steps / commands / script>
Flag:       flag{...}
Lesson:     <the one thing to remember next time>
```

Filled in, for the `rev` warm-up from section 1:

```text
Challenge:  Staff Gate  (rev, 100)
Files:      gate  (64-bit ELF, not stripped)
Recon:      `strings gate` showed nothing useful. `file` said dynamically linked, with symbols.
Idea:       The code is checked character by character, so the expected bytes are in the
            instructions as cmp immediates. No need to brute-force.
Solution:   objdump -d -M intel gate, read the cmp operands in check_code:
            0x4c 0x49 0x42 0x2d 0x32 0x36  ->  L I B - 2 6
            ./gate LIB-26  ->  "Access granted."
Flag:       LIB-26   (this toy prints no flag{...}; the code itself is the answer)
Lesson:     Absence from `strings` proves nothing; read the comparisons.
```

Notice it records the **dead end** (`strings` found nothing) as well as the win. The next person — including you in six months — needs both.

## 6. Team play and time management for a 24-hour event

A weekend CTF rewards organisation as much as skill. For a small team over 24 hours:

- **Split by category, not by challenge.** Let each person own the categories they are best at; they build momentum instead of context-switching. Pair up on the hard ones.
- **Share state in one place.** A shared document or chat channel with a line per challenge — who is on it, status, notes, partial findings. Nothing wastes a team like two people quietly solving the same thing.
- **Grab the easy points first.** Sort the board by points; clear the cheap challenges in each category early. They warm you up and the score keeps the team moving.
- **Time-box.** No one challenge should swallow hours while easier points sit untouched. Set a limit, note where you stopped, move on, and come back with fresh eyes.
- **Sleep in shifts.** A 24-hour event is not won in a single sprint at 04:00. Tired mistakes cost more than the hours they buy.
- **Stop chasing a challenge nobody has solved** near the end; bank the ones you can.

A rough rhythm: a fast first pass for the easy flags, a long middle on the medium ones split by strength, and a final hour to submit everything you have and write quick notes for the ones you nearly had.

## 7. Finding events, and playing fairly

[CTFtime](https://ctftime.org/) is the shared calendar of the CTF world: upcoming events, team rankings, and an archive of write-ups after each event. Look for online events whose own description says that they are for beginners. Year-round practice sites are gentler than a timed weekend — this track's [practice roadmap](../practice-roadmap.md) stages them from beginner to advanced. A few good starting points, as of December 2026:

- [CyLab Security Academy](https://cylabacademy.org/) (until 2026: picoCTF) — a large, beginner-friendly jeopardy CTF and year-round practice set from Carnegie Mellon.
- [OverTheWire Bandit](https://overthewire.org/wargames/bandit/) — Linux and shell basics for absolute beginners; start at level 0.
- [PortSwigger Web Security Academy](https://portswigger.net/web-security) — free, graded web-security labs with explanations.

**Fair play is the whole point.** The rules differ per event, but these hold almost everywhere:

- Attack **only the challenges**, never the scoreboard, the organisers' infrastructure, or other teams (unless it is an attack–defence event that explicitly allows it).
- **Don't share flags** between teams, and don't sell or buy them. It is cheating, and it ruins the game for everyone.
- Stay **inside the scope** the rules define. A CTF's permission ends exactly where the rules say it does — the same discipline you owe a real client.
- **Report platform bugs** to the organisers privately, don't exploit them for rank. (Exercise 5.)

The habits that win a CTF fairly are the habits that keep you employable: scope, honesty, and good notes.

## 8. What CTFs don't teach

CTFs are a sharp tool with a narrow edge. Be clear about the edge:

- **Every challenge is solvable.** Real systems are mostly *not* vulnerable, and the hard part is telling a real bug from noise and a false alarm. CTFs remove exactly that difficulty.
- **No defence at scale.** CTFs are about finding one flag, not running logging, patching, backups, incident response and least privilege for years. The [defensive-operations](../05-defensive-operations/01_logging_and_monitoring.ipynb) lessons cover the other half.
- **No reporting or people.** A real finding is worth little until it is written up clearly, prioritised against business risk, and fixed with the team's agreement. CTFs skip the hardest, most human part.
- **No consequences.** You cannot break production, lose data, or face a client in a CTF. That safety is the point — and the reason a CTF is practice, not the job.
- **Speed over soundness.** CTFs reward the fast hack; engineering rewards the durable fix. Both are skills; don't confuse them.

Use CTFs for what they are superb at — building intuition for how things break, quickly and legally — and get the rest from projects, reading, and defending real systems.

## Visualize it

The loop you run on every challenge, with the hint ladder as the escape hatch:

```mermaid
flowchart TD
    A["Read the prompt and all files"] --> B["Name the category and likely bug"]
    B --> C["Enumerate: file, strings, every input"]
    C --> D["Form one hypothesis and try it"]
    D --> E{"Flag?"}
    E -- "yes" --> W["Submit, then write it up"]
    E -- "no" --> F{"Out of ideas?"}
    F -- "no" --> G["Shrink it, or change representation"]
    G --> D
    F -- "yes" --> H["Smallest hint that unsticks you"]
    H --> D
```

**Reading the diagram:** solving is a loop, not a straight line. Most time is spent going round `try → shrink → try` on the right ideas. A hint is the smallest possible nudge back into the loop, not a jump to the end — which is why it sits off to the side, feeding you back to "try", not to "submit".

## Common mistakes

- **Reading the solution at the first wall.** The struggle is where the learning is. Take the smallest hint, not the answer.
- **Not enumerating.** Jumping to a clever exploit before you have run `file` and `strings` on everything. Most flags are found by looking carefully, not by brilliance.
- **Ignoring the prompt's wording.** Titles and hints are chosen deliberately. "Timing is everything" is telling you something.
- **Sinking hours into one challenge.** While easy points sit on the board. Time-box and come back.
- **Keeping no notes.** You will re-try things you already ruled out, and you will have nothing to write up. One line per attempt.
- **Running unknown binaries on your real machine.** Analyse them in a throwaway, network-less container, as the workbench does.
- **Treating CTF speed as engineering.** The fast board hack is not a maintainable fix; don't carry the habit into production.
- **Blurring the line into the real world.** The skills transfer; the permission does not. Outside a CTF you need a signed scope.

## Interview corner

**Q1. What is a CTF, and how do its categories map to real security work?**

<details><summary>Answer</summary>

A CTF is a legal competition of security puzzles, each solved by finding a flag. The categories mirror real skills: web (application security and injection), crypto (misused cryptography), rev and pwn (understanding and exploiting binaries, which underpins vulnerability research), forensics (incident analysis and log/file examination), OSINT (reconnaissance), and misc (scripting and encodings). They build intuition for how systems break. They do not cover defence at scale, reporting, or triaging real-but-noisy systems — those come from the job itself.
</details>

**Q2. What is the difference between a jeopardy CTF and a real penetration test?**

<details><summary>Answer</summary>

A jeopardy CTF is a board of self-contained, guaranteed-solvable puzzles; you find flags for points, with permission built in. A penetration test is a scoped, contracted engagement against a real, messy system where most things are *not* vulnerable, the goal is to find and clearly report risk, and the hard parts are separating real bugs from noise, staying inside scope, and helping the client fix what you found. CTFs train the technical eye; the engagement adds scope discipline, judgement and communication.
</details>

**Q3. You have been stuck on a challenge for an hour. Walk me through what you do.**

<details><summary>Answer</summary>

Re-read the prompt and filename for a clue I missed. Re-enumerate: `file` and `strings` on every artefact, list every input and endpoint, and write down what I have already ruled out. Name the category and the most likely bug to narrow the tools. Try to solve a smaller version — decode one layer, reach one unexpected page. Change the representation (hex, base64, image). If all that is spent, step away for ten minutes on another challenge, then take the smallest hint that unsticks me — the category of technique, not the solution — and get back to trying.
</details>

**Q4. How do you use write-ups to get better instead of just copying answers?**

<details><summary>Answer</summary>

During an event I avoid them and climb a hint ladder — organiser hints, then teammates, then only the general technique. After the event I read generously: for challenges I solved, to find faster paths; for ones I didn't, I read the solution and then redo it from a blank page, because understanding I can't reproduce isn't mine yet. I also respect platforms that ask people not to publish solutions, so the challenges stay useful.
</details>

**Q5. During a CTF you find a real vulnerability in the scoring platform itself. What do you do?**

<details><summary>Answer</summary>

I do not exploit it for rank — that is outside the challenge scope and unfair to every other team. I report it privately to the organisers with enough detail to reproduce it, and I stop poking at it. This is the same responsible-disclosure reflex a real engagement needs: the permission covers the targets in scope, not the infrastructure around them. Many events thank, or even reward, teams that report platform bugs this way.
</details>

**Q6. Someone says "I do CTFs" on their CV. What would you ask to tell depth from name-dropping?**

<details><summary>Answer</summary>

I would ask them to walk me through one challenge end to end: what they were given, how they recognised the category, the dead ends, the idea that worked, and what they would do differently. A real solver has notes and a method and talks happily about what *didn't* work. I would also ask which categories they are weak in and how they practise — honest self-assessment and a routine matter more than a list of event names.
</details>

## Exercises

### Exercise 1 — name the category (easy)

For each, give the most likely category and first move: (a) a `.pcap` file and the hint "they talked in the clear"; (b) a login form and "admins only"; (c) a 20 KB ELF named `checker` with no source; (d) a string `d2VsbCBkb25l` and no other hint; (e) a company's name and "find the intern's leaked key".

<details><summary>Solution</summary>

- (a) **Forensics** — open the capture in a packet reader, follow the streams, search for readable text/credentials.
- (b) **Web** — try injection and auth flaws; inspect cookies and the request in dev tools.
- (c) **Rev** (possibly pwn) — `file`, `strings`, then `objdump`/`gdb` to read its logic.
- (d) **Misc / crypto** — it looks like base64; decode it (`base64 -d` gives "well done").
- (e) **OSINT** — search public code repositories, certificate-transparency logs and paste sites; contact nothing.
</details>

### Exercise 2 — peel the layers (easy)

You are handed the string `ZmxhZ3tiYXNlNjRfaXNfbm90X3NlY3JldH0=`. What is the flag, and why is this "encoding", not "encryption"?

<details><summary>Solution</summary>

It is base64. Decoding it (`base64 -d`, or `base64.b64decode` in Python) gives **`flag{base64_is_not_secret}`**. Base64 is a reversible *representation* with no key — anyone can decode it. Encryption needs a secret key without which the plaintext cannot be recovered. Base64 hides nothing; it only changes the alphabet.
</details>

### Exercise 3 — plan 24 hours (medium)

Four teammates, strengths: web, crypto, rev/pwn, and a generalist. Sketch a schedule for a 24-hour jeopardy CTF: the first two hours, the long middle, the last hour, and sleep.

<details><summary>Solution</summary>

- **First 2 hours:** everyone sweeps the whole board for the cheapest flags in every category (quick wins, momentum, and a sense of the field). Fill the shared status doc.
- **Long middle:** each person owns their strong categories; pair on the hard ones. The generalist floats to unblock people and handles misc/forensics/OSINT. Time-box any single challenge; note where you stopped and move on.
- **Sleep in shifts** so at least two people are always fresh; no all-nighter.
- **Last hour:** stop starting new hard challenges, finish the ones that are close, submit everything, and jot quick notes on near-misses. Don't chase a zero-solve challenge while points sit unclaimed.
</details>

### Exercise 4 — critique a write-up (medium)

A teammate's entire write-up reads: *"Used sqlmap, got the flag flag{...}."* List three things it should add to be useful next time.

<details><summary>Solution</summary>

Any three of: (1) **what the target was** — the URL/parameter and why it looked injectable; (2) **the exact steps** — the command and options used, so it is reproducible; (3) **the recon and dead ends** — what was tried first and ruled out; (4) **the underlying bug** — what made it injectable, not just the tool name; (5) **the lesson** — how to recognise or prevent it next time. A write-up that only names a tool teaches nothing and can't be reproduced if the tool isn't to hand.
</details>

### Exercise 5 — the platform bug (hard)

Mid-event, you notice the scoreboard lets you submit flags for challenges you haven't opened by guessing a predictable ID. You could silently top the board. What do you do, and why — and how does this map to a real job?

<details><summary>Solution</summary>

Don't exploit it. It is outside the challenge scope, it is cheating, and it harms every other team. Report it privately to the organisers with clear reproduction steps and stop testing it. This is responsible disclosure in miniature: in a real engagement your permission covers the agreed targets, not the surrounding infrastructure, and finding a bug is not a licence to use it. Report, don't abuse — and expect that good organisers (like good clients) will thank you for it.
</details>

### Exercise 6 — what CTFs skip (medium)

You have solved 200 CTF challenges and are asked to secure the Lakeside Library's small network. Name three things the CTFs did *not* prepare you for, and where in this track you would turn.

<details><summary>Solution</summary>

Examples: (1) **Telling real bugs from noise** on a mostly-healthy system — CTF challenges are all solvable; threat modeling and risk ranking help ([foundations](../01-foundations/01_security_mindset_and_threat_landscape.md)). (2) **Defence over time** — logging, detection, patching, backups, incident response ([defensive operations](../05-defensive-operations/01_logging_and_monitoring.ipynb)). (3) **Reporting and prioritising** findings against business risk, and fixing them with the team — a communication and process skill CTFs omit entirely. The technical intuition transfers; the context and the defence have to be learned separately.
</details>

## Recap

- A CTF is legal, self-contained practice: solve puzzles, find `flag{...}`, play inside the rules. Jeopardy events are where you learn.
- The categories — web, crypto, rev, pwn, forensics, OSINT, misc — mirror real skills; each has a recognisable shape and a first move.
- Prepare a toolkit per category, and keep per-challenge notes and a scratch folder.
- When stuck, work the ladder: re-read, enumerate, name the category, shrink it, change representation, step away, then take the smallest hint.
- Read write-ups to learn — a hint tells you *where* to look, never *what* you'll find — and respect platforms that ask you not to publish solutions.
- Keep a short, reproducible write-up of every solve, dead ends included.
- Over a long event: split by strength, share state, grab easy points first, time-box, and sleep in shifts.
- CTFs build intuition fast; they don't teach defence at scale, reporting, or telling real bugs from noise. Get those elsewhere — and never carry CTF permission into the real world.

## Go deeper

- [CTFtime](https://ctftime.org/) — the calendar of events, team rankings, and the write-up archive; look for online events that call themselves beginner-friendly.
- [CyLab Security Academy](https://cylabacademy.org/) (until 2026: picoCTF) — a large beginner CTF and year-round practice set from Carnegie Mellon.
- [OverTheWire Bandit](https://overthewire.org/wargames/bandit/) — Linux and shell fundamentals for absolute beginners; start at level 0.
- [PortSwigger Web Security Academy](https://portswigger.net/web-security) — free, graded web-security labs that double as CTF practice and reference.
- [pwn.college](https://pwn.college/) — structured binary exploitation from Arizona State University (it asks learners not to publish write-ups).
- [This track's practice roadmap](../practice-roadmap.md) — a staged, dated plan of free and legal sites from beginner to advanced.

**Next:** [07-ai-security · lesson 01 — LLM application security](../07-ai-security/01_llm_application_security.ipynb).
