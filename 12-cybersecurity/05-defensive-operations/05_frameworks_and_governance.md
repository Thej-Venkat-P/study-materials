# Frameworks and governance — four well-known names, what each one is for, and how a small team starts

**12 · Cybersecurity › Defensive operations · Lesson 05** · ~55 min · Level: Stretch · Prerequisites: [lesson 03 — Incident response and forensics basics](03_incident_response_and_forensics_basics.ipynb), [lesson 04 — Vulnerability management](04_vulnerability_management.ipynb) · updated: 2026-12-27

## What you'll learn

- Tell four names apart that are often mixed up: **NIST CSF 2.0**, **CIS Controls v8.1**, **ISO/IEC 27001:2022** and **SOC 2**.
- Know who asks for which one, and what you hold in your hand at the end.
- Write a small **profile**: where we are today, where we want to be, and what is missing.
- Read a certificate or an audit report with the right questions, instead of only looking for the logo.
- Do a piece of work **once** and use its evidence for all four.
- Start with a team of three people and no budget for consultants.

This is a map, not legal advice. Which laws and contracts apply to a real company is a question for a lawyer.

## Big picture

It is Tuesday, 22 December 2026. *Saltmarsh Bikes*, our made-up bike-rental company with 40 employees, is still cleaning up after the ransomware of 13 December ([lesson 03](03_incident_response_and_forensics_basics.ipynb)). Then an e-mail arrives. *Blue Tram Hotels*, a made-up hotel chain, wants bikes for its guests at twelve hotels. It would be the biggest contract Saltmarsh ever had. A form is attached:

1. Are you certified under ISO 27001, or do you have a SOC 2 report?
2. Which security framework do you follow?
3. When did you last test that you can restore your backups?
4. Who is responsible for security in your company?

IT at Saltmarsh knows firewalls and backups. But nobody there has ever answered a form like this. Is it a trap? Do they need a certificate by January?

**Think of a bike workshop.** Four different papers could hang on its wall:

| Paper on the wall | What it does | Its counterpart in security |
|---|---|---|
| A drawing of a bike with the names of all parts | everybody uses the same words, and you see what you forgot | NIST CSF |
| A list "do these jobs first, then those" | tells you what to do on Monday | CIS Controls |
| A rule book for how the workshop is **run**, and a certificate from an outside inspector | shows that work is planned, checked and improved | ISO/IEC 27001 |
| A report: "I examined the brake checks from January to June. Here is what I found." | shows a customer what was really done | SOC 2 |

None of the four papers repairs a bike. But each one answers a question that the others don't.

**Governance** is the word for the layer above the technology: who decides, who is responsible, which risks we accept, and how we notice that something isn't being done. The missing owner of the backup in lesson 03 wasn't a technical problem. It was a governance problem.

## 1. Four names side by side

