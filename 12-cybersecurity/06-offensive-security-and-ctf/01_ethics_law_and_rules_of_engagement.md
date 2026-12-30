# Ethics, law and rules of engagement — know what you may test, write it down, and report it well

**12 · Cybersecurity › Offensive security and CTF · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Security mindset and threat landscape](../01-foundations/01_security_mindset_and_threat_landscape.md) · updated: 2026-12-26

> **The rule of this section:** test only systems that you own or for which you have explicit written permission.
>
> **General information, not legal advice.** This lesson describes laws in simple words, as of December 2026. Laws differ between countries and change. If something depends on it, ask a lawyer in your country.

## What you'll learn

- Say what turns the same action into a **test** or into a **crime**.
- Recognise what is **not** a permission, although it feels like one.
- Read the common core of the computer crime laws of India, the UK, the USA and the EU.
- Agree on a **scope** and **rules of engagement**, and write a complete permission.
- Act correctly when you find a hole **by accident**.
- Report a hole through **coordinated disclosure**, and make it easy for others to report holes to *you* (`security.txt`).
- Read the rules of a CTF, a lab or a bug bounty before you start.

## Big picture

A locksmith and a burglar can open the same door with the same tool. You can't see the difference by looking at their hands. You see it in the order book: who asked, for which door, at what time.

Security testing works the same way. The next lessons show how to look for weak points in a system. This lesson comes first, because a mistake here can't be repaired with a patch.

| Question | Locksmith | Security tester | Section |
|---|---|---|---|
| Who asked? | the owner or tenant | the owner of the system, in writing | 1 |
| What if nobody asked? | burglary | a crime in many countries | 2 |
| Which door? | "the back door, not the safe" | the scope | 3 |
| What does the order say? | address, time, price | the permission and its rules | 4 |
| What if something goes wrong? | call the owner | stop, write it down, call | 5 |
| You notice an open door while walking by | tell the owner, don't go in | accidental find, disclosure | 6, 7 |

**Running example.** The *Lakeside Library* is a made-up town library. Its website shows the catalogue, and readers can reserve books and pay fees. The staff are a director and an IT lead, and a hosting company rents them the servers. In this lesson a reader finds a hole by accident, and the library then orders a proper test. [Lesson 03](03_web_exploitation_walkthrough.ipynb) carries it out.

## 1. Authorisation: the line between a test and a crime

**Authorisation** means that somebody who is entitled to decide has allowed you to do something. It has three parts, and all three have to be true:

1. **The right person said yes:** the *owner* of the system, or somebody who may decide for the owner.
2. **It covers what you do.** This system, this method, this time.
3. **You can prove it.** In writing, before you start.

```mermaid
flowchart TD
    A["I want to test<br/>a system"] --> B{"Is it mine,<br/>with everything<br/>behind it?"}
    B -- "yes" --> C["Test it, within the terms<br/>of your provider"]
    B -- "no" --> D{"Written permission<br/>or published rules<br/>for this target?"}
    D -- "no" --> E["Don't test.<br/>Ask first,<br/>or use a lab"]
    D -- "yes" --> F{"Target, method<br/>and time covered?"}
    F -- "no" --> G["Ask for an extension<br/>in writing, and wait"]
    F -- "yes" --> H["Test, and<br/>keep a log"]
```

**Reading the diagram:** there are only two ways to a test: you own everything, or somebody allowed exactly this. "I'm not sure" always leads to a question, never to a try.

**"Is it mine?" is harder than it sounds.** You own the code of your web shop. But it runs on a rented server, uses a payment provider and sends mail through another company. Your own code is yours. The machines of the others aren't. Large cloud providers publish what their customers may test. Read it before you point a tool at your own cloud server.

**What is not a permission.** All of these feel like one:

| It feels like a permission … | … but |
|---|---|
| "There was no password." | An unlocked door is not an invitation. |
| "The port was open, I only looked." | An open port shows that a program is listening, not that you may explore it. |
| "I work there." | Your job allows you to use the systems for your job. |
| "I wanted to help, I took nothing." | Good intentions may matter to a judge. They don't replace the permission. |
| "They have a bug bounty." | Only for the listed systems, and only if you keep the rules (section 8). |
| "A friend from the web team said it's fine." | Can your friend decide this for the company? Will they remember it in court? |

**Ethics goes further than the law.** Something can be allowed and still be wrong: reading private messages that a test happens to show you, or boasting about a customer's weak point. Three questions help. Would I do this if the owner were sitting next to me? Do I need this data to prove the point? Who gets hurt if I'm wrong?

## 2. What the law says, in general

