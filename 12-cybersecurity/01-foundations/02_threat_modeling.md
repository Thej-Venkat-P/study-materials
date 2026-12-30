# Threat modeling — find the weak points of a design before you build it

**12 · Cybersecurity › Foundations · Lesson 02** · ~85 min · Level: Core · Prerequisites: [lesson 01 — Security mindset and threat landscape](01_security_mindset_and_threat_landscape.md) · updated: 2026-12-26

## What you'll learn

- Run a threat model with **four questions**, alone or in a team, in about an hour.
- Draw a **data-flow diagram** and mark the **trust boundaries** in it, including the ones that no network plan shows.
- Walk through the diagram with **STRIDE**, so that you find threats systematically instead of by luck.
- Draw an **attack tree**, and use it to see which measure really makes an attack harder.
- Rank threats, know why the old **DREAD** score misleads, and choose between *remove, reduce, transfer, accept*.
- Turn each decision into a **requirement and a test**.

The lesson looks at systems from the defender's side. Do this with your own designs. Looking for weaknesses in systems of other people needs their written permission.

## Big picture

In [lesson 01](01_security_mindset_and_threat_landscape.md) the people at Quill Lane sat down for an hour and wrote down the risks that came to mind. That is a good start, but the list contains only what somebody happened to think of.

An architect doesn't check a building by asking "does anybody have a bad feeling?". They take the floor plan and go from room to room: where is the exit, who has the key? **Threat modeling** does the same with a system. You draw a plan of it, go through it piece by piece, and ask what could go wrong *here*. The best moment is before the building exists, because moving a wall on paper costs nothing. [OWASP](https://top10.owasp.org/2025/A06_2025-Insecure_Design/), the open community for web security, puts it like this: "An insecure design cannot be fixed by a perfect implementation."

The [Threat Modeling Manifesto](https://www.threatmodelingmanifesto.org/) reduces the work to four questions. They give this lesson its structure:

| Question | Tool | Section | Result |
|---|---|---|---|
| 1. What are we working on? | data-flow diagram, trust boundaries | 1 and 2 | one page with a picture |
| 2. What can go wrong? | STRIDE, attack trees | 3 and 4 | a numbered list of threats |
| 3. What are we going to do about it? | ranking, four answers | 5 | a decision for each threat |
| 4. Did we do a good enough job? | tests, review | 6 | tests, and a date for the next look |

**Running example.** Quill Lane, the small music school with 8 teachers, 2 people in the office and 400 students, wants to answer fewer phone calls. The part-time developer proposes a **self-service area** on the booking website:

- **Parents** book and move lessons, and change the bank account from which the monthly fee is collected.
- **Teachers** see their timetable, and change the bank account to which their pay goes.
- A **monthly job** (a program that runs by itself) sends one file to the payment provider: collect these fees, pay these teachers.

Nothing of it has been built. So this is the right day for a threat model.

## 1. What are we working on? The data-flow diagram

A **data-flow diagram** (DFD) shows where data comes from, where it goes and where it stays. It needs only four symbols:

| Element | Meaning | Symbol here | At Quill Lane |
|---|---|---|---|
| **External entity** | a person or system that you don't control | box | parent, teacher, office, mail service, payment provider |
| **Process** | a program that does something with data | rounded box | web application, monthly job |
| **Data store** | a place where data rests | cylinder | database, audit log |
| **Data flow** | data on its way | arrow | "teacher sends a new account number" |

The **audit log** is a list of who did what and when. To keep the picture small, one arrow stands for a request *and* its answer.

```mermaid
flowchart LR
    PA["Parent<br/>browser"]
    TE["Teacher<br/>browser"]
    OF["Office<br/>browser"]
    subgraph cloud["Quill Lane's cloud account"]
        W("Web application")
        J("Monthly job")
        subgraph zone["Data zone"]
            D[("Database")]
            L[("Audit log")]
        end
    end
    M["Mail service"]
    PP["Payment provider"]
    PA -- "1" --> W
    TE -- "2" --> W
    OF -- "3" --> W
    W -- "4" --> D
    W -- "5" --> L
    W -- "6" --> M
    D -- "7" --> J
    J -- "8" --> PP
    M -. "9" .-> PA
```

| Flow | What moves |
|---|---|
| 1, 2, 3 | login, bookings, bank accounts; the office can see and change everything |
| 4, 5 | records and bookings; one line per change |
| 6, 9 | password-reset links and confirmations, first to the mail service, then to the parent's (or teacher's) mailbox |
| 7, 8 | fees, pay and account numbers; then the file with all payments of the month |