| | NIST CSF 2.0 | CIS Controls v8.1 | ISO/IEC 27001:2022 | SOC 2 |
|---|---|---|---|---|
| Publisher | NIST, a US government institute | Center for Internet Security, a US non-profit | ISO and IEC, the international standards bodies | AICPA, the US institute of accountants |
| Current edition | [26 February 2024](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.29.pdf) | [24 June 2024](https://www.cisecurity.org/insights/white-papers/cis-critical-security-controls-v8-1) | [edition 3, 25 October 2022](https://webstore.iec.ch/en/publication/79694), plus a one-page [amendment of February 2024](https://webstore.iec.ch/en/publication/92579) | [criteria of 2017, with points of focus revised in 2022](https://www.aicpa-cima.com/resources/download/2017-trust-services-criteria-with-revised-points-of-focus-2022) |
| Kind of document | **outcomes**: what should be true | **actions**: what to do, in which order | **requirements** for a management system | an **examination** and its report |
| Size | 6 functions, 22 categories, 106 subcategories | 18 controls, 153 safeguards in 3 groups | 19 pages; Annex A lists 93 controls | up to 5 topics |
| What you get | a profile that you write yourself | a list with ticks | a certificate from a certification body | a report from an independent accountant (CPA) |
| Price of the text | free | free for your own use | you buy it | free account needed |

(As of 27 December 2026. The numbers of categories and subcategories are counted in the published PDF.)

Two things in this table save long discussions:

- **The first two are tools for yourself.** NIST says clearly that it [doesn't offer certifications or endorsements](https://www.nist.gov/cyberframework/faqs) for the CSF. So "NIST CSF certified" on a website is a reason to ask what is meant.
- **The last two need somebody from outside.** You can't give yourself an accredited certificate or a SOC 2 report.

And there is a fifth pile of paper that comes **before** all four: obligations. A framework is a choice. A law or a contract isn't.

| Obligation | What it asks, very roughly | For Saltmarsh? |
|---|---|---|
| [GDPR, Article 32](https://gdpr-info.eu/art-32-gdpr/) | measures that fit the risk; among others, being able to restore access to personal data in time, and **testing regularly** whether the measures work | yes, it stores data of its customers |
| [PCI DSS](https://www.pcisecuritystandards.org/merchants/) | rules for card payments, meant for everybody who takes part, whatever the size. Who has to *prove* it is decided by the card brands. | yes; ask the bank that handles the payments |
| [NIS2](https://digital-strategy.ec.europa.eu/en/policies/nis2-directive) (EU) | risk management and incident reports, as a rule for **medium and large** organizations in listed sectors (changes were proposed in January 2026) | has to be checked, not guessed |
| Contracts and insurance | whatever was signed | read them |

```mermaid
flowchart TD
  Q["Which question do you have?"]
  Q -->|"What MUST we do?"| L["Laws, contracts, insurance"]
  Q -->|"What do we forget?<br/>How do we talk to the boss?"| N["NIST CSF 2.0<br/>map of outcomes"]
  Q -->|"What do we do on Monday?"| C["CIS Controls v8.1<br/>ordered actions"]
  Q -->|"How do we run security<br/>as a routine, with a certificate?"| I["ISO/IEC 27001<br/>management system"]
  Q -->|"How do we show customers<br/>that our controls worked?"| S["SOC 2<br/>examination report"]
```

**Reading the diagram:** start with your question, never with the logo. Most teams have more than one question, so they use more than one box. That's normal: the boxes don't compete.

**For you:** when somebody says "we do ISO" or "we do NIST", ask: "To answer which question?" It's a friendly question, and it often shows that nobody has decided that yet.

## 2. NIST CSF 2.0: the map

The *Cybersecurity Framework* describes **outcomes**, sentences about what should be true. An example, with its ID: PR.DS-11, "Backups of data are created, protected, maintained, and tested." It doesn't say with which program or how often. The document warns the reader itself: the outcomes are "not a checklist of actions to perform", and their order says nothing about sequence or importance.

There are six groups, called **functions**. If you worked through this track, you know most of them already:

| Function | The question behind it | Where you met it |
|---|---|---|
| **Govern** (GV) | Who decides, who is responsible, what do we expect from suppliers? | this lesson |
| **Identify** (ID) | What do we have, and what could go wrong? | [threat modeling](../01-foundations/02_threat_modeling.md), [lesson 04](04_vulnerability_management.ipynb) |
| **Protect** (PR) | What lowers the chance and the damage? | [hardening](../04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb), [authentication](../03-web-application-security/04_authentication_and_sessions.ipynb) |
| **Detect** (DE) | How do we notice an attack? | lessons [01](01_logging_and_monitoring.ipynb) and [02](02_detection_engineering.ipynb) |
| **Respond** (RS) | What do we do during an incident? | [lesson 03](03_incident_response_and_forensics_basics.ipynb) |
| **Recover** (RC) | How do we get back to work? | [lesson 03](03_incident_response_and_forensics_basics.ipynb) |

```mermaid
flowchart TD
  GV["GOVERN<br/>decide, assign, check"]
  GV --> ID["IDENTIFY"]
  GV --> PR["PROTECT"]
  GV --> DE["DETECT"]
  GV --> RS["RESPOND"]
  GV --> RC["RECOVER"]
  RS -.-> IM["Improvements<br/>(a part of IDENTIFY)"]
  RC -.-> IM
```

**Reading the diagram:** Govern informs the other five. NIST draws it as a ring in the middle of a wheel. The five aren't phases that you finish one after the other. Identify, Protect and Detect go on all the time, like Govern. Respond and Recover have to be **ready** all the time, and start when an incident happens. The dotted arrows are the review from [lesson 03](03_incident_response_and_forensics_basics.ipynb): what we learned becomes an improvement, and CSF 2.0 files improvements under Identify.

### A profile: today, target, gap

The most useful tool in the CSF is the **Organizational Profile**. You choose the outcomes that matter to you, write down the state of today (*Current Profile*) and the state you want (*Target Profile*). The difference is your work plan. Here is a part of the profile of Saltmarsh, written on 22 December:

| Outcome (CSF ID) | Today | Target, 31 March 2027 | Gap |
|---|---|---|---|
| Leadership is responsible for cyber risk (GV.RR-01) | "IT does that" | the managing director answers for it, in writing | one decision |
| Requirements from laws and contracts are known (GV.OC-03) | nobody has a list | one page: GDPR, card payments, insurance, big customers | two afternoons |
| Users are authenticated (PR.AA-03) | second factor for portal and VPN since 18 December | also for the administrator accounts of all cloud services | small |
| Access follows least privilege (PR.AA-05) | shared account `workshop` still exists | personal accounts only | planned for 15 January |
| Backups are created, protected, maintained and tested (PR.DS-11) | one backup, connected all the time; nobody owns the task | second copy offline, restore tested every quarter | **big, and no owner** |
| Computers, software and their data are monitored (DE.CM-09) | logs exist, nobody is alerted | alerts with the rules of [lesson 02](02_detection_engineering.ipynb) | medium; the first rule is due on 8 January |

**What just happened:** the table fits on one page, and the managing director can read it. The biggest gap isn't the most technical one. It's the backup without an owner, and now it stands in a row that people outside IT look at.

A profile is also something you can show. NIST names exactly this use: a Current Profile can inform business partners or possible customers about your abilities and known gaps. For question 2 of the hotel chain, that's an honest answer.

### Tiers, and a common misunderstanding

The CSF also has four **Tiers**: *Partial* (1), *Risk Informed* (2), *Repeatable* (3) and *Adaptive* (4). They describe how strictly an organization manages its risks: from "we react when something happens" to "we adapt all the time". They look like school grades, but they aren't. NIST encourages a higher Tier when the risks or the obligations are greater, or when the benefit is worth the cost. A bike rental that chooses Tier 2 on purpose hasn't failed.

## 3. CIS Controls v8.1: the list for Monday

The profile says *where* the gaps are. It doesn't say what to do first. That's the strength of the [CIS Controls](https://www.cisecurity.org/controls). They are actions, called **safeguards**, and they come in three **Implementation Groups**:

```mermaid
flowchart LR
  A["IG1<br/>56 safeguards<br/>essential cyber hygiene<br/>every organization"]
  B["IG2<br/>+74 = 130<br/>more to protect, people<br/>who manage and protect IT"]
  C["IG3<br/>+23 = 153<br/>all safeguards<br/>security specialists"]
  A --> B --> C
```

**Reading the diagram:** each group contains the one before it. CIS recommends that [every organization starts with IG1](https://www.cisecurity.org/controls/implementation-groups/ig1). It calls these 56 safeguards "essential cyber hygiene". That's a little more than a third of the full list (56 of 153, or 37%).

Would it have helped in December? Let's put the attack of [lesson 03](03_incident_response_and_forensics_basics.ipynb) next to the [description of the safeguards](https://cas.docs.cisecurity.org/en/latest/):

| What happened | Safeguard that aims at it | Group |
|---|---|---|
| 9 Dec: login to the staff portal with a stolen password | 6.3 second factor for applications that are reachable from outside | IG1 |
| 10 Dec: login to the VPN with the same person's password | 6.4 second factor for remote access to the network | IG1 |
| 10 Dec: the shared account `workshop` is used | 5.1 list of all accounts, with the name of a person, checked at least every quarter | IG1 |
| 9 to 13 Dec: nobody looks at the logs | 8.11 look through the logs at least once a week | IG2 |
| 11 Dec: 38 GB leave the company | 13.6 collect data about network traffic, look at it and raise alerts | IG2 |
| 13 Dec: the backup job is deleted | 11.4 one copy of the backup is isolated | IG1 |
| 14 Dec: does the restore work? | 11.5 test a restore at least every quarter | IG2 |

**What just happened:** two things worth remembering.

- **The first group aims at the first step.** With a second factor, the stolen password alone wouldn't have been enough on 9 December. Everything below that row would have become much less likely.
- **IG1 isn't the end.** Reading logs and testing restores only come in IG2. Saltmarsh has just learned why both matter. So it takes IG1 plus these two. The groups are a recommendation for the order, and you may take something earlier when your own risk says so.

And one trap: from the first foreign login to the encryption, only a little more than four days passed. Somebody who reads the logs every Monday could have done everything right on paper and still come too late. "Weekly" is the minimum of the safeguard, not a guarantee. That's why [lesson 02](02_detection_engineering.ipynb) built alerts.

## 4. ISO/IEC 27001: the way you run it

ISO/IEC 27001 asks a different question: is security a **routine** here, or does it depend on one motivated person? The standard contains [requirements for an information security management system](https://webstore.iec.ch/en/publication/79694), in short **ISMS**. That sounds like software. But it means the way a company works: how it finds its risks, decides, writes down, checks, and improves.

```mermaid
flowchart LR
  S["Scope:<br/>which part of<br/>the company?"] --> R["Risks:<br/>find, assess,<br/>decide"]
  R --> D["Do:<br/>controls run,<br/>evidence is kept"]
  D --> K["Check:<br/>internal audit,<br/>management looks at it"]
  K --> M["Improve:<br/>fix the cause"]
  M --> R
```

**Reading the diagram:** the circle never ends. The certificate doesn't say "this company is secure". It says that this circle turns in the described part of the company, and that an outside auditor has seen it.

Three terms that come up in every conversation:

- **Scope.** The part of the company that the system covers. It can be everything, or only one department.
- **Annex A.** A reference list of controls at the end of the standard. Since the edition of 2022 it follows ISO/IEC 27002:2022, with [93 controls in 4 groups](https://www.pca.gov.pl/storage/file/core_files/2023/9/18/be9eb808c58aad91f1a6dc8bad20a555/iaf_md26_2023.pdf) (before: 114 in 14; source: rules of the accreditation bodies, here in the Polish translation). You compare your own list with it, so that nothing necessary is left out by accident.
- **Statement of Applicability (SoA).** Your answer to that list: which controls do we use, which not, and why?

The controls may differ from company to company. The way of working may not: whoever claims to conform to the standard can't leave out any requirement of its main part, clauses 4 to 10.

**The certificate.** Certification bodies audit in two stages: first the documents, then the practice. After that, the certificate is typically valid for three years, with a smaller audit every year in between ([ENISA described this pattern](https://www.enisa.europa.eu/sites/default/files/publications/Security%20certification%20practice%20in%20the%20EU.%20A%20case%20study.pdf) in 2013).

If a supplier shows you a certificate, read four lines:

| Line | Question | Bad sign |
|---|---|---|
| Scope | Is the service that *we* use in it? | "human resources department in Porto", and you're buying hosting in Berlin |
| Edition | 2022? | 2013: certificates for the old edition were only possible [until the end of October 2025](https://www.rva.nl/en/nieuws/transition-information-security-management-systems-iso-iec-270012022/) |
| Validity | Is today between the two dates? | expired "but the new one is coming" |
| Issuer | Is the certification body itself accredited? | nobody can say by whom |

Who asks for it? Typically larger customers and public tenders. That's a rule of thumb: this lesson found no reliable count.

## 5. SOC 2: the report of an examination

SOC 2 isn't a certificate and not a list of measures. It is an [examination by a licensed, independent CPA](https://www.aicpa-cima.com/news/article/aicpa-proposes-update-of-soc-2-r-trust-services-criteria-to-enhance-the-relevance-usability-and-value-of-cpas-reports) (*certified public accountant*, the American license for accountants). The result is a **report** about a company that provides a service to others. It covers up to five topics: **security, availability, processing integrity** (does the system calculate correctly and completely?), **confidentiality** and **privacy**.

Customers and business partners of service companies [often ask for it](https://www.aicpa-cima.com/cpe-learning/publication/soc-2-reporting-on-an-examination-of-controls-at-a-service-organization-relevant-to-security-availability-processing-integrity-confidentiality-or-privacy): their data lies on somebody else's computers. There are [two types](https://www.journalofaccountancy.com/newsletters/2016/jun/3-face-of-soc/), and the difference matters more than anything else in the report:

| | Type 1 | Type 2 |
|---|---|---|
| Question | Are the controls **designed** sensibly? | … and did they really **work**, over a period? |
| Time | one day | a period, for example six months |
| Evidence | description, rules, settings | also the auditor's tests and their results |
| In the workshop | "The plan for the brake checks is good." | "I looked at the brake checks from January to June. Two were missing." |

Use of a SOC 2 report is generally restricted, so expect to sign something before you get one. For the public there is **SOC 3**: [the same topics, less detail, free to distribute](https://www.aicpa-cima.com/topic/audit-assurance/audit-and-assurance-greater-than-soc-3).

### A period is made of days

Type 2 means that evidence has to exist for the whole period. You can't produce it afterwards. Let's make that visible. Saltmarsh imagines a period from January to June 2027, and we count the days that **no proof covers**. This is our own simple measure, not a rule of the AICPA: a real auditor picks samples and uses judgment.

```python
from datetime import date, timedelta

def uncovered(proofs, start, end, every):
    """Days from start to end (both included) that no proof covers.
    A proof covers its own day and the following every-1 days."""
    if every < 1 or end < start:
        raise ValueError("every must be at least 1, and end must not be before start")
    days = [start + timedelta(days=n) for n in range((end - start).days + 1)]
    return [d for d in days if not any(p <= d < p + timedelta(days=every) for p in proofs)]

jan1, day = date(2027, 1, 1), timedelta(days=1)
tests = [
    ("next proof exactly on time (day 92)", [jan1, jan1 + 92 * day], jan1 + 100 * day, 0),
    ("next proof one day late (day 93)",    [jan1, jan1 + 93 * day], jan1 + 100 * day, 1),
    ("period ends on the last covered day", [jan1],                  jan1 + 91 * day,  0),
    ("period ends one day later",           [jan1],                  jan1 + 92 * day,  1),
    ("no proof at all, period of one day",  [],                      jan1,             1),
    ("a proof after the period",            [jan1 + 1 * day],        jan1,             1),
]
for name, proofs, end, expected in tests:
    got = len(uncovered(proofs, jan1, end, 92))
    print("ok   " if got == expected else "WRONG", name, "->", got)
```

```text
ok    next proof exactly on time (day 92) -> 0
ok    next proof one day late (day 93) -> 1
ok    period ends on the last covered day -> 0
ok    period ends one day later -> 1
ok    no proof at all, period of one day -> 1
ok    a proof after the period -> 1
```

**What just happened:** "every quarter" became a number: at most 92 days from one proof to the next, because the longest quarter has 92 days. The tests check the exact borders, day 92 and day 93. That's where mistakes in rules about dates usually hide. Now three controls of Saltmarsh:

```python
start, end = date(2027, 1, 1), date(2027, 6, 30)
mondays = [date(2026, 12, 28) + timedelta(weeks=n) for n in range(27)]
skipped = {date(2027, 3, 29), date(2027, 4, 5)}          # the only reader was on holiday
controls = [
    ("restore test",  92, [date(2027, 1, 15), date(2027, 4, 16)]),
    ("access review", 92, [date(2026, 12, 18), date(2027, 3, 19), date(2027, 6, 21)]),
    ("log review",     7, [m for m in mondays if m not in skipped]),
]
print("days in the period:", (end - start).days + 1)
for name, every, proofs in controls:
    missing = uncovered(proofs, start, end, every)
    first, last = (missing[0], missing[-1]) if missing else ("-", "-")
    print(f"{name:14s} proofs: {len(proofs):2d}   days without proof: {len(missing):2d}   from {first} to {last}")
```

```text
days in the period: 181
restore test   proofs:  2   days without proof: 14   from 2027-01-01 to 2027-01-14
access review  proofs:  3   days without proof:  2   from 2027-06-19 to 2027-06-20
log review     proofs: 25   days without proof: 14   from 2027-03-29 to 2027-04-11
```

**What just happened:** three gaps with three different causes.

- **Restore test:** the period began before the control did. Let a control run first, and start the period afterwards.
- **Access review:** two days late, over a weekend. An entry in the calendar a week earlier solves it.
- **Log review:** 25 good proofs, and a hole of two weeks, because only one person does it. This is the most important one. It isn't a problem of evidence: in those two weeks, really nobody looked.

**What is moving:** on 28 October 2026 the AICPA [proposed new criteria for SOC 2](https://www.aicpa-cima.com/news/article/aicpa-proposes-update-of-soc-2-r-trust-services-criteria-to-enhance-the-relevance-usability-and-value-of-cpas-reports). Comments are possible until 15 January 2027. If they are approved, they apply to examinations that begin on or after 31 December 2027, or earlier for those who want to. Among other things, the draft adds considerations for AI systems. Today, the criteria of 2017 are still the valid ones.

## 6. One piece of work, many answers

Here is the good news for a small team: the four documents overlap a lot. Take the restore test that Saltmarsh does on 15 January. IT restores twenty files and the booking database to an empty machine, compares them, and writes half a page: date, person, what was restored, how long it took, what went wrong.

```mermaid
flowchart LR
  T["Restore test, 15 January<br/>half a page of evidence:<br/>date, person, result, time"]
  T --> A["NIST CSF: PR.DS-11<br/>backups are tested"]
  T --> B["CIS 11.5<br/>test at least quarterly"]
  T --> C["ISO 27001<br/>a chosen control runs<br/>and is checked"]
  T --> D["SOC 2, availability<br/>evidence for the period"]
  T --> E["GDPR Art. 32<br/>restore in time,<br/>test regularly"]
  T --> F["Blue Tram Hotels<br/>answer to question 3"]
```

**Reading the diagram:** one piece of work on the left, six who ask on the right. If you start on the right, with one folder per standard, you write the same half page six times.

So keep **one** list of your controls, and give each control a few extra columns: owner, how often, where the evidence is, and which documents it answers. CIS and NIST publish tables that connect their documents with others ("mappings"). They are a good start, but check the rows you use: "is related to" doesn't mean "fulfils".

**For you:** good evidence is a by-product. A ticket, a log line or a report with a date is enough. If somebody has to collect screenshots in the week before the audit, the control probably doesn't run.

## 7. How a small team starts

Saltmarsh has three people in IT, and the hotel chain is waiting. This is the plan for the first 90 days of 2027, up to 31 March:

| When | Step | Result | Who |
|---|---|---|---|
| Week 1 | Name one responsible person from the management, and one deputy | two names | managing director |
| Weeks 1–2 | Collect obligations: laws, contracts, insurance, card payments | one page | office manager |
| Until 15 January | Finish the urgent actions from the review: second backup, first restore test, no more shared account | evidence with dates | IT |
| Weeks 2–3 | List what you have: devices, services, accounts, suppliers | one table | IT |
| Weeks 3–4 | Write the CSF profile, 10 to 15 outcomes, not 106 | today, target, gap | IT and management |
| Weeks 4–12 | Close more gaps with CIS IG1, most important first, plus more alerts for the logs | evidence with dates | IT |
| Week 6 | Write **one page** of policy | rules that people read | management |
| Week 12 | Meet for an hour: what is done, what isn't, which risks do we accept? | signed risk register | everybody |

**The one-page policy.** A policy says what is expected and who decides. It doesn't explain how to click. For example: "Everybody has a personal account. Remote access needs a second factor. Whoever suspects something calls IT, at any hour, and never gets into trouble for it. Exceptions are approved by the managing director, in writing, with an end date."

**The risk register.** A list of the risks you know, each with a decision. The four possible decisions come from the [foundations section](../01-foundations/02_threat_modeling.md): avoid, reduce, transfer, accept.

| Risk | Decision | Owner | Next look |
|---|---|---|---|
| An attacker deletes the only backup | reduce: second copy offline, restore test every quarter | T. Okafor | 15 January 2027 |
| The hosting company in Berlin fails for days | reduce: export of the bookings every night, phone list on paper | I. Duarte | 28 February 2027 |
| A customer is hurt and sues | transfer: insurance | managing director | 30 June 2027 |
| An old label printer gets no more updates | accept: own network, no internet | managing director | 31 March 2027 |

**What just happened:** the backup has an owner now. And look at the last row. *Accept* is a full decision, if a person with the right to decide signs it, and if it has a date on which somebody looks again. Without a date it's only forgetting.

### And the certificate?

```mermaid
flowchart TD
  A["Somebody asks for<br/>a certificate or report"] --> B{"Law or signed<br/>contract?"}
  B -->|yes| C["Plan it: scope, time, money"]
  B -->|no| D{"Would they accept<br/>honest answers plus<br/>evidence?"}
  D -->|yes| E["Send profile, plan<br/>and last restore test"]
  D -->|no| F{"Do several customers<br/>ask for the same one?"}
  F -->|yes| C
  F -->|no| G["Compare the cost with<br/>this one contract"]
```

**Reading the diagram:** a certificate is a business decision, not a technical one. The first question is always whether it's really required. A form often says "certified, **or** describe your measures".

Saltmarsh calls Blue Tram Hotels and asks. The answer: a certificate would be nice, but the hotels can live without one if a second factor and tested backups exist. So the company sends its profile, the plan with dates, and promises the report of the restore test for 15 January. It also mentions the incident of 13 December, together with what has changed since. That is more useful to the hotels than "yes" in all boxes, and it's true.

## 8. Compliant isn't the same as secure

**Compliance** means: we fulfil what a document demands. **Security** means: the attack doesn't work, or we notice it in time. They overlap, but neither contains the other.

- **Compliant and still open.** Scope: the forgotten server isn't in it. Time: the audit ended in June, the new hole appeared in July. Paper: the policy demands a second factor, and one old service doesn't support it.
- **Quite secure and not compliant.** A careful team without a single written line. It works until the one person who knows everything is on holiday.

A report also doesn't take over your risk. An [article of 2016](https://www.journalofaccountancy.com/newsletters/2016/jun/3-face-of-soc/) in the AICPA's own journal says that a SOC report gives useful information for judging the risk, but doesn't relieve the customer of the responsibility for it. And the value of a paper depends on the person who signed it. On 27 December 2026 the AICPA had a [notice on its SOC page](https://www.aicpa-cima.com/resources/landing/system-and-organization-controls-soc-suite-of-services): it was looking into anonymous allegations about a vendor of compliance services. Nothing is proven by that. But the notice asks for SOC services to be evaluated thoroughly, and that's good advice at any time.

**So what are frameworks good for?** They make you look at places you don't like to look at, they give you words that management understands, and they keep things running when nobody feels like it. Use them as a floor under your feet, not as the ceiling.

## Visualize it

The whole lesson in one picture, read from top to bottom:

```mermaid
flowchart TD
  O["Obligations<br/>laws, contracts, insurance"] --> G["Governance<br/>owner, policy, risk decisions"]
  G --> P["CSF profile<br/>today, target, gap"]
  P --> C["CIS safeguards<br/>IG1 first"]
  C --> E["Evidence<br/>one list, dates, owners"]
  E --> H["Honest answers<br/>to customers"]
  E --> I["ISO/IEC 27001<br/>certificate, if needed"]
  E --> S["SOC 2<br/>report, if needed"]
  E -.->|"gaps found"| G
```

**Reading the diagram:** certificate and report are at the bottom, not at the top. Teams that start with them have to build everything above in a hurry. The dotted arrow is the most important line: what the evidence shows goes back to the people who decide.

## Common mistakes

- **Starting with the logo.** "We need ISO" is not a goal. First the question, then the document.
- **Treating the CSF as a checklist with 106 boxes.** Choose what matters for you, and write down why.
- **A policy of 60 pages, copied from the internet.** Nobody reads it, and an auditor measures you by what it promises.
- **Accepting a certificate without reading the scope.** The logo is the same for a whole company and for one office.
- **Confusing type 1 and type 2.** A type 1 report says nothing about whether the controls worked over months.
- **Collecting evidence at the end.** A missing log review in March can't be done in June.
- **A control with one person.** Holidays and illness are predictable. Name a deputy.
- **Ticking "yes" in a customer's form because it's easier.** That promise can become part of the contract.

## Interview corner

**What is the difference between NIST CSF, CIS Controls, ISO 27001 and SOC 2?**
<details><summary>Answer</summary>

The CSF describes outcomes and gives a common language; you write a profile for yourself, and there is no certification by NIST. The CIS Controls are concrete actions in a recommended order, in three groups. ISO/IEC 27001 contains requirements for a management system, and an accredited body can certify it. SOC 2 is an examination by an independent CPA; the result is a report about the controls of a service provider. They complement each other: one set of controls and evidence can serve all four.
</details>

**SOC 2 type 1 or type 2: what is the difference, and which one would you ask a supplier for?**
<details><summary>Answer</summary>

Type 1 looks at the description and the design of the controls on one date. Type 2 also examines whether they worked over a period, and contains the auditor's tests and results. For a supplier that holds important data I would ask for type 2 and read: the period, the topics covered, the exceptions the auditor found, and what the supplier expects *us* to do. A type 1 report is acceptable as a first step for a young company, with a date for type 2.
</details>

**A supplier sends you its ISO 27001 certificate. What do you check?**
<details><summary>Answer</summary>

Scope first: does it cover the service and the locations we use? Then the edition (2022), the validity, and whether the certification body is accredited. I'd ask for the Statement of Applicability, or at least for the parts that matter to us. And I'd still ask two or three direct questions, for example about the last restore test and how they tell us about an incident. The certificate shows a working management system, not the absence of holes.
</details>

**You are the first person for security in a company with 40 employees. What do you do in the first three months?**
<details><summary>Answer</summary>

Find a responsible person in the management. Collect the obligations. Make a list of devices, services, accounts and suppliers. Write a short CSF profile with 10 to 15 outcomes. Then work through CIS IG1, starting with a second factor for everything reachable from outside, updates, and an isolated backup, and add a restore test early. At the end there's a one-page policy, a small risk register with owners and dates, and a meeting that decides what comes next. No certificate before a customer or a law really needs it.
</details>

**Why does CSF 2.0 have a function called Govern?**
<details><summary>Answer</summary>

Because the other five need decisions: what risk is acceptable, who is responsible, what is expected from suppliers, and who checks. Govern informs how the organization achieves and prioritizes the outcomes of the other five. Example: the best backup program doesn't help if nobody owns the task "test a restore".
</details>

**Can a company be compliant and still be hacked?**
<details><summary>Answer</summary>

Yes. An audit covers a scope, a period and a sample. The attacker can use what lies outside, what is new since then, or a person. That doesn't make compliance useless: it enforces basics and routine. But I would measure security with other questions too, for example how fast we notice and fix something, and whether restores and exercises really work.
</details>

## Exercises

### Exercise 1 — which one fits? (easy)

Choose the best starting point: law or contract, NIST CSF, CIS Controls, ISO/IEC 27001, or SOC 2.

1. "We have two hours a week. What should we switch on first?"
2. "The board wants one page: how good are we, and what is missing?"
3. "Our American customers give us their data. They want to see that our controls worked in the last half-year."
4. "How quickly do we have to report a leak of customer data?"
5. "A public tender demands an accredited certificate for our management system."

<details><summary>Solution</summary>

1. **CIS Controls**, IG1: actions in a recommended order.
2. **NIST CSF**: a profile with today, target and gap.
3. **SOC 2**, type 2, because of "worked in the last half-year".
4. **Law and contracts**: no framework answers this. In the EU, Article 33 of the GDPR ([lesson 03](03_incident_response_and_forensics_basics.ipynb)) is the first place to look.
5. **ISO/IEC 27001**.
</details>

### Exercise 2 — read the small print (easy)

Three suppliers want to host the booking website. Today is 27 December 2026. What is wrong, or what do you ask?

- **A:** "ISO/IEC 27001:2013, valid until August 2027, scope: all data centers."
- **B:** "ISO/IEC 27001:2022, valid until May 2028, scope: accounting department, head office."
- **C:** "Our platform is officially certified by NIST under CSF 2.0. We also have a SOC 2 type 1 report."

<details><summary>Solution</summary>

- **A:** the old edition. Certificates for it were only possible until the end of October 2025, whatever date is printed on it. Ask for the current one.
- **B:** the certificate can be perfectly genuine, but the hosting isn't in its scope. For our decision it says almost nothing.
- **C:** NIST doesn't certify anybody under the CSF, so ask what is meant. The type 1 report is real information, but only about the design on one date. Ask when a type 2 report is planned.
</details>

### Exercise 3 — the exact day (medium)

Use the rule from section 5: a proof covers its own day and the following 91 days.

1. The last restore test was on 10 May 2027. On which day is the next one due at the latest, so that no day is uncovered?
2. The test really happens on 11 August. How many days are uncovered?
3. A colleague says: "Four tests a year are always enough." Give an example that shows the opposite.

<details><summary>Solution</summary>

1. 10 May + 92 days = **10 August 2027** (21 days left in May, 30 in June, 31 in July, and 10 in August make 92).
2. **One**: 10 August itself. The test of May covers up to and including 9 August, the new one starts on 11 August.
3. Tests on 1, 2, 3 and 4 January 2027: four tests, but the last one covers only up to 5 April. From 6 April on, the rest of the year is uncovered. Counting proofs isn't enough. The **distance** between them matters.
</details>

### Exercise 4 — write three rows of a profile (medium)

Take a place you know: your own laptop and accounts, a club, or a small company. Choose one outcome each from Protect, Detect and Recover. Write down today, target with a date, and the gap. Then mark the row you'd start with, and say why.

<details><summary>Solution</summary>

One possible answer, for a private laptop:

| Outcome | Today | Target, 31 January | Gap |
|---|---|---|---|
| Users are authenticated (PR.AA-03) | long password, no second factor for e-mail | second factor for e-mail and the password manager | 20 minutes |
| Potentially adverse events are noticed (DE.CM-09) | messages about new logins go to an old address | messages reach me on the phone | 10 minutes |
| Backups are verified before they are used (RC.RP-03) | backup on a disk, never tested | five files restored and opened | one hour |

Start with the e-mail account: whoever controls it can reset most other passwords. A good answer has a date in every target, and a "today" that is honest, including the things that already work.
</details>

### Exercise 5 — a register that can't lie (hard)

Write `problems(entry, today)` for the risk register. An entry is a dictionary with `owner`, `decision` and `review` (a `date`). Return a list with these texts, in this order, if they apply: `"no owner"` (missing, or only spaces), `"unknown decision"` (not one of avoid, reduce, transfer, accept), `"no review date"` (missing, or not a date), `"review overdue"` (before `today`). Which test cases do you need at the borders?

<details><summary>Solution</summary>

```python
from datetime import date

DECISIONS = {"avoid", "reduce", "transfer", "accept"}

def problems(entry, today):
    found = []
    if not (entry.get("owner") or "").strip():
        found.append("no owner")
    if entry.get("decision") not in DECISIONS:
        found.append("unknown decision")
    review = entry.get("review")
    if type(review) is not date:
        found.append("no review date")
    elif review < today:
        found.append("review overdue")
    return found

today = date(2027, 3, 31)
good = {"owner": "T. Okafor", "decision": "reduce", "review": date(2027, 6, 30)}
tests = [
    (good, []),
    ({**good, "review": today}, []),                                 # border: due today is not overdue
    ({**good, "review": date(2027, 3, 30)}, ["review overdue"]),     # border: one day later it is
    ({**good, "owner": "   "}, ["no owner"]),
    ({**good, "owner": None}, ["no owner"]),
    ({**good, "decision": "ignore"}, ["unknown decision"]),
    ({**good, "review": "soon"}, ["no review date"]),
    ({}, ["no owner", "unknown decision", "no review date"]),
]
for entry, expected in tests:
    assert problems(entry, today) == expected, (entry, problems(entry, today))
print(len(tests), "tests passed")
```

```text
8 tests passed
```

The two border cases are the important ones: a review that is due today is still in time, one that was due yesterday isn't. The code can't check whether the owner knows about the entry, or whether "accept" was decided by a person who is allowed to. That stays a question for the meeting.
</details>

## Recap

- Laws and contracts come first. The four names are tools that help you to fulfil them and to show it.
- **NIST CSF 2.0** (February 2024): a map of outcomes in six functions. Write a profile: today, target, gap. No certificate.
- **CIS Controls v8.1** (June 2024): 153 safeguards in a recommended order. Start with the 56 of IG1, and add restore tests and log alerts early.
- **ISO/IEC 27001:2022**: requirements for a management system, with a certificate. Read scope, edition, validity and issuer.
- **SOC 2**: a report by an independent CPA. Type 1: design on one date. Type 2: worked over a period. New criteria are proposed.
- One list of controls with owners, dates and evidence answers all of them.
- Compliant isn't the same as secure. Use the frameworks as a floor, not as a ceiling.

## Go deeper

- [NIST: Cybersecurity Framework 2.0 (PDF)](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.29.pdf) — short and readable. Read sections 1 to 3, then look through Appendix A.
- [NIST SP 1300: Small Business Quick-Start Guide](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.1300.pdf) — the CSF for small companies, with tables to fill in.
- [NIST: Small Business Cybersecurity, Non-Employer Firms](https://www.nist.gov/publications/small-business-cybersecurity-non-employer-firms) — published in November 2026 for the smallest businesses, in non-technical language.
- [NIST SP 1301: Creating and Using Organizational Profiles](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.1301.pdf) — the five steps to a profile.
- [CIS Controls v8.1](https://www.cisecurity.org/controls/v8-1) — the list, with the Implementation Groups.
- [CIS Controls Assessment Specification](https://cas.docs.cisecurity.org/en/latest/) — every safeguard with its description, its group and a way to measure it.
- [AICPA: SOC suite of services](https://www.aicpa-cima.com/resources/landing/system-and-organization-controls-soc-suite-of-services) — the publisher's page for SOC 1, 2 and 3, with the current drafts.

**Next:** [06-offensive-security-and-ctf · lesson 01 — Ethics, law and rules of engagement](../06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md).