Many countries have a law against breaking into computers. The details differ, but the core is similar. Four examples, as of December 2026, only for the basic offence. Damage, theft or attacks on important systems are punished more severely.

| Where | Law | What it forbids, in simple words | Maximum for the basic offence |
|---|---|---|---|
| **India** | [Information Technology Act, 2000](https://indiacode.gov.in/handle/123456789/496511), sections 43 and 66 (official text as of 27 June 2025) | Section 43 lists acts "without permission of the owner or any other person who is in charge", such as accessing a system, copying data or disrupting it. Whoever does this owes compensation. Section 66: if it is done *dishonestly or fraudulently*, it is a crime | 3 years in prison, or a fine of 500,000 rupees, or both |
| **United Kingdom** | Computer Misuse Act 1990, section 1 ([guidance for prosecutors](https://www.cps.gov.uk/prosecution-guidance/computer-misuse-act)) | making a computer do something in order to get access, when you *know* that this access is unauthorised | 2 years in prison |
| **USA** | Computer Fraud and Abuse Act, [18 U.S.C. § 1030](https://www.law.cornell.edu/uscode/text/18/1030) | intentionally accessing a computer "without authorization", or going beyond the authorised access, and so obtaining information | usually 1 year for a first offence; 5 years for example if it was done for financial gain |
| **European Union** | [Directive 2013/40/EU](https://eur-lex.europa.eu/eli/dir/2013/40/oj/eng), article 3 | every member state must punish intentional access "without right" that breaks a security measure, at least if the case isn't minor. The directive itself punishes nobody: the law of the member state does | the national maximum must be at least 2 years |

Four things to take away from the table:

- **Permission is the centre of all four.** The tool that you used isn't mentioned.
- **Damage isn't necessary.** Access alone can be enough.
- **Knowledge and intention matter.** A typing mistake isn't the crime. Going on after you have noticed it may be.
- **The country of the computer can count, too.** The Indian law applies to acts from abroad if the computer is located in India (section 75), and the British law can apply if the *target* is in the UK. From your desk, you can touch the laws of several countries with one command.

**Going beyond the authorised part** counts too. In the USA, the Supreme Court decided in 2021 that this means getting information from areas that are off-limits to you, such as files, folders or databases ([Van Buren v. United States](https://www.supremecourt.gov/opinions/20pdf/19-783_k53l.pdf)). So write down where the limits are.

**Other rules apply at the same time:** data protection law as soon as you see personal data, the contract with your employer or customer, the terms of a website, the rules of a university.

### Is there protection for people who look for holes in good faith?

In some places, and it is growing. The situation in December 2026:

- **USA.** Since May 2022 the Department of Justice tells its prosecutors to [decline a case](https://www.justice.gov/jm/jm-9-48000-computer-fraud) if the person did *good-faith security research*: only testing or fixing a flaw, in a way that avoids harm, and using the result mainly for more security. Demanding money for silence isn't good faith. This is an instruction for federal prosecutors, not a right that you can claim.
- **European Union.** The introduction of the directive asks the member states to make the legal detection and reporting of security gaps possible, and names *mandated testing* as a case without criminal intent. Portugal went further: a decree of December 2025 protects good-faith research under strict conditions, such as no disruption, no unnecessary copies and an immediate report ([summary by HackerOne](https://www.hackerone.com/blog/security-research-protections-portugal-uk)).
- **United Kingdom.** The government announced a legal defence for the security industry, last in its [National Cyber Action Plan](https://www.gov.uk/government/publications/national-cyber-action-plan/national-cyber-action-plan-html) of 9 December 2026. It isn't law yet.

None of this replaces a permission.

## 3. Scope: what is in, what is out, and what nobody thought of

The **scope** is the list of what may be tested. A good scope names both sides, because the interesting mistakes happen at the border. NIST calls the second half the *exclude list* and considers it crucial ([SP 800-115](https://csrc.nist.gov/pubs/sp/800/115/final)).

```mermaid
flowchart LR
    T["Tester"] --> S
    subgraph S["In scope"]
        W["Website<br/>www"]
        R["Test copy of the<br/>reservation app<br/>staging"]
    end
    subgraph O["Out of scope"]
        P["Payment provider"]
        C["Shared catalogue of<br/>12 libraries"]
        M["Staff mail at a<br/>cloud service"]
    end
    R -. "redirect to pay a fee" .-> P
    W -. "search request" .-> C
```

**Reading the diagram:** the library owns the two systems on the left. The other three belong to somebody else, so the library *can't* allow a test there, even if it wants to. The dotted arrows are the traps. You click on "pay a fee" and suddenly your tool talks to the payment provider. A scanner that follows every link needs a list of allowed names, and it must stop at everything else.

**Scope is more than a list of addresses.** It also says which *methods* are allowed, at what *time*, with which *accounts*, how *deep* you go after a find, and which *data* you may see and keep. The sample in section 4 answers all of these.

**Prefer a test copy.** Testing the live system can lock out real readers or damage real data. In a copy with invented data, nobody's private life ends up in a report. The copy must have the same version and settings as the live system, otherwise you test something else.

If you find an address that isn't on either list, for example an old server called `files-old`, it is **out**. Write to the contact: "I found this. Should it be in the scope?" Either they add it in writing, or they thank you for finding a forgotten server.

## 4. The rules of engagement: a complete sample

**Rules of engagement** (ROE) are the agreed rules for the test: who, what, when, how, and what happens if something goes wrong. For a small organisation, two pages are enough. Here is a complete invented example for the Lakeside Library. The names ending in `.example` and the IP address are reserved for documentation. If you use it as a starting point for a paid test, let a lawyer read it.

---

> **PERMISSION AND RULES FOR A SECURITY TEST**
>
> **1. Parties.** Client: Lakeside Library, represented by its director, A. Marsh. Tester: Robin Vale, independent security tester. Nobody else may carry out the test.
>
> **2. Purpose.** Find weaknesses in the reservation app before its new version goes live, and give the library a report that helps to fix them.
>
> **3. Right to give this permission.** The library declares that it owns the application and the data on the systems in section 4. The hosting company Northpier agreed to the test by mail on 14 December 2026 (attached).
>
> **4. In scope.** (a) `staging.lakeside-library.example`, the test copy of the reservation app with invented data. (b) `www.lakeside-library.example`, the public website, reading only.
>
> **5. Out of scope.** Everything that isn't listed in section 4. In particular: the payment provider, the shared catalogue, staff mail, private devices, the building, and other customers of Northpier. If a page leads to such a system, the test ends there.
>
> **6. Time.** 11 to 22 January 2027, Monday to Friday, 19:00 to 23:00 local time.
>
> **7. How to recognise the test.** All traffic comes from the address `203.0.113.24` and carries the header `X-Security-Test: Robin-Vale-2027-01`. Accounts: `test-reader-1` and `test-reader-2`, created by the library.
>
> **8. Allowed.** Reading pages; on (a) also sending changed requests by hand and with scripts, at most 5 per second, checking the open ports, logging in with the two test accounts, and reading and changing data that belongs to these accounts.
>
> **9. Not allowed.** Overloading or switching off a system; deceiving staff or readers (no phishing, no calls); guessing passwords of real people; installing programs or leaving changes behind; using a weakness to get further into the network; passing data to third parties, including online tools and AI services.
>
> **10. Proof and depth.** One example is enough to prove a weakness. The tester doesn't collect more records than necessary and doesn't open other people's data after the weakness is clear.
>
> **11. Stop at once and call** if (a) a system becomes slow or fails, (b) real personal data appears, (c) there are signs that somebody else has broken in, (d) the tester has left the scope by mistake. The test continues only after the IT lead agrees in writing.
>
> **12. Contacts.** Library: IT lead K. Brook, phone (number), reachable during all test hours; deputy: A. Marsh. Hosting: Northpier emergency line (number). Tester: Robin Vale, phone (number). The library can stop the test at any time without giving a reason.
>
> **13. Log.** The tester keeps a log with time, target and action, and gives it to the library on request.
>
> **14. Data.** Notes, screenshots and the report are stored encrypted. The report is sent encrypted to K. Brook only. The tester deletes all data by 31 March 2027 and confirms this in writing.
>
> **15. Results.** A serious weakness is reported by phone on the same day. Report by 29 January 2027: each finding with severity, steps, proof and a suggested fix. One re-test of the fixed findings by 26 February 2027.
>
> **16. Confidentiality.** Neither side publishes details without the written consent of the other. This doesn't prevent a report to an authority if the law requires it.
>
> **17. Permission.** The library permits the actions in section 8 on the systems in section 4 during the time in section 6. As long as the tester keeps these rules, the library treats the test as authorised and takes no legal action because of it. This permission can't cover systems of third parties.
>
> **18. Changes** need the written agreement of both sides, by mail at least.
>
> Place, date, signatures: A. Marsh (director) · Robin Vale (tester)

---

**What each part protects against:**

| Part | Without it … |
|---|---|
| 1, 3, 17 | … somebody signed who had no right to, and the permission is worthless |
| 4, 5 | … you test a system of a third party, and you are responsible for it |
| 6, 7 | … the hosting company sees an attack at 21:00 and disconnects the library, or calls the police |
| 8, 9 | … "test our website" means something different for each side |
| 10, 14 | … the report becomes a data leak of its own |
| 11, 12 | … something fails at night, and nobody answers the phone |
| 15 | … a serious hole stays open for two weeks, until the report is ready |

**For the owner this paper is a defence, too.** Part 7 lets the library separate the test from a real attack in the logs. If strange requests arrive from *another* address during the test, they aren't Robin's, and the library should look at them.

**Testing your own project alone?** Write a short note anyway: what I test, on which address, when, and how I put everything back.

## 5. During the test: five habits

1. **Check the target before every tool.** Copy the address from the permission, don't type it. If your tool has a list of allowed targets, fill it in.
2. **Start small.** One request by hand, look at the answer, then the script. You notice early if the system reacts badly.
3. **Keep a log while you work**, not afterwards. "20:14, staging, GET /reservations/1043 as test-reader-1, got a record of test-reader-2." It is your evidence, and it answers the question "was that you?".
4. **Prove and stop.** The proof for "I can read other people's reservations" is *one* record of the second test account, not a copy of the database.
5. **Clean up.** Delete test entries and files, and list whatever you couldn't delete.

**If you leave the scope by mistake,** stop immediately, write down the time and what happened, and call the contact. A mistake that the owner discovers alone, weeks later, looks like an attack.

**If you find traces of a real attacker,** stop as well. Don't clean up, and don't follow the traces, because you could destroy evidence. Now it is an incident of the library, and its incident plan takes over.

## 6. The accidental find: you weren't testing at all

Now the more common case. You aren't a tester, you just use a website, and something is wrong.

Sam, a reader of the library, opens the link to a reservation, `/reservations/1043`, and mistypes a digit. The page shows the name of another person and the title of a medical book. Sam did nothing wrong so far. **What Sam does in the next five minutes decides how this story goes on.**

| Do | Don't |
|---|---|
| **Stop.** Close the page. | Try 1044, 1045, 1046 "to see how bad it is". From the second number on, it is no longer an accident |
| **Write down** the address, the time, and what kind of data was visible | Save the page with the stranger's data, or send it around |
| **Look for the official contact**: `security.txt`, a security page, the privacy contact | Post it on social media "so that they react" |
| **Report soberly**: what, where, when, how to repeat it | Demand money, or set an ultimatum with a threat |
| **Say what you did and didn't do** | Exaggerate, or hide a second attempt |
| **Offer to answer questions**, and wait | Check later "whether they have fixed it", without asking |

Don't take a photo of the page either: it contains personal data of a stranger. As proof, the address and the time are enough, because the library's own log shows the rest.

**A message that works:**

> **Subject:** Security problem in the reservations page
>
> Hello, I'm a reader of your library. Today at 18:42 I mistyped the number in the address `https://www.lakeside-library.example/reservations/…` and saw the reservation of another person, with name and book title. I was logged in with my own account.
>
> I closed the page at once. I looked at one record, saved nothing, and tried no other numbers. The page probably doesn't check whom a reservation belongs to.
>
> I have told nobody else. Please confirm that you received this message. If you have questions, I'm happy to answer. If you agree, I can check once more after your repair.
>
> Sam (contact)

```mermaid
sequenceDiagram
    participant S as Sam
    participant L as Library
    participant R as Other readers
    S->>L: Day 0: report, short and sober
    L->>S: Day 1: received, thank you
    L->>L: Day 1: page switched off
    L->>S: Day 4: confirmed, repair by day 14
    L->>L: Day 12: owner check added, test written
    L->>S: Day 13: please check once
    S->>L: Day 13: fixed, my own record still works
    L->>R: Day 14: people concerned are informed
    L->>S: Day 14: thanks by name, if Sam wants
```

**Reading the diagram:** Sam sends two messages, and checks the page only after an invitation. The library does the rest, and it reacts within a day, even though the repair takes longer. (Whether and how fast the people concerned and the data protection authority must be told depends on the law of the country.)

**What if nobody answers?** Write again after a week, and try a second channel: the general contact, the data protection officer, the hosting company. If that fails too, a **coordinator** can help. That is an organisation that passes on reports, usually the national CERT (*computer emergency response team*): in India [CERT-In](https://www.cert-in.org.in/s2cMainServlet?pageid=RVDCP), in the USA and internationally the [CERT Coordination Center](https://certcc.github.io/certcc_disclosure_policy/).

## 7. Coordinated disclosure

**Vulnerability disclosure** is the question of who learns about a hole, and when. There are three answers:

| Way | What happens | Problem |
|---|---|---|
| **Private forever** | only the vendor learns about it | without pressure it may never be fixed, and users never know that they were at risk |
| **Immediate publication** | everybody learns about it at the same time | attackers have an advantage until the fix exists |
| **Coordinated disclosure** | first the vendor, then, after the fix or a deadline, the public | needs patience and communication on both sides |

Coordinated disclosure is the usual way today. The term *responsible disclosure* means nearly the same, but it sounds as if only the finder had responsibilities. The international standard for it is **ISO/IEC 29147**, on vulnerability disclosure (edition of 2018). Its partner **ISO/IEC 30111** describes how a vendor handles the reports inside the organisation.

**The deadline keeps both sides honest.** Published policies, as of December 2026:

| Who | Time until publication | Remark |
|---|---|---|
| [CERT Coordination Center](https://certcc.github.io/certcc_disclosure_policy/) | 45 days | whether a fix exists or not; exceptions are possible |
| [Google Project Zero](https://projectzero.google/vulnerability-disclosure-policy.html) | 90 days | will be 60 days from 2 February 2027 and 30 days from 3 January 2028; 7 days if attackers already use the hole |
| [CERT-In](https://www.cert-in.org.in/s2cMainServlet?pageid=RVDCP) | aims at a solution within 120 days | can change, for example if the hole is already used |

These policies are made for *products* that many people install. A hole in a single website, like the one at the library, is fixed in one place. There is often no reason to publish details at all, once the people concerned have been told.

How a published hole gets its number and its score, and how to decide what to patch first, belongs to the lesson on [vulnerability management](../05-defensive-operations/04_vulnerability_management.ipynb) in section 05.

### The other side: make it easy to report holes to you

This is the part that you can do today for your own website. Ask yourself: if Sam wanted to warn *you*, would they find an address within a minute?

**Step 1: `security.txt`.** [RFC 9116](https://www.rfc-editor.org/rfc/rfc9116.html) (April 2022) defines a small text file with a fixed place: `/.well-known/security.txt`, served over HTTPS. Two fields are required, `Contact` and `Expires`:

```text
# Lakeside Library: please report security problems here
Contact: mailto:security@lakeside-library.example
Contact: https://www.lakeside-library.example/report-a-problem
Expires: 2027-11-30T23:00:00Z
Policy: https://www.lakeside-library.example/security-policy
Preferred-Languages: en, hi
Canonical: https://www.lakeside-library.example/.well-known/security.txt
```

- `Contact` comes in the order of preference. An address needs its prefix, `mailto:` or `https:`.
- `Expires` should be less than a year ahead. An old file with a dead address is worse than none, so put the renewal into your calendar.
- **The file is not a permission to test.** The RFC says so in its own section, "No Implied Permission for Testing". What is allowed belongs in the policy.

**Step 2: a policy that people can understand.** One page is enough. A sample:

> **Reporting security problems to the Lakeside Library**
>
> Thank you for helping us to protect our readers. Write to `security@lakeside-library.example`. We answer within 3 working days and tell you every 2 weeks how it is going.
>
> **You may** test `staging.lakeside-library.example` with an account that you create yourself. **Please don't** look at other people's data, disturb the service, deceive our staff, or test systems of other companies.
>
> **If you keep these rules** and act in good faith, we regard your research as authorised and take no legal action against you. If a third party does, we will say that you acted with our permission.
>
> **Publication:** please give us 60 days. We tell our readers about serious problems ourselves, and thank you by name if you want. We are a small library and can't pay rewards.

**Step 3: somebody reads the mailbox**, also during holidays. A report that nobody reads for three weeks is a good way to make people lose patience and publish.

**When a report arrives:** say thank you, even if the tone is rough. Confirm within a few days. Reproduce it on a test system. Look into your logs for other uses of the same hole. Fix it, write a test, and tell the finder. Never answer with a threat: the next finder will tell the internet instead of you.

## 8. Labs, CTFs and bug bounties: permission with rules

Here you can practise legally, because somebody has already given the permission. It is written in the rules, so **read them first**.

| Place | Who gives the permission | Typical limits |
|---|---|---|
| **Your own code**, on your own computer | you | stay on `127.0.0.1`, use invented data |
| **The course lab** in [`docker/security-labs`](../../docker/security-labs/README.md) | you: the containers are yours | only the containers; they can't reach the internet |
| **CTF** (*capture the flag*, a competition with small tasks) | the organiser, for the tasks | the tasks, not the scoreboard, the infrastructure or other teams; no sharing of solutions while it runs |
| **Permanent practice sites** | the operator, for the practice machines | the machines, not the website around them |
| **Bug bounty** (rewards for reported holes) | the company, for the listed systems | the published scope, methods and reporting way |

**A real example of rules.** [OverTheWire](https://overthewire.org/rules/), a well-known site with free practice games, has a short list: treat everyone with respect, don't spoil the game for others, clean up the files that you created, and don't publish the passwords of the levels, not even in a walkthrough.

**Reading a bug-bounty scope.** An invented extract, with the questions that you should ask:

| The programme says | What it means |
|---|---|
| In scope: `*.shop.example` | all names below `shop.example`; what about `shop.example` itself? Ask |
| Out of scope: `status.shop.example` | an exception to the line above, probably because it runs at another company |
| No automated scanning | your favourite tool is forbidden here, also in "slow mode" |
| Test only with your own accounts | create two accounts, and use one to look at the other |

**Safe harbour** is the sentence that protects you: the company regards research within the rules as authorised and promises not to take legal action. It has limits. HackerOne, a large platform, offers its customers a [standard text](https://docs.hackerone.com/en/articles/8494525-gold-standard-safe-harbor-statement) that says openly: the company can't authorise research on the infrastructure of third parties, and third parties aren't bound by it. No safe harbour in the text? Then ask, or choose another programme. And read the scope again on the day you test, because it can change overnight.

## Visualize it

The complete life of an authorised test. The yellow boxes belong to the owner, the blue ones to the tester:

```mermaid
flowchart TD
    A["Decide what to protect<br/>and what to test"] --> B["Permission with scope,<br/>rules, contacts"]
    B --> C["Test, with a log"]
    C -- "something unexpected" --> D["Stop and call"]
    D --> E["Decide in writing:<br/>go on, change, or end"]
    E --> C
    C -- "done" --> F["Report with proof<br/>and suggested fix"]
    F --> G["Fix, and write a test"]
    G --> H["Re-test"]
    H -- "still open" --> G
    H -- "closed" --> I["Delete the data,<br/>confirm it"]
    classDef owner fill:#fff3c4,stroke:#7a6a1a,color:#222
    classDef tester fill:#d6e6f5,stroke:#1f4e79,color:#222
    class A,B,E,G owner
    class C,D,F,H,I tester
```

**Reading the diagram:** the technical part is one box, "Test, with a log". Everything around it makes the difference between a break-in and a service. There are two loops. The upper one goes back to the owner's decision whenever something unexpected happens. The lower one repeats until the hole is really closed: a report without a re-test is a list of hopes. [Lesson 03](03_web_exploitation_walkthrough.ipynb) walks through the lower half, with a complete report.

## Common mistakes

- **Starting before the signature.** "They will sign tomorrow anyway." Tomorrow somebody asks who was on the server today. Wait.
- **Accepting a permission from the wrong person.** A developer or a friendly manager may not be able to decide it. Ask who owns the system, and who signs contracts for it.
- **Forgetting third parties.** Hosting, payment, mail and shared services need their own consent, or they are out of scope.
- **Trying "just one more number", or copying "proof".** One record proves the point. A copied database makes you the second data leak.
- **Linking a report to money.** "Pay me, or I publish" is read as extortion, whatever you meant. Report first, without a condition.
- **Reading `security.txt` as an invitation.** It is a letter box. What you may test is written in the policy.
- **As an owner: having no address for reports.** Then a warning ends in the spam folder of the info address, or on social media.

## Interview corner

**Q1. What is the difference between a penetration test and an attack?**

<details><summary>Answer</summary>

The authorisation, not the technique. A penetration test has a written permission from somebody who may give it, a scope, rules, contacts, and a report whose purpose is to fix the weaknesses. The same requests without it are unauthorised access, a crime in many countries even without damage.
</details>

**Q2. What belongs in rules of engagement?**

<details><summary>Answer</summary>

Who gives the permission and why they may; systems in and out of scope; time window; how to recognise the tester (addresses, accounts); allowed and forbidden methods; depth after a find; stop rules and contacts that can be reached during the test; handling of data; report, fast reporting of serious findings, re-test; signatures.
</details>

**Q3. During a test you discover that the application talks to a server that isn't in the scope, and it looks vulnerable. What do you do?**

<details><summary>Answer</summary>

I don't touch it. I write down how I noticed it, tell the contact, and ask whether it should be added. If it belongs to the client, they can extend the scope in writing. If it belongs to a third party, the client can't allow it, and either the third party agrees or it stays out. In the report I mention the connection as an observation, without tests.
</details>

**Q4. You use a website as a normal customer and see somebody else's data. What now?**

<details><summary>Answer</summary>

Stop: no further records, no copies. Write down address, time and kind of data, and report it through the official channel, including what I did and didn't do. No threat, no demand for money, no publication. If nobody reacts, I try a second channel, then a coordinator such as the national CERT.
</details>

**Q5. Why does coordinated disclosure have a deadline?**

<details><summary>Answer</summary>

Without one, a vendor can postpone the fix forever, while users are at risk without knowing it. With immediate publication, attackers have a head start. The deadline is the compromise. As of December 2026, CERT/CC works with 45 days and Project Zero with 90, going down to 60 in February 2027. If attackers already use the hole, the time is much shorter.
</details>

## Exercises

### Exercise 1 — permission or not? (easy)

Decide for each situation: **yes**, **no**, or **ask first**, with one reason.

1. You scan the containers of the course lab on your own computer.
2. Your flatmate says "try to hack my laptop, I don't care", and leaves the room.
3. A CTF starts at 10:00. The website with the scoreboard has a login form that looks weak.
4. Your employer's intranet shows a strange error message. You are a developer in another team.
5. You run your own web shop on a rented virtual server and want to check its open ports.
6. A company has a `security.txt`, but no policy. You want to test its login page.

<details><summary>Solution</summary>

| # | Answer | Reason |
|---|---|---|
| 1 | **yes** | the containers are yours, and they are made for it |
| 2 | **ask first** | the owner agreed, but to what? Agree on what you may do and see, on a time, and get it in a message. A laptop from an employer isn't the flatmate's to give |
| 3 | **no** | the scoreboard is infrastructure, not a task |
| 4 | **no** test; report it | the job in another team is not a permission. Tell the owner of the intranet what you saw |
| 5 | **ask first**, or rather *read* first | the shop is yours, the network belongs to the provider. Many providers allow it and describe the conditions |
| 6 | **no** | the file is a contact address, not a permission (RFC 9116). Write to the contact and ask |

The usual mistake is number 6: an organisation that takes reports seriously still hasn't invited tests.
</details>

### Exercise 2 — repair a permission (medium)

You ask a small company for a written permission. This mail arrives:

> "Hi, sure, go ahead and hack our site next week, haha. Don't break anything! The guys from the hosting won't mind. Send me everything you find. Cheers, Kim, web team"

List what is missing or dangerous, and write the questions that you send back. Aim for at least seven points.

<details><summary>Solution</summary>

| Problem | Question back |
|---|---|
| Kim may not be allowed to decide this | Who is responsible for the website and can sign? |
| "Our site" is vague | Which host names exactly? Is there a test copy? |
| No exclude list | Which systems belong to others: payment, mail, shop software in the cloud? |
| The hosting company "won't mind" | Can you ask them and forward the written answer? |
| "Next week" | From which day to which day, and at what hours? |
| "Hack" and "don't break anything" | May I send changed requests? With tools? How fast? Are password guessing and phishing excluded? |
| No contact, no stop rule | Whom do I call if something fails, and is this person reachable at that time? |
| "Send me everything" | How do I send the report safely, and who gets it? |
| Nothing about accounts and data | Can I get two test accounts? What do I do if I see real customer data? |
| No re-test | May I check the fixes, and until when? |

Make it easy for Kim: send a filled-in version of the sample from section 4 and ask for a signature.
</details>

### Exercise 3 — a broken `security.txt` (medium)

A company publishes this file at `http://www.shop.example/security.txt`. Today is 26 December 2026. Find five problems and write a correct version.

```text
Contact: security@shop.example
Expires: 2025-01-31T00:00:00Z
Expires: 2028-12-31T00:00:00Z
Policy: you may test everything
```

<details><summary>Solution</summary>

1. **Place:** it belongs under `/.well-known/security.txt`. The top level is only allowed for compatibility with old practice.
2. **Protocol:** it must be served over `https`.
3. **`Contact`** needs a complete URI: `mailto:security@shop.example`.
4. **`Expires`** must appear exactly once. The first date is in the past, and the second is more than two years ahead; recommended is less than a year.
5. **`Policy`** must be a link to a page, not a sentence. And the sentence is dangerous: "everything" would include overloading the shop and the systems of other companies.

```text
Contact: mailto:security@shop.example
Expires: 2027-11-30T00:00:00Z
Policy: https://www.shop.example/security-policy
Canonical: https://www.shop.example/.well-known/security.txt
```
</details>

### Exercise 4 — what do you do now? (medium)

You are Robin and test the library with the permission from section 4. Decide for each event what you do, and name the part of the permission that tells you.

1. Tuesday, 20:10: with `test-reader-1` you can read a reservation of `test-reader-2`.
2. Wednesday, 21:30: the test copy answers more and more slowly, then not at all.
3. Thursday, 19:20: a reservation in the test copy contains a real-looking name, a street and a phone number.
4. Thursday, 22:50: a link on the test copy leads to the payment provider, and the address contains the amount: `?amount=2.50`.
5. Friday, 20:05: in a folder of the test copy you find a file that nobody from the team would have put there. It was changed yesterday at 03:12.
6. Saturday, 14:00: you have an idea what else could be wrong.

<details><summary>Solution</summary>

1. Write it down with time and request. The proof is complete, so no further records (part 10). It is a serious finding, because the live app probably has the same mistake: call on the same day (part 15).
2. Stop and call the IT lead (part 11a). Tell them exactly which requests you sent in the last minutes; the log helps (part 13). Go on only after a written yes.
3. Stop and call (part 11b). Somebody has probably copied real data into the test system. This is a finding of its own. Don't make a screenshot of the person's data.
4. Don't change the amount and send it: the payment provider is out of scope (part 5). Note the observation for the report: "The amount is part of the address. Please check whether the provider or our app verifies it." The library can clarify it with the provider.
5. Stop and call (part 11c). Don't open, move or delete the file. It may be the trace of a break-in, and now it is an incident.
6. Write the idea down and wait until Monday at 19:00 (part 6). Outside the agreed time, the same request isn't covered.
</details>

### Exercise 5 — write your own policy (hard)

Choose a project of yours that other people can reach, or invent one: a small web app with 50 users. Write (a) the `security.txt` and (b) a policy of at most 150 words. Then compare (b) with the three steps in section 7: who reads the mail in your project, and what happens on the day a report arrives?

<details><summary>Solution</summary>

One possible answer, for an invented app called *Plantlist*:

**(a)**

```text
Contact: mailto:security@plantlist.example
Expires: 2027-11-30T00:00:00Z
Policy: https://plantlist.example/security
```

**(b)** "Write to `security@plantlist.example`. I run this project in my free time and answer within 5 days. You may test `plantlist.example` with accounts that you create yourself. Please don't look at other people's data, don't overload the server, and don't test the hosting company. If you keep to this and act in good faith, I regard your test as authorised and take no legal action. Please give me 60 days before you publish. There is no money, sorry."

Check yourself: does (b) say *where* to report, what is allowed and what isn't, the safe-harbour promise, and the time until publication? Promise only what you can keep.
</details>

## Recap

- The same action is a test or a crime. The difference is a permission from the right person, for this system, this method and this time, in writing.
- The laws of India, the UK, the USA and the EU share a core: access without permission, done intentionally. Damage isn't necessary, and the place of the computer can count.
- Scope names what is in *and* what is out. Third parties are out until they agree themselves.
- During a test: check the target, start small, keep a log, prove once and stop, clean up. If something unexpected happens, stop and call.
- After an accidental find: stop, save no data, report soberly, demand nothing.
- Coordinated disclosure tells the vendor first and the public later, with a deadline. For your own sites: `security.txt`, a clear policy with a safe harbour, and somebody who reads the mail.
- CTFs, labs and bug bounties are permissions with rules. Read the rules first.

## Go deeper

- [NIST SP 800-115 — Technical Guide to Information Security Testing and Assessment](https://csrc.nist.gov/pubs/sp/800/115/final) — planning and carrying out tests; appendix B is the template for rules of engagement. From 2008, but the planning part is still useful.
- [RFC 9116 — A File Format to Aid in Security Vulnerability Disclosure](https://www.rfc-editor.org/rfc/rfc9116.html) — the definition of `security.txt`, short and readable.
- [The CERT Guide to Coordinated Vulnerability Disclosure](https://certcc.github.io/CERT-Guide-to-CVD/) — a detailed guide on who should tell whom, and when, with many difficult cases.
- [NCSC Vulnerability Disclosure Toolkit](https://www.ncsc.gov.uk/information/vulnerability-disclosure-toolkit) — the British cyber security centre helps organisations to set up a reporting channel, with a sample policy.
- [disclose.io](https://disclose.io/) — free, lawyer-reviewed texts for policies and safe harbour, and a directory of contacts.
- [Computer Misuse Act — guidance of the Crown Prosecution Service](https://www.cps.gov.uk/prosecution-guidance/computer-misuse-act) — how prosecutors read such a law, with real cases. Good for a feeling of where the limits are.

**Next:** [lesson 02 — Reconnaissance and enumeration](02_reconnaissance_and_enumeration.ipynb).
