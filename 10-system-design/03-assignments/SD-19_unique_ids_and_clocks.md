# SD-19 · Receipt numbers for 6,000 tills

**Lesson:** [19 — Unique IDs and clocks](../01-fundamentals/19_unique_ids_and_clocks.md) · **Lab:** [IDs lab](../01-fundamentals/19_unique_ids_and_clocks_lab.ipynb) · ~45 min · Level: Core · updated: 2027-01-01 · [how to use the assignments](assignments.md)

**Prompt.** A fashion chain has 1,500 shops with 6,000 tills. Together they print **3 million receipts per day**. All receipts are copied to a central database and kept for three years. Today every till counts from 1 each morning, so the same receipt number exists thousands of times. Design new numbers.

| Fact | Detail |
|---|---|
| Network | a shop can be offline for up to **three days**; selling must go on, and receipts must be printed |
| Clocks | tills are wrong by up to 5 minutes. After a change of the battery, a clock can start in the year 2000 until somebody corrects it |
| Repairs | a technician sometimes copies the disk of a working till to a new one |
| Returns | any shop can take goods back. Staff scan the receipt, or type the number if the code is damaged |
| Online page | a customer opens a receipt in the browser by its number and sees what was bought |
| Tax rule (assumed) | the receipts of one till must be numbered **without gaps** |
| Competitors | must not be able to work out how many receipts the chain prints |

**Deliver:**
- a list of who uses the number and what each one needs;
- your format: bits or characters, and who creates which part;
- a calculation of the risk of two equal numbers in three years;
- what happens with a wrong clock, a till that restarts, and a copied disk;
- how the central database stores and indexes receipts, and how it treats a receipt that arrives twice;
- one option that you rejected, with the reason.

**Rubric — a strong answer:**

- [ ] Sees that one number can't do everything, and separates the technical ID, the number for the tax office and the code for people.
- [ ] Creates all of them on the till, without a network.
- [ ] Gives the gapless number to a counter per till, stored in the same transaction as the receipt, and says why a Snowflake ID can't be gapless.
- [ ] Calculates collisions with the birthday formula, not with "it is very unlikely".
- [ ] Doesn't let uniqueness depend on the till's clock.
- [ ] Handles the copied disk, and can *detect* a duplicate in the centre.
- [ ] Makes the typed code hard to guess, easy to read and able to reveal a typing error.
- [ ] Makes the upload repeatable: the same receipt sent twice is stored once.

**Hints**

<details><summary>Hint 1</summary>

Write three columns: database, tax office, customer. What does each need: short, gapless, secret, sorted, unique in the whole chain? Which wishes contradict each other?
</details>

<details><summary>Hint 2</summary>

A till is offline, so it can't ask whether a code is taken. Either a part of the number belongs to this till alone, or there are enough random bits. Calculate: 3 million × 365 × 3 receipts, and *n* characters with 5 random bits each.
</details>

<details><summary>Hint 3</summary>

After the disk was copied, two tills believe that they are till 4711, and both continue with the same counter. Which kind of ID doesn't care? And what could the centre compare to notice it?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

**1. Numbers.** 3 million per day are 30 per second on average and 90 at peak: no load problem at all. Three years make 3 M × 365 × 3 = **3.3 billion receipts**. The difficulty is creating numbers *without contact*.

**2. Three users, three numbers**

| Number | For | Made how | Properties |
|---|---|---|---|
| `receipt_id` | databases, uploads | **UUIDv7**, created on the till | unique without any registration, mostly sorted by time |
| `fiscal_no` | tax office | till number + counter of this till | gapless per till, easy to check |
| `code` | customers, staff | 12 random characters + 1 check character | short, can't be guessed, can be typed |

The receipt shows `fiscal_no` and `code` as text, and a QR code that contains the web address with `code`.

**3. The technical ID.** The random part of a UUIDv7 (up to 74 bits) makes each ID unique, whatever the clock says. A clock in the year 2000 only puts the ID at a wrong place in the sort order. So the centre stores its own `received_at` as well, and reports use the till's time only after a plausibility check.

*Rejected:* a Snowflake ID with 14 bits for the till (16,384 tills). It saves 8 bytes per row, 26 GB in three years, which is nothing. But it depends on the clock and on a till number that is never used twice, and here both are known to fail.

**4. The gapless number.** A counter in the till's local database. Increase it and store the receipt in **one transaction**, then print. If the power fails before the commit, neither exists. If it fails after the commit, the receipt exists and can be printed again. A random or time-based ID can't be gapless, and a gapless number can't be created by many machines without coordination. One counter per till avoids the conflict, because a till has only one writer.

**5. The code.** Crockford's Base32 alphabet has 32 characters without I, L, O and U, so 5 bits per character.

| Random characters | Bits | Expected pairs of equal codes in 3 years, n² ÷ (2 × 2ᵇ) | One lucky guess needs about |
|---|---|---|---|
| 10 | 50 | 4,800 | 340,000 attempts |
| **12** | **60** | **4.7** | 350 million attempts |
| 13 | 65 | 0.15 | 11 billion attempts |

Twelve characters in groups of four (`7KQ2-M9XF-04TD-R`, the last one is a check character) can be typed. About five pairs of equal codes in three years are acceptable, because nothing breaks: the code is *not* the primary key. If a code finds two receipts, the page asks for the date. The online page limits attempts per address and shows no personal data.

The chain's volume stays hidden in the code. `fiscal_no` shows only how much *one till* has sold.

**6. The copied disk.** Both tills continue with the same till number and counter. `receipt_id` and `code` stay unique, because random bits come from the operating system and not from the disk image. The centre has a unique index on `(till_no, fiscal_no)`. The second receipt with the same pair is stored in a list of conflicts, and an alarm goes to the repair team. To prevent it, a till asks for a new till number when its hardware serial number has changed.

**7. Upload.** The till keeps receipts in a local outbox and sends them until each one is confirmed. `INSERT … ON CONFLICT (receipt_id) DO NOTHING` makes repetitions harmless. After three days offline, a shop with 4 tills sends about 6,000 receipts: a few seconds.

**8. Trade-offs.** Three numbers need explaining to the staff, but each is simple. 16-byte keys cost space that we don't miss at 3.3 billion rows. A few ambiguous codes in three years are cheaper than a 13th character that is typed thousands of times a day.
</details>

**More practice:**

- [RFC 9562 — Universally Unique IDentifiers](https://www.rfc-editor.org/rfc/rfc9562.html) — section 6 is a practical guide: counters, distributed generation, collisions, opacity.
- [Crockford's Base32](https://www.crockford.com/base32.html) — one page on an alphabet for people, with a check symbol.
- [Flickr — Ticket servers](https://code.flickr.net/2010/02/08/ticket-servers-distributed-unique-primary-keys-on-the-cheap/) — the opposite situation: always online, so two small databases are enough.