**Reading the diagram:** ask of each piece "what would a stranger get here?". The database holds the bank details of all families. Flow 8 moves a whole month of money. Flow 9 looks harmless, but a reset link in a mail is a key to an account, and the proposal didn't mention it.

**Three rules for a useful diagram**, after an [article by the people who developed the method at Microsoft](https://learn.microsoft.com/en-us/archive/msdn-magazine/2006/november/uncover-security-design-flaws-using-the-stride-approach):

1. **Nothing appears or disappears by magic.** Every store has somebody who writes and somebody who reads. In our picture nobody reads the audit log. So it will not warn anybody. Did you notice?
2. **Data doesn't move by itself.** Between a person and a store there is always a process.
3. **Draw functions, not machines.** Twelve boxes are enough. If you need more, draw one overview and one detailed picture.

**What drawings usually forget:** backups and test copies, the developer's laptop and the path by which code reaches the server, the administrator's access to the cloud account, scripts from other companies on your pages, and support by phone. If they aren't in the picture, write them on a list next to it: "not modelled yet".

## 2. Trust boundaries: where you stop believing

A **trust boundary** is a line in the diagram where data or control passes between parts that you trust differently. On the other side of the line somebody else decides what is sent. So at each crossing, the receiving side must check three things: *who is this, may they do this, and is this input acceptable?*

In our picture each frame is a boundary:

| Boundary | Flows that cross it | Who is on the other side |
|---|---|---|
| internet → cloud account | 1, 2, 3 | anybody with a browser; whoever *says* that they are a parent |
| cloud account → supplier | 6, 8 | companies with their own staff, their own incidents |
| application → data zone | 4, 5, 7 | our own program, but it handles input from strangers all day |
| supplier → customer | 9 | runs completely outside; we have no control over it |

**Why is there a boundary around our own database?** Everybody can talk to the web application, so it is the part most likely to be broken. The boundary makes you ask which rights it really needs. For example, it must add lines to the audit log, but never delete any.

**The invisible boundary.** The most important line of this system isn't in the picture. Parents, teachers and the office all use the *same* web application. The boundary between them runs *through* the box W, and it exists only if the program checks the rights at every request. Hiding a button isn't a check: the browser belongs to the user, and the user can send any request they like. Write such lines down: "inside W: parent | teacher | office".

**For you:** in your own projects the boundary is where your code reads something that it didn't produce itself. A form, a file upload, a web API, a package from the internet, or an answer from a language model that has just read somebody else's web page.

## 3. What can go wrong? STRIDE

Now we walk through the picture. **STRIDE** is a memory aid with six kinds of threats, developed at Microsoft. Each letter is the opposite of a property that we want. You know most of them from [lesson 01](01_security_mindset_and_threat_landscape.md):

| Letter | Threat | In plain words | Property it breaks |
|---|---|---|---|
| **S** | Spoofing | "I am somebody else" | authenticity (of users: authentication) |
| **T** | Tampering | "I change your data" | integrity |
| **R** | Repudiation | "it wasn't me, prove it" | non-repudiation |
| **I** | Information disclosure | "I read what isn't for me" | confidentiality |
| **D** | Denial of service | "nobody can use it now" | availability |
| **E** | Elevation of privilege | "I may do more than I should" | authorisation: who may do what |

Not every letter fits every element. The article from section 1 has a table for this, called **STRIDE per element**:

| Element | S | T | R | I | D | E |
|---|---|---|---|---|---|---|
| External entity | ✓ | | ✓ | | | |
| Process | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Data store | | ✓ | (✓) | ✓ | ✓ | |
| Data flow | | ✓ | | ✓ | ✓ | |

The (✓) comes from [a later Microsoft post](https://learn.microsoft.com/en-us/archive/blogs/larryosterman/threat-modeling-again-what-does-stride-have-to-do-with-threat-modeling) and is meant for logs: whoever can change the log can deny everything.

**Count the questions.** We have 5 external entities, 2 processes, 2 stores (one of them a log) and 9 flows: 5 × 2 + 2 × 6 + (2 × 3 + 1) + 9 × 3 = 10 + 12 + 7 + 27 = **56 questions**. Most of them take ten seconds ("Can somebody read flow 4? It stays inside the cloud account and is encrypted. Next."). Start with the elements at the trust boundaries: if time runs out, you have skipped the least important ones. These ten threats remain on Quill Lane's list:

| # | Where | Letter | Threat |
|---|---|---|---|
| T1 | teacher, flow 2 | S | somebody logs in as a teacher with a stolen password, and enters their own bank account shortly before pay day |
| T2 | web application | E | a logged-in parent changes a number in a request, and sees or changes the record of another family |
| T3 | office, flow 3 | S, E | both people share the account `office`; whoever gets this one password can do everything |
| T4 | monthly job, flow 8 | T | somebody with access to the cloud account changes account numbers in the payment file |
| T5 | monthly job | R | the job writes nothing to the audit log; after a wrong payment nobody can say what happened |
| T6 | audit log | I | the log stores complete bank details, and more people can read it than the database |
| T7 | web application | D | a script books all free lessons under invented names |
| T8 | monthly job | T | the job is started twice by mistake, and all fees are collected twice |
| T9 | parent, flow 9 | S | parents get a fake mail "Quill Lane: please confirm your bank details" |
| T10 | web application | I | the page "forgot password" answers "unknown address", so anybody can test who is a customer |

**What just happened:**

- **T2 is the invisible boundary** from section 2. This kind of flaw is common: "broken access control" is number 1 in the [OWASP Top 10 of 2025](https://top10.owasp.org/2025/).
- **T5 was found by a letter.** Hardly anybody comes up with "the job writes no log" in a free discussion. The question "R, at the monthly job?" leads straight to it: an arrow to the log is missing.
- **T8 needs no attacker.** STRIDE also finds accidents, because they break the same properties.
- **Letters overlap:** T2 is also a bit of T and I. Don't argue about it. The letter has done its job when the threat is on the list.

**A threat is a sentence, not a word.** "Spoofing" on a list helps nobody. A good entry says *who does what, where, and with which result*.

## 4. Attack trees: many ways to one goal

STRIDE asks a little about everything. For the one or two worst threats you also want to go deep. In an **attack tree**, a method that [Bruce Schneier described in 1999](https://www.schneier.com/academic/archives/1999/12/attack_trees.html), the attacker's goal is the root, and the branches are the ways to reach it. There are two kinds of branches:

- **OR**: one of the children is enough.
- **AND**: all children are necessary.

Quill Lane takes T1: "a teacher's pay goes to a stranger". This really happens. In October 2025 Microsoft [described a group](https://www.microsoft.com/en-us/security/blog/2025/10/09/investigating-targeted-payroll-pirate-attacks-affecting-us-universities/) that did exactly this at US universities: it took over staff accounts and changed the bank details for the salary.

The numbers are the assumed cost for an attacker in euros, *before* any measure:

```mermaid
flowchart LR
    G["GOAL<br/>pay goes to a stranger<br/>AND: 20 + 0 = 20"]
    G --> C["bank account<br/>is changed<br/>OR: cheapest = 20"]
    G --> N["nobody notices<br/>before pay day<br/>0"]
    C --> O["office changes it<br/>after a fake call<br/>50"]
    C --> W["through the website<br/>as the teacher<br/>OR: cheapest = 20"]
    C --> A["access to the<br/>cloud account<br/>1,000"]
    W --> P["leaked password<br/>20"]
    W --> F["password typed on<br/>a fake page<br/>100"]
    W --> R["mailbox taken over,<br/>reset link used<br/>150"]
```

**Reading the diagram:** go from right to left. At an OR the attacker takes the cheapest child, at an AND they pay for all children together. Without measures the whole attack costs 20 €. The gain is a month's pay of one teacher, say 1,800 €.

Now test some measures:

- **A:** passkey for the teachers' login. A **passkey** is a login key that is stored on the phone or computer and works only on the real website ([lesson 03](03_personal_security_hygiene.ipynb)). All three website paths now cost 2,000.
- **B:** a new account becomes active only after 5 days, and the teacher gets a text message at the phone number the school has known for years. "Nobody notices" now costs 1,500.
- **C:** the office calls back on the known number before it changes anything. The office path now costs 2,500.
- **D:** no such form on the website at all. Eight teachers change their bank once in many years. They can tell the office.

| Measures | Website | Office | Cloud account | + unnoticed | Cheapest attack |
|---|---|---|---|---|---|
| none | 20 | 50 | 1,000 | 0 | **20** |
| A | 2,000 | 50 | 1,000 | 0 | **50** |
| A + C | 2,000 | 2,500 | 1,000 | 0 | **1,000** |
| B | 20 | 50 | 1,000 | 1,500 | **1,520** |
| A + B + C | 2,000 | 2,500 | 1,000 | 1,500 | **2,500** |
| B + C + D | impossible | 2,500 | 1,000 | 1,500 | **2,500** |

**What just happened:**

- **A alone achieves almost nothing.** It makes the website path a hundred times more expensive, but the attacker simply takes the telephone. A measure counts only if it raises the *cheapest* way.
- **B alone beats A and C together.** It works near the root, under the AND, so *every* path has to pay for it.
- **D gives the same result as A.** A form that doesn't exist can't be misused, and it saves days of work. Quill Lane chooses B + C + D. The teachers get passkeys anyway, for their other data.
- With 2,500 € cost for 1,800 € gain, the attack on one teacher no longer pays. But look at the cheapest remaining path: whoever has the cloud account can redirect the pay of *all eight* teachers, 14,400 €, and perhaps switch off the text messages, too. So the next hour of work goes into that account.

**One detail decides about B.** The message must not go to the mailbox only. In the case that Microsoft described, the attackers were already in the mailboxes, and they created rules that deleted the warning mails. A warning on the same channel as the attack is no second layer. You know the rule from [lesson 01](01_security_mindset_and_threat_landscape.md): layers must fail independently.

The euros are guesses. That is fine, because you only compare them. "Easy, medium, hard" works too.

## 5. What are we going to do about it? Rank and decide

### Ranking

We use the scale from [lesson 01](01_security_mindset_and_threat_landscape.md): likelihood 1 to 5 (from "less than once in 30 years" to "every year"), impact 1 to 5 (from "under 500 €" to "over 50,000 € or the school must close"). Likelihood means: *if we build it as proposed*.

Then every threat gets one of four **answers**. Lesson 01 called them avoid, reduce, transfer, accept. For a design, "avoid" becomes very concrete: **remove** the feature or the data.

| # | Before (L × I) | Answer | Decision | After |
|---|---|---|---|---|
| T2 | 4 × 4 = **16** | reduce | the server checks at every request: does this record belong to this user? | 1 × 4 = 4 |
| T1 | 4 × 3 = **12** | remove, reduce | no form for teachers' accounts; call back; 5 days and a text message | 2 × 3 = 6 |
| T3 | 3 × 4 = **12** | reduce | one account per person, with a passkey | 1 × 4 = 4 |
| T6 | 3 × 3 = **9** | remove | the log stores only the last four digits | 1 × 1 = 1 |
| T4 | 2 × 4 = **8** | reduce | passkey for the cloud account; the provider asks a person to release the monthly total | 1 × 4 = 4 |
| T7 | 3 × 2 = **6** | reduce | booking only after login; at most 5 open bookings per child | 1 × 2 = 2 |
| T8 | 2 × 3 = **6** | reduce | each month has a number, and the provider rejects a second file with the same number | 1 × 3 = 3 |
| T9 | 3 × 2 = **6** | reduce | "we never ask for bank details by mail" on the website and in the contract | 2 × 2 = 4 |
| T5 | 4 × 1 = **4** | reduce | the job writes one log line per payment; the office gets a monthly summary | 1 × 1 = 1 |
| T10 | 3 × 1 = **3** | reduce | always the same answer: "if we know this address, a mail is on its way" | 1 × 1 = 1 |

**What just happened:** the highest score isn't the threat with the money. It is a missing check in the developer's own code, and it costs a few hours if it is planned now. T1 and T6 were (partly) solved by leaving something out. T5 has a low score, but its measure is cheap and helps to investigate all the others, so it is done too.

**Transfer** has a catch. A provider handles the payments for Quill Lane. But if fees are collected twice, the parents will still call the school. The [OWASP cheat sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html) warns that a transfer by itself lowers neither the likelihood nor the consequences. **Accept** is allowed if a responsible person signs it, with a date.

### DREAD, and why it went out of fashion

In books and interviews you will meet **DREAD**, an older scoring method, also from Microsoft. You rate five things from 1 to 10 and take the average:

| Letter | Question |
|---|---|
| **D**amage | how bad is it? |
| **R**eproducibility | does the attack work every time? |
| **E**xploitability | how little effort does it take? |
| **A**ffected users | how many? |
| **D**iscoverability | how easily is the weakness found? |

The problem is the average. Take a harmless nuisance that everybody can trigger (damage 1, everything else 10), and a disaster that is hard to discover (discoverability 1, everything else 10):

- nuisance: (1 + 10 + 10 + 10 + 10) ÷ 5 = **8.2**
- disaster: (10 + 10 + 10 + 10 + 1) ÷ 5 = **8.2**

This objection comes from David LeBlanc, co-author of the book that had recommended DREAD. In [his article of 2007](https://learn.microsoft.com/en-us/archive/blogs/david_leblanc/dreadful) he calls it "an obvious malfunction", and he prefers *high, medium, low* to ten steps that nobody can tell apart. Also, "hard to discover" can change overnight, when somebody publishes the weakness.

What to use instead:

- **likelihood × impact with described levels**, as above. The [OWASP Risk Rating Methodology](https://community.owasp.org/OWASP_Risk_Rating_Methodology) adds lists of factors for both sides.
- **fixed classes**: "everything that lets one customer read another customer's data stops the release".

For weaknesses in *finished* products there is a separate score, CVSS. The [vulnerability management lesson](../05-defensive-operations/04_vulnerability_management.ipynb) of this track explains it.

## 6. Did we do a good enough job? From threat to test

A threat model that stays in a document protects nothing. Every decision becomes a **requirement**, and every requirement gets a **test** that would fail on the old design:

| Threat | Requirement | Test |
|---|---|---|
| T2 | a parent reads and changes only the records of their own children | log in as family A, request a record of family B, expect "not found" |
| T6 | no complete account number in the log | change an account in the test system, search the log for the number, expect nothing |
| T8 | a month is collected only once | start the job twice, expect one file |

For T1 as code. The first function is the design from the proposal, the second one the new design. `sms` is a list that stands for the text messages:

```python
from datetime import date, timedelta

WAIT = timedelta(days=5)


def change_old(teacher, new_account, today, sms):
    teacher["account"] = new_account


def change_new(teacher, new_account, today, sms):
    teacher["pending"] = (new_account, today + WAIT)          # not active yet
    sms.append((teacher["phone"], "New bank account entered. Wrong? Call us."))


def account_for_payment(teacher, today):
    new_account, active_from = teacher.get("pending", (None, date.max))
    return new_account if today >= active_from else teacher["account"]


def test_change_before_pay_day_is_late_and_loud(change):
    teacher, sms = {"account": "OLD", "phone": "known number"}, []
    change(teacher, "NEW", date(2027, 1, 27), sms)
    assert account_for_payment(teacher, date(2027, 1, 29)) == "OLD"    # pay day, two days later
    assert account_for_payment(teacher, date(2027, 2, 26)) == "NEW"    # the next one
    assert sms[0][0] == "known number"
```

With `change_old` the test stops at the first `assert`, because the stranger's account is active at once. With `change_new` it passes. If somebody removes the waiting time in two years "because it is annoying", the test fails and explains why it was there.

**When is it enough?** When the picture shows what you are *really* building, every element at a trust boundary was checked with all its letters, and every threat has a decision, a name and a date.

**When do you repeat it?** When the picture changes: a new entry point, a new kind of data, a new supplier, a new role, or after an incident. For a small change, ten minutes are enough: which arrow is new, and which boundary does it cross?

## 7. Making it a habit

**A first session** needs a whiteboard, 60 minutes and three to five people: somebody who knows the code, somebody who knows the daily work, and if possible somebody who knows neither. At Quill Lane a teacher asked the best question: "Why do I need a form for this at all?"

| Minutes | Do this |
|---|---|
| 0–15 | draw the picture, mark the boundaries |
| 15–40 | STRIDE, first at the boundaries; only collect, don't discuss solutions |
| 40–55 | rank, decide on the top five |
| 55–60 | who does what by when; date of the next look |

**Tools** are optional; paper and a photo are enough. As of December 2026, [OWASP Threat Dragon](https://owasp.org/www-project-threat-dragon/) (free, version 2.6.2 of May 2026) draws diagrams and keeps the threats next to them. A text file in the repository has one big advantage: it changes together with the code. A language model is good at asking the 56 questions, but it doesn't know that the office shares an account. The value lies in the conversation.

**For you:** the same questions work without any software. The [security plan of the EFF](https://ssd.eff.org/module/your-security-plan), a digital rights organisation, asks: what do I want to protect, from whom, how bad would it be, how likely is it, and how much trouble am I willing to take? For **privacy** there is a sister method of STRIDE, called [LINDDUN](https://linddun.org/), from the university KU Leuven.

## Visualize it

The secured path for a teacher's new bank account. The yellow boxes show where a fraud would be noticed or stopped:

```mermaid
sequenceDiagram
    participant X as Caller
    participant O as Office
    participant T as Teacher's known phone
    participant W as Web application and database
    participant J as Monthly job
    X->>O: I am Ana, here is my new account
    O->>T: call back on the known number
    Note over O,T: a stranger is found out here
    T-->>O: yes, that was me
    O->>W: enter new account with own login
    Note over O,W: log shows who entered it
    W->>T: text message, active in 5 days
    Note over W,T: second chance to notice
    J->>W: which accounts are active today?
    W-->>J: only accounts older than 5 days
    Note over W,J: a change before pay day has no effect
```

**Reading the diagram:** time runs from top to bottom. If the caller is a stranger, the call back ends the attack. If the office forgets the call back, the text message is the second chance, and the 5 days give the teacher time to react to it. The layers fail for different reasons: a forgotten rule, an unread message. Nothing here is advanced technology.

## Common mistakes

- **Waiting until everything is built.** Then every finding means a delay. Take an hour with a sketch at the start of the project.
- **The perfect diagram.** Some teams draw for days and never reach question 2. If the main flows and boundaries are there, go on.
- **"Our internal network is trusted."** Then one infected laptop gets everything. Draw boundaries inside the system as well.
- **Only looking at boxes.** Many threats sit on the arrows and between the roles: reset links, exports, files for suppliers.
- **Threats without an owner.** "We should use encryption" is a wish. Write what is encrypted, where, by whom and until when.
- **Solving while collecting.** The first threat takes twenty minutes, and the other questions are never asked. Collect first, then rank.
- **A measure for the wrong path.** A second lock on the front door doesn't help when the back door is open. Check with an attack tree whether the cheapest way really gets more expensive.

## Interview corner

**Q1. What is threat modeling, and when do you do it?**

<details><summary>Answer</summary>

A structured look at a system to find out what could go wrong with security and privacy, and what to do about it. Four questions: what are we working on, what can go wrong, what are we going to do about it, did we do a good enough job? The best time is during the design, because changes are cheap then. Afterwards I repeat it whenever the picture changes: a new entry point, new data, a new supplier or role, or an incident.
</details>

**Q2. Explain STRIDE. Which property does each letter attack?**

<details><summary>Answer</summary>

Spoofing against authentication, tampering against integrity, repudiation against non-repudiation, information disclosure against confidentiality, denial of service against availability, elevation of privilege against authorisation. I apply it to the elements of a data-flow diagram. Processes can have all six, data flows and stores mainly tampering, disclosure and denial of service, external entities spoofing and repudiation. It is a memory aid, not an exact classification: one threat often fits several letters.
</details>

**Q3. What is a trust boundary? Give an example that isn't a network border.**

<details><summary>Answer</summary>

A place where data or control passes between parts with different levels of trust, so the receiving side must check identity, rights and input. An example inside one program: normal users and administrators use the same web application. The boundary exists only if the server checks the role and the ownership of the object at every request. If the application only hides the admin button, there is no boundary.
</details>

**Q4. What do you think of DREAD?**

<details><summary>Answer</summary>

It rates damage, reproducibility, exploitability, affected users and discoverability, and averages them. The average hides extremes: a nuisance with four tens gets the same 8.2 as a disaster that is hard to find. People give very different numbers for the same threat. And discoverability can change overnight. I prefer likelihood × impact with described levels, or fixed classes such as "cross-customer data access blocks the release".
</details>

**Q5. You get 45 minutes to threat-model a new payment feature with a team that has never done it. What do you do?**

<details><summary>Answer</summary>

Ten minutes: the team draws the feature while I ask "and where does this come from?". We mark where trust changes. Twenty minutes: we follow the money and the personal data along the arrows that cross a boundary and ask the STRIDE questions. I write down full sentences and stop discussions about solutions. Ten minutes: everybody marks their top three, and we choose an answer for each of them (remove, reduce, transfer, accept). Five minutes: owners, dates, tickets.
</details>

## Exercises

### Exercise 1 — what is wrong with this diagram? (easy)

A student draws the newsletter function of a website. Find at least four problems.

```mermaid
flowchart LR
    V["Visitor"] -- "address" --> D[("Address list")]
    S("Send program") -- "newsletter" --> V
    S -- "statistics" --> X[("Statistics")]
```

<details><summary>Solution</summary>

1. **Data moves by itself:** the visitor writes directly into the address list. A process is missing, for example the web application. This is exactly where the input would be checked.
2. **Magic source:** the send program gets its addresses from nowhere. The arrow from the address list is missing.
3. **Magic sink:** nobody reads the statistics. If that is true, don't collect them. Data that you don't have can't leak.
4. **No trust boundary.** At least one belongs between the visitor and everything else.
5. **Forgotten actor:** who writes the newsletter? This person can write to all customers in the name of the company, so their login is a valuable target.
</details>

### Exercise 2 — find the letter (easy)

Which STRIDE letter fits best, and which property is broken? (a) A former employee's access card still opens the server room. (b) A price in a web shop is changed on its way from the browser, and the server believes it. (c) A customer says "I never ordered this", and the shop has no record. (d) An error page shows the names of the database tables. (e) A user uploads a file of 50 GB, and the disk is full. (f) A mail looks as if it came from the boss.

<details><summary>Solution</summary>

- (a) **E**, authorisation: the card is genuine, but the right should have ended on the last working day.
- (b) **T**, integrity: the server must look up the price itself and never take it from the browser.
- (c) **R**, non-repudiation: a log entry and an order confirmation help.
- (d) **I**, confidentiality: a neutral message for the user, details only in the log.
- (e) **D**, availability: a size limit, checked before the upload is stored.
- (f) **S**, authenticity: signed mail helps, a call on a known number helps more.
</details>

### Exercise 3 — a lock with an app (medium)

Quill Lane wants to rent out its practice rooms in the evening. A student books a room in the web application. The application asks the cloud service of the lock manufacturer for a door code, and shows it to the student. The lock on the door gets the valid codes from the cloud service over the school's Wi-Fi.

(a) List the elements by type. (b) Which flows cross a trust boundary? (c) Find one threat per STRIDE letter. (d) Which *one* question would you ask the manufacturer first?

<details><summary>Solution</summary>

(a) External entities: student, the manufacturer's cloud service. Process: web application. The lock is a process too: a small computer on the school's wall. Stores: bookings (database), codes in the memory of the lock. Flows: student ↔ web application, web application ↔ cloud service, cloud service ↔ lock, student → lock (typing the code).

(b) All four. Student ↔ web application and web application ↔ cloud service are the obvious ones. Cloud service ↔ lock enters the school's network from outside. And the student at the keypad crosses a *physical* boundary.

(c) For example:

| | Threat | Measure |
|---|---|---|
| S | a student books with the login of another one | login with a second factor or passkey; mail for every booking |
| T | somebody in the Wi-Fi changes the codes on their way to the lock | encrypted connection that checks the server; separate network for devices |
| R | an instrument is missing, and "nobody was there" | log of every opening, with code and time |
| I | the code is shown in a mail that is forwarded | code valid only during the booked time |
| D | the internet is down, and nobody gets in, or out | the lock works offline with stored codes; from the inside the door *always* opens without a code |
| E | a practice-room code also opens the office | separate rights per door; the office keeps a normal key |

(d) "What happens to the door when your cloud service is gone, for one hour or forever?" It covers availability, safety, and the dependence on the supplier.
</details>

### Exercise 4 — which measure raises the cheapest path? (medium)

The goal is "a stranger reads the student records". There are three ways (OR), with assumed costs for the attacker:

- the office login: guess or buy the password (30) **AND** the login page doesn't slow them down (0);
- an old test copy of the website: find it (10) **AND** use a known flaw (100);
- a stolen laptop with an unencrypted export: 200.

(a) What does the cheapest attack cost? (b) There is time for two of four measures: a second factor for the office (path becomes 2,000), delete the test copy (path disappears), encrypt the laptops (path becomes 3,000), a stronger filter in front of the test copy (flaw costs 300 instead of 100). Which two, and what is the result? (c) Which measure would you add third?

<details><summary>Solution</summary>

(a) Office login 30 + 0 = 30; test copy 10 + 100 = 110; laptop 200. The cheapest: **30**.

(b) Compare the pairs:

| Measures | Login | Test copy | Laptop | Cheapest |
|---|---|---|---|---|
| second factor + delete copy | 2,000 | – | 200 | **200** |
| second factor + encryption | 2,000 | 110 | 3,000 | 110 |
| second factor + filter | 2,000 | 310 | 200 | **200** |
| any pair without the second factor | 30 | … | … | 30 |

The second factor is necessary. As the partner, *deleting* and *filtering* give the same 200 now. Delete the copy: it needs no care later, and the difference shows in (c).

(c) Encryption of the laptops. The cheapest path then costs 2,000 (with the filter only 310). Better still: why is there an export on a laptop? Without the file the third path disappears.
</details>

### Exercise 5 — your own code on its way to the server (hard)

Model the path of a private project: you write code on your **laptop**, push it to a **code hosting service**, an automatic **build** there runs the tests, downloads libraries from a **package registry**, and copies the result to your **server** with an access key. Draw the diagram, mark the boundaries, find the five most important threats, and choose a measure for each one that you can carry out this week.

<details><summary>Solution</summary>

```mermaid
flowchart LR
    Y["You"] --> LA("Laptop<br/>editor, tools")
    LA -- "1 push" --> H[("Code hosting")]
    subgraph host["Code hosting service"]
        H -- "2 start" --> B("Automatic build")
        K[("Stored access key")] -- "3 key" --> B
    end
    R["Package registry"] -- "4 libraries" --> B
    subgraph own["Your server"]
        S("Application")
    end
    B -- "5 new version" --> S
```

Every numbered arrow except 2 and 3 crosses a boundary. The build is the critical element: it executes code from strangers (4) and holds the key to your server (3).

| | Threat | Measure this week |
|---|---|---|
| S | somebody takes over your account at the code host and pushes their own code | passkey or second factor, delete old tokens |
| T | a library that you use gets a malicious update, and your build installs it | lock file with fixed versions; update on purpose, not automatically on every build |
| I | a key is committed by mistake, or printed in the build log | scan for secrets before pushing; revoke every key that was ever visible |
| E | the key of the build has administrator rights on the server | own user for deployments that can replace the application and nothing else |
| T, R | code goes to the server without anybody having seen it | protected main branch, changes only by pull request, even if you review yourself; the history shows who did what |

Does your diagram contain the registry? It is easily forgotten, although far more code usually comes in through arrow 4 than through arrow 1. The lesson on [secure development and supply chain](../03-web-application-security/06_secure_development_and_supply_chain.md) goes further from here.
</details>

## Recap

- A threat model answers four questions: what are we working on, what can go wrong, what do we do about it, was it good enough?
- A data-flow diagram has external entities, processes, stores and flows. Nothing appears by magic, and data doesn't move by itself.
- At a trust boundary the receiver checks identity, rights and input. The most important boundary often runs between roles inside one program.
- STRIDE leads you through the picture letter by letter and finds what a free discussion misses. Write threats as full sentences.
- An attack tree shows the cheapest path. OR takes the minimum, AND adds up. Measures near the root help against many paths at once.
- Rank with likelihood × impact, or with fixed classes. The average in DREAD hides extremes.
- Every decision becomes a requirement with a test, an owner and a date. When the picture changes, look again.

## Go deeper

- [Threat Modeling Manifesto](https://www.threatmodelingmanifesto.org/) — the four questions, with values, principles and typical bad habits, on one page.
- [OWASP Threat Modeling Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html) — a compact guide for teams, with an example for each STRIDE letter.
- [Uncover Security Design Flaws Using The STRIDE Approach](https://learn.microsoft.com/en-us/archive/msdn-magazine/2006/november/uncover-security-design-flaws-using-the-stride-approach) — the Microsoft article of 2006 with a complete worked example; old, but still the clearest one.
- [Attack Trees](https://www.schneier.com/academic/archives/1999/12/attack_trees.html) — Bruce Schneier's original article; the example with the safe is famous.
- [EFF — Your Security Plan](https://ssd.eff.org/module/your-security-plan) — threat modeling for a person instead of a system, in 15 minutes.
- [LINDDUN](https://linddun.org/) — the counterpart to STRIDE for privacy, with a free card deck.

**Next:** [lesson 03 — Personal security hygiene](03_personal_security_hygiene.ipynb).
