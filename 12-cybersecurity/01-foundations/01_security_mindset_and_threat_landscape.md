# Security mindset and threat landscape — what to protect, from whom, and what to do first

**12 · Cybersecurity › Foundations · Lesson 01** · ~80 min · Level: Core · Prerequisites: none (helpful: [what happens when you type a URL](../../02-core-cs/03-networking/09_what_happens_when_you_type_a_url.md)) · updated: 2026-12-26

## What you'll learn

- Name the property that an incident broke: **confidentiality, integrity, availability**, authenticity or non-repudiation.
- Use the words **asset, threat, vulnerability, control, risk, incident and breach** precisely.
- Describe the main groups of **attackers** by what they want, and judge which of them matter for you.
- List the **attack surface** of a small organisation, and of yourself, and make it smaller.
- Rank risks by **likelihood × impact**, before and after a measure, and say what such numbers can't tell you.
- Check whether a design really has **defence in depth**, or only looks like it.
- Read a current **threat report** critically, and turn it into a short to-do list.

This lesson is about protection and contains no attack. Later lessons do contain some. The rule of the whole track is: test only systems that you own, or for which you have explicit written permission.

## Big picture

When you build something, you ask: *how do I make it work?* Security adds a second question: *how could somebody make it fail, on purpose?* Bruce Schneier calls this habit the [security mindset](https://www.schneier.com/blog/archives/2008/03/the_security_mi_1.html).

"On purpose" is the important part. A normal bug strikes by accident. An attacker *looks* for the one input, the one forgotten account, the one Friday evening when nobody is watching.

Think of your home. You lock the door and close the ground-floor window. You keep copies of important papers somewhere else. You don't build a bank vault, because it would cost more than everything you own. Good security works the same way: it knows what is valuable, who might come, which way they would take, and what is worth paying for.

| Builder's question | Security question | In this lesson |
|---|---|---|
| What does the system do? | What is worth protecting, and which property of it? | sections 1 and 2 |
| Who uses it? | Who would misuse it, and why? | section 3 |
| Where are the inputs? | Where can somebody get in? | section 4 |
| What do we build first? | Which risk do we reduce first? | section 5 |
| Does it work? | What still holds when one part fails? | section 6 |

**Running example.** *Quill Lane* is a small music school that I made up. It has 8 teachers, 2 people in the office and 400 students. It owns:

- a **booking website**, written by a part-time developer and hosted at a cloud provider,
- **mailboxes and shared files** at an online office service,
- the **student records**: names, addresses, birth dates, bank details for the monthly fee,
- an office computer with the **accounting**, some laptops, and a USB disk for backups that is always plugged in.

Most organisations look like this, and so does the digital life of a single person.

## 1. Seven words that keep a discussion clear

People often mix up "threat", "vulnerability" and "risk", and then talk past each other. The difference:

| Word | Meaning | At Quill Lane |
|---|---|---|
| **Asset** | something of value | the office mailbox |
| **Threat** | somebody or something that could cause harm | a criminal who tries leaked passwords |
| **Vulnerability** | a weakness that the threat can use | the mailbox needs only a password |
| **Control** | a measure that lowers the risk (also: safeguard, countermeasure) | a **second factor** at login: one more proof besides the password, such as a code from the phone |
| **Risk** | how likely the harm is, combined with how bad it would be | "likely within three years, and expensive" |
| **Incident** | an event that really harmed an asset | somebody else has logged in |
| **Breach** | an incident in which data verifiably reached somebody unauthorised | the mails were copied |

An **exploit** is the concrete method that uses a vulnerability. The difference between incident and breach follows [Verizon's yearly breach report](https://www.verizon.com/business/resources/reports/dbir/), which we use in section 7. Laws and contracts may define the words differently.

```mermaid
flowchart LR
    T["Threat<br/>criminal with<br/>leaked passwords"] -- "looks for" --> V["Vulnerability<br/>no second factor"]
    V -- "opens the way to" --> A["Asset<br/>office mailbox"]
    A -- "harm to it causes" --> I["Impact<br/>fake invoices<br/>sent to parents"]
    C["Control<br/>second factor"] -. "removes" .-> V
```

**Reading the diagram:** a risk needs the whole chain. No threat, no vulnerability or no valuable asset means no risk. You can rarely remove the criminal, and you want to keep the mailbox. So most of security work happens at the second box: find weaknesses and close them.

**For you:** "my password is old" is a vulnerability, not a risk. It becomes a risk when you add *for which account* and *what happens then*.

## 2. What "secure" means: five properties

"Is it secure?" is too vague. Secure in which sense? Three properties are the classic answer. Their first letters give the **CIA triad** (nothing to do with the intelligence agency). The US standard [FIPS 199](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.199.pdf) defines the loss of each one:

| Property | It is lost when | At Quill Lane | Typical controls |
|---|---|---|---|
| **Confidentiality** | information is disclosed to somebody unauthorised | a list with bank details is copied | access rights, encryption, collecting less data |
| **Integrity** | information is changed or destroyed without authorisation | the account number on an invoice is replaced | access rights, checksums, signatures, history of changes |
| **Availability** | access to information or a system is disrupted | the booking site is down on the first day of term | backups, spare capacity, updates, a recovery plan |

Two more properties are often named separately. The law that FIPS 199 quotes counts them as part of integrity:

- **Authenticity:** it is genuine, and it comes from whom it claims. *Broken when* a mail "from the head of the school" was written by somebody else.
- **Non-repudiation:** somebody can't credibly deny an action afterwards. *Broken when* the whole office shares one account called `office`: the log shows that a payment was approved, but not by whom.

**One incident, several properties.** Four events (✗ = broken, (✗) = depends):

| Event | C | I | A | Why |
|---|---|---|---|---|
| A laptop with an unencrypted student list is stolen | ✗ | | (✗) | the thief can read the list; the data isn't lost if a copy exists |
| Ransomware encrypts the shared files | | ✗ | ✗ | files were changed and nobody can work |
| … and the attackers first copied the files | ✗ | ✗ | ✗ | now they can also threaten to publish them |
| A teacher deletes the timetable by mistake | | ✗ | ✗ | no attacker needed: accidents break the same properties |

**Ransomware** is malicious software that makes files unusable, so that the attackers can demand money.

**The properties compete.** Quill Lane could lock an account after three wrong passwords. That protects confidentiality. But now anybody who knows a teacher's address can lock that teacher out: availability suffers. A better rule slows the attempts down and asks for a second factor.

So decide per asset which property matters most:

| Asset | C | I | A | Consequence |
|---|---|---|---|---|
| Student records | **high** | high | medium | few people may read them, delete old ones |
| Accounting | medium | **high** | medium | every change is traceable to a person |
| Public timetable | low | medium | **high** | no secrecy needed, but it must be correct and online |

**For you:** which property matters most for your photos (probably availability), your source code (integrity), your tax documents (confidentiality)?

## 3. Who attacks, and why

Attackers differ in what they want, and so in what they do and when they give up.

| Group | Wants | Typical behaviour | Matters for Quill Lane? |
|---|---|---|---|
| **Criminals** | money | automated, many victims at once, take what is easy; work as an industry with suppliers and customers | **yes, by far the most** |
| **Insiders** | money, revenge, or nothing at all | already have access; include careless and overworked people | yes, mostly mistakes |
| **Hacktivists** | attention for a political cause | flood websites with traffic, publish claims | hardly |
| **State-linked groups** | information, influence, sometimes money | patient, well funded, choose their targets | hardly, unless it is a way to somebody else |
| **The curious** | fun, reputation | try published tools on anything that answers | a little |

Two reports show how much the picture depends on what you count:

- Verizon's 2026 report looks at **breaches**. In its sample of small and medium-sized businesses, the attackers were outsiders and wanted money in practically every case (the report gives 100% for both).
- [ENISA](https://www.enisa.europa.eu/publications/enisa-threat-landscape-2026), the cybersecurity agency of the European Union, counts all recorded **incidents**, including attacks that are only claimed. There, 57.3% had an ideological or political motive and about 29% a financial one. But most of the political ones were traffic floods with little effect. ENISA calls the financial ones the most impactful threat in the short term.

Both are right: they answer different questions.

**"We are too small to be interesting."** This is an expensive mistake. It assumes that somebody *chooses* a victim. Most everyday attacks are **opportunistic**: a program tries millions of addresses and passwords, and the attacker looks only at the ones that worked. The opposite is a **targeted** attack, prepared for one victim.

This is good news, too. Against opportunistic attackers you don't have to be perfect. You have to be more trouble than you are worth, and the basics achieve that.

**For you:** your realistic attackers are criminals who want accounts, money or the keys to cloud services. If you write software, they may also want *your users*: section 7 has an example.

## 4. Attack surface: every place where somebody can get in

The **attack surface** is the set of all points where an attacker can try to enter a system, influence it, or take data out of it ([NIST glossary](https://csrc.nist.gov/glossary/term/attack_surface)). It is more than open network ports. It includes people, suppliers and rooms.

```mermaid
flowchart TD
    X["Somebody outside"]
    X --> P["People<br/>mail, phone, front desk"]
    X --> W["Online services<br/>website, admin page,<br/>old test copy"]
    X --> S["Suppliers and code<br/>cloud provider, libraries"]
    X --> D["Devices and places<br/>laptops, router, office"]
    P --> M["Mailboxes and<br/>shared files"]
    W --> R["Student records"]
    S --> R
    D --> M
    D --> K["Accounting and backup"]
    M --> R
```

**Reading the diagram:** there are four ways in, and only one of them is the website. Look at the arrow from the mailboxes to the student records: somebody who controls a mailbox can use "forgot password" on the website. One asset is often the door to the next.

**Making it smaller.** For each entry point, choose the first answer that is possible: **remove** it, **restrict** who can reach it, or keep it and **harden** it. The order matters. What doesn't exist can't be attacked, needs no updates, and costs nothing.

| # | Entry point at Quill Lane | Decision |
|---|---|---|
| 1 | 10 mailboxes in use | harden: second factor |
| 2 | 3 mailboxes of teachers who have left | **remove** |
| 3 | login page of the booking website | harden: limit attempts, updates |
| 4 | admin page of the website, open to the whole internet | restrict: only after an extra login |
| 5 | old test copy of the website, forgotten since 2023 | **remove** |
| 6 | database that answers to the whole internet | **remove** this access; only the web server needs it |
| 7 | remote administration of the office router | **remove**: switch it off |
| 8 | guest Wi-Fi in the same network as the office computer | restrict: separate network |
| 9 | libraries that the website uses | harden: fewer of them, kept up to date |
| 10 | phone calls to the office | harden: call back on a known number before any payment |

Four of the ten entries disappear, two are restricted, and four need continuous care. The most dangerous ones are numbers 2, 5 and 6, because nobody uses these accesses, so nobody would notice. You can only protect what you know you have. That is why good security work starts with a dull list, the **inventory**.

**For you:** old accounts, browser extensions, phone apps, forgotten test servers, access tokens from a tutorial two years ago. Deleting them is the cheapest security work there is.

## 5. Risk: likelihood × impact

You can't fix everything, so you need an order. According to [NIST SP 800-30](https://csrc.nist.gov/pubs/sp/800/30/r1/final), the standard guide to risk assessments, risk depends on two things: how **likely** an event is, and how bad its **impact** would be. A simple way to combine them is a score:

**risk score = likelihood × impact**, each from 1 to 5.

The scale needs a meaning, otherwise everybody's "3" is a different one. Quill Lane defines:

| Level | Likelihood: it happens … | Impact: total damage |
|---|---|---|
| 1 | less than once in 30 years | under 500 € |
| 2 | once in 10 to 30 years | 500 to 2,000 € |
| 3 | once in 3 to 10 years | 2,000 to 10,000 € |
| 4 | once in 1 to 3 years | 10,000 to 50,000 € |
| 5 | every year | over 50,000 €, or the school must close |

The office, a teacher and the developer sit down for an hour and estimate. All values are assumptions:

| | Risk | L | I | Score |
|---|---|---|---|---|
| **A** | Office mailbox taken over, fake invoices to parents | 4 | 4 | **16** |
| **B** | Ransomware; the backup disk is always connected, so it is encrypted too | 3 | 5 | **15** |
| **C** | Known flaw in an old website component, data of 400 students copied | 3 | 4 | **12** |
| **D** | Unencrypted laptop with a student list stolen | 3 | 3 | **9** |
| **E** | Malicious update of a library in the website | 2 | 4 | **8** |
| **F** | Website flooded with traffic for a day | 2 | 2 | **4** |
| **G** | A foreign intelligence service steals the timetable | 1 | 1 | **1** |

The same list as a **risk matrix**. The top right corner is the urgent one:

| Likelihood ↓ · Impact → | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| **5** | | | | | |
| **4** | | | | **A** | |
| **3** | | | D | **C** | **B** |
| **2** | | F | | E | |
| **1** | G | | | | |

**Four answers to a risk.** You can **reduce** it with a control, **avoid** it (stop doing the risky thing), **transfer** it (insurance, or a provider that does it better), or **accept** it. Accepting is fine if somebody decides it knowingly and writes it down. Quill Lane accepts F and G. For the others:

| | Measure | Effort | Before | After (L × I) |
|---|---|---|---|---|
| **A** | second factor for all mailboxes; payment changes confirmed by phone | 2 h | 16 | 2 × 4 = **8** |
| **B** | second backup disk, connected only during the backup; restore tested | 3 h, 80 € | 15 | 3 × 3 = **9** |
| **C** | automatic updates; records of former students deleted | 4 h | 12 | 2 × 3 = **6** |
| **D** | disk encryption on all laptops | 1 h | 9 | 3 × 2 = **6** |
| **E** | fewer libraries, fixed versions, updates checked | 3 h | 8 | 1 × 4 = **4** |

**What just happened:**

- Each measure lowers the likelihood or the impact. Only the one for C lowers both. The second factor makes A rarer. Encryption doesn't stop the thief of D, but a thief without the data costs only a new laptop.
- B stays at 9 and is now the biggest risk. A backup brings the files back, but it doesn't help if the attackers threaten to *publish* them. What is left after a measure is called **residual risk**. The next step for B would be to make the infection itself less likely.
- All five measures together cost 13 hours and 80 €. Start with A and B: they lower the two highest scores and take only 5 hours.

**With money instead of points.** If you can estimate amounts, calculate the **expected loss per year**: loss per event ÷ years between events. Suppose ransomware costs Quill Lane 60,000 € and happens once in 8 years: 60,000 ÷ 8 = **7,500 € per year**. With the offline backup the event costs 9,000 €: 9,000 ÷ 8 = **1,125 €**. The measure is worth about 6,375 € per year.

**What the numbers can't do:**

- The points are ranks, not amounts. A 16 is not "twice as bad" as an 8, and adding up scores means nothing.
- A rare disaster (1 × 5) and a yearly nuisance (5 × 1) get the same 5. They need different answers. Discuss everything with impact 5 separately.
- Attackers react. If a flaw in your website software becomes public tonight, the likelihood of C is a different one tomorrow. Repeat the exercise twice a year, and after every big change.

The value lies in the discussion and in the *order*. [Lesson 02, threat modeling](02_threat_modeling.md), shows how to find the risks of a system in the first place.

## 6. Defence in depth: what if this fails?

Every control fails sometimes. **Defence in depth** means several *different* layers, so that one failure isn't the end. Take risk A, with assumed numbers:

```mermaid
flowchart TD
    A["1,000 phishing mails<br/>per year"] --> F["Layer 1: mail filter<br/>stops 90%"]
    F -- "100 get through" --> H["Layer 2: trained people<br/>80% don't type<br/>their password"]
    H -- "20 get through" --> M["Layer 3: second factor<br/>stops 95%"]
    M -- "1 gets through" --> L["Layer 4: alert on<br/>a new login<br/>shortens the damage"]
    L --> R["Layer 5: few rights,<br/>offline backup<br/>limit the damage"]
```

**Phishing** is a message that pretends to come from somebody you trust, to make you give away a password or open a file.

**Reading the diagram:** 1,000 × 10% = 100, then × 20% = 20, then × 5% = 1. No layer is perfect, together they let one in a thousand through. Without layer 3 it would be 20. The last two layers stop nothing. They assume that somebody *is* inside, which is called **assume breach**.

Good layers are of different kinds:

| Kind | Question | Examples |
|---|---|---|
| **Preventive** | How do we stop it? | updates, second factor, encryption |
| **Detective** | How do we notice it? | logs, alerts, a colleague who asks "did you send this?" |
| **Corrective** | How do we get back? | offline backup, a written plan, phone numbers on paper |

Small organisations often have only the first kind.

**Layers must fail independently.** The multiplication above is only correct if passing one layer doesn't help with the next. Suppose the mail filter, the user accounts and the online backup are all managed by one administrator account with one password. Then there are three controls on paper and *one* in reality. In every design, look for this shared point: the same password, the same person, the same server, the same supplier.

The partner of defence in depth is **least privilege**: every person and every program gets only the rights they need. If a teacher's account can read only the teacher's own files, a stolen teacher's password is a small problem. The system design lesson on [security fundamentals](../../10-system-design/01-fundamentals/14_security_fundamentals.md) applies both ideas to a web service.

**For you:** a password manager, a second factor, and an offline backup are three layers that fail for different reasons.

## 7. The threat landscape in December 2026

Several organisations publish what they have really seen. That is a better basis for your estimates than headlines. The newest editions as of December 2026:

| Source | Counts | Period | Blind spot |
|---|---|---|---|
| [Verizon DBIR 2026](https://www.verizon.com/business/resources/reports/dbir/) (May 2026) | more than 31,000 incidents, of which more than 22,000 breaches, in 145 countries | Oct 2024 to Nov 2025 | only cases that its partners investigated or received |
| [ENISA Threat Landscape 2026](https://www.enisa.europa.eu/publications/enisa-threat-landscape-2026) (Sept 2026) | 8,257 incidents affecting the EU | 2025 | mainly open sources; loud attacks are over-represented |
| [FBI Internet Crime Report 2025](https://www.ic3.gov/AnnualReport/Reports/2025_IC3Report.pdf) (April 2026) | 1,008,597 complaints, 20.877 billion dollars lost | 2025 | only what people report, mostly in the USA |
| [CISA KEV catalogue](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) | vulnerabilities that attackers verifiably use | since 2021, updated all the time | no numbers about victims |

CISA is the US cybersecurity agency. KEV stands for *known exploited vulnerabilities*.

**Finding 1: unpatched software is now the most common way in.** For the first time in the 19 editions of the DBIR, exploited vulnerabilities are ahead of stolen credentials (user names with passwords, or access keys):

| First step into the victim (DBIR 2026) | All breaches | Small and medium-sized businesses |
|---|---|---|
| Exploited vulnerability | **31%** | **26%** |
| Phishing | 16% | 9% |
| Credential abuse (stolen or guessed passwords, keys) | 13% | 13% |

(Breaches caused by errors or by insiders misusing their rights are not in this table.) At the same time repairs are slow. Of the vulnerabilities in the KEV catalogue, organisations fully fixed only 26% in 2025 (38% the year before). The median time to a complete fix was 43 days, up from 32. On 23 December 2026 the catalogue had 1,867 entries, 383 of them added this year. *Defence:* automatic updates, and fewer systems that the internet can reach.

**Finding 2: ransomware is the standard business model.** It was part of 48% of all breaches in the DBIR (44% the year before). But 69% of the victims didn't pay, and the median payment fell to 139,875 dollars. *Defence:* [CISA's ransomware guide](https://www.cisa.gov/stopransomware/ransomware-guide) starts with offline, encrypted backups whose restoration is tested regularly.

**Finding 3: people are still the way in.** A human action, such as a click or a mistake, played a role in 62% of breaches. In simulated attacks, messages and calls to the phone succeeded 40% more often than e-mails. The FBI counted more complaints about phishing and related spoofing (191,561) than about anything else. Much more expensive was **business email compromise**, fraud with hijacked or imitated business mail: 24,768 complaints and 3.05 billion dollars, on average about 123,000 dollars each. This is exactly risk A at Quill Lane. *Defence:* a second factor that is bound to the real website (passkeys, [lesson 03](03_personal_security_hygiene.ipynb)), and a call back before every changed payment.

**Finding 4: your suppliers are part of your attack surface.** 48% of the breaches in the DBIR involved a third party. This share grew by 60% in one year. Developers are a target themselves. In September 2025 a self-spreading program called "Shai-Hulud" infected more than 500 packages of the JavaScript registry npm. It [searched every infected environment for access tokens](https://www.cisa.gov/news-events/alerts/2025/09/23/widespread-supply-chain-compromise-impacting-npm-ecosystem) of GitHub and cloud services, and used the stolen accounts to infect further packages. *Defence:* few dependencies, fixed versions, short-lived tokens, a second factor for package and code accounts.

**Finding 5: loud isn't the same as dangerous.** 51.3% of ENISA's incidents were **DDoS** attacks, floods of traffic from many computers. ENISA describes them as mostly low-impact.

**What about AI?** Attackers use it, and the DBIR has numbers: the median attacker looked for or used AI help with 15 different documented techniques. But less than 2.5% of the AI-assisted malware concerned rare techniques. So far AI speeds up known attacks more than it invents new ones. ENISA expects that AI will take over more steps of an attack. For you this means: bad spelling is no longer a warning sign, the time to install updates gets shorter, and the basics stay the same.

**How to read such numbers.** Three questions protect you from wrong conclusions:

1. **Percent of what?** ENISA writes that 60.4% of unauthorised access used a vulnerability. The text adds that the way in was known for only 5.2% of these cases. By my calculation: 8,257 incidents × 39.5% unauthorised access × 5.2% ≈ **170 cases**. That is a hint, not a law of nature.
2. **Can one case count twice?** Yes. A breach through a supplier that ends with ransomware is in both 48% figures. Such percentages don't add up to 100.
3. **Who is missing?** Victims who never noticed, or never told anybody.

**What Quill Lane learns:** risks A, B and C are what really happens to organisations of its size. Its order was sensible. E was perhaps rated too low, because supplier incidents are rising. A report doesn't replace your own list. It corrects the likelihoods in it.

## Visualize it

One infected laptop, two schools. On the left the Quill Lane of last year, on the right the one with the measures of sections 5 and 6:

```mermaid
flowchart TD
    S["Monday 09:10<br/>a teacher's laptop<br/>is infected"] --> Q{"Layers in place?"}
    Q -- "no" --> N1["Account has admin rights<br/>and sees all shared files"]
    N1 --> N2["Shared files and the<br/>connected backup disk<br/>are encrypted"]
    N2 --> N3["Noticed on Tuesday,<br/>nothing to restore from"]
    N3 --> N4["Weeks of lost work<br/>and a ransom demand"]
    Q -- "yes" --> Y1["Account sees only<br/>the teacher's own files"]
    Y1 --> Y2["Alert after minutes,<br/>laptop leaves the network"]
    Y2 --> Y3["Files restored from<br/>the offline backup"]
    Y3 --> Y4["One lost day<br/>and a list of lessons"]
```

**Reading the diagram:** both schools were hit, and the first box is the same. Prevention failed in both. The difference comes from least privilege (how far does it spread?), detection (how long does it run?) and the backup (how do we get back?). When you judge the security of a system, don't only ask "can somebody get in?". Ask "and then?".

## Common mistakes

- **Starting with tools.** People buy a product before they know what they protect. Start with the list of assets and the five biggest risks.
- **"Nobody is interested in us."** Automated attacks don't choose. Ask what an attacker could *sell or block*, not whether you are famous.
- **Thinking only of confidentiality.** A deleted database is a security problem even if nobody has read it. Go through all properties.
- **Counting controls instead of independent layers.** Three controls behind one administrator password are one control. Look for the shared point.
- **A backup that nobody has ever restored.** It is a hope, not a control. Restore one file every few months.
- **Security by obscurity as the only protection.** "Nobody knows this address" holds until a scanner finds it. Hiding things may be an extra, never the lock itself.
- **Blaming people for clicking.** Then the next click isn't reported. Build systems in which one click isn't a disaster, and thank everybody who reports quickly.

## Interview corner

**Q1. Explain the CIA triad, and give an example in which two of the properties conflict.**

<details><summary>Answer</summary>

Confidentiality: only authorised people can read the information. Integrity: it is changed only in authorised ways, and changes can be detected. Availability: authorised people can use it when they need it. A conflict: strict account lockout after three wrong passwords protects confidentiality, but lets anybody lock users out, which hurts availability. The right balance depends on the asset.
</details>

**Q2. What is the difference between a threat, a vulnerability and a risk?**

<details><summary>Answer</summary>

A threat is somebody or something that could cause harm. A vulnerability is a weakness it could use. Risk combines how likely that is with how bad the result would be. Example: criminals who try leaked passwords are the threat, a login without a second factor is the vulnerability, and "somebody probably takes over the mailbox within three years and sends fake invoices" is the risk. A vulnerability on a test machine without data and without a network connection is still a vulnerability, but hardly a risk.
</details>

**Q3. Your manager says: "We are a small company, nobody attacks us." What do you answer?**

<details><summary>Answer</summary>

Most attacks are opportunistic: programs try everything that is reachable, and nobody picks the victim. The Verizon report of 2026 contains more than 7,000 breaches at small and medium-sized businesses, practically all by outsiders who wanted money. Then I make it concrete: what does it cost us if we can't work for two weeks, or if customers get invoices with a wrong account number? I propose three cheap measures: second factor, automatic updates, tested offline backup.
</details>

**Q4. You have ten known risks and a budget for three measures. How do you choose?**

<details><summary>Answer</summary>

I estimate likelihood and impact for each risk, with defined levels and together with the people who run the systems. Then I look at measures, not only at risks: how much does each one lower likelihood or impact, and what does it cost? One measure often lowers several risks, such as a second factor or automatic updates. I look at events with extreme impact separately, because a product of two numbers hides them. What we don't treat is accepted in writing by somebody who is responsible for it.
</details>

**Q5. How do you use a report like the DBIR in practice?**

<details><summary>Answer</summary>

As a correction for my own estimates of likelihood. I look at the section for my industry and company size, at the most common ways in, and at the trend over the years. I check what is counted: incidents or breaches, which period, percent of which group. Then I compare with our own controls: if exploited vulnerabilities are the number one way in, how long do *we* take to patch systems that are reachable from the internet?
</details>

## Exercises

### Exercise 1 — which property broke? (easy)

Name the broken properties (confidentiality, integrity, availability, authenticity, non-repudiation): (a) A cloud folder with job applications was readable for everybody who had the link. (b) Somebody changed the grade in a school database. (c) A power cut stops the only server. (d) A caller claims to be from the bank, and isn't. (e) An order was placed with the shared account `sales`, and all five colleagues say "not me".

<details><summary>Solution</summary>

- (a) **Confidentiality.** It counts even if you can't prove that somebody looked.
- (b) **Integrity.** If the person used a stolen login, authenticity too: the system believed that they were somebody else.
- (c) **Availability.** No attacker is needed.
- (d) **Authenticity.** The person isn't who they claim to be.
- (e) **Non-repudiation.** The system can't show who acted. The fix is one account per person, not a longer log.
</details>

### Exercise 2 — shrink an attack surface (medium)

A freelance developer has: a laptop, a phone, a private server with a blog and three old demo projects, a database on this server that is open to the internet "for debugging", 14 access tokens at a code hosting service (2 in use), 25 browser extensions, and one password for almost everything. Give each item one decision: remove, restrict or harden. What do you do first?

<details><summary>Solution</summary>

| Item | Decision |
|---|---|
| Three demo projects | remove (keep the code, not the running service) |
| Open database | remove the public access; reach it through SSH, an encrypted login to the server, when necessary |
| 12 unused tokens | remove; give the other two an expiry date and few rights |
| Browser extensions | remove all that aren't used weekly: many can read every page you open |
| Blog, laptop, phone | harden: automatic updates, screen lock, disk encryption |
| One password for almost everything | harden: password manager, different passwords, second factor |

**First:** the open database and the unused tokens. Both take minutes, and both give direct access without any trick. Next is the main mailbox, because the reset links of all other accounts arrive there.
</details>

### Exercise 3 — is the measure worth its price? (medium)

A photographer estimates four risks: laptop stolen, once in 5 years, 2,500 €; ransomware without an offline backup, once in 12 years, 18,000 €; a fake invoice paid, once in 4 years, 1,600 €; website down for a day, twice a year, 50 € each time.

Calculate the expected loss per year for each. Then judge three offers: (a) offline backup for 120 € per year, which lowers the ransomware damage to 1,800 €; (b) laptop insurance for 300 € per year with 250 € to pay yourself per case; (c) a second web host for 400 € per year that prevents the downtime.

<details><summary>Solution</summary>

| Risk | Per year |
|---|---|
| Laptop | 2,500 ÷ 5 = **500 €** |
| Ransomware | 18,000 ÷ 12 = **1,500 €** |
| Fake invoice | 1,600 ÷ 4 = **400 €** |
| Website | 2 × 50 = **100 €** |

- (a) New loss: 1,800 ÷ 12 = 150 €. Saved: 1,350 €. Minus the price: **+1,230 € per year.** Do it.
- (b) New loss: 250 ÷ 5 = 50 €. Saved: 450 €. Minus the price: **+150 €.** Reasonable, but it is close, and the estimates are rough. The insurance pays for the laptop, not for customers' photos in the wrong hands: disk encryption comes first and is usually free.
- (c) Saved: 100 €. Minus the price: **−300 €.** Accept the risk.

The fake invoice has no offer. The best control there costs nothing: call the known number before paying to a new account.
</details>

### Exercise 4 — three layers or one? (medium)

A shop counts 500 automated attacks per month on its web application. Layer 1 (updates and a filter) stops 80%. Layer 2 (the application's database account has few rights) stops 75% of the rest. Layer 3 (alert and automatic block) stops 60% of what remains.

(a) How many attacks succeed per month? (b) Layers 2 and 3 run on the same server as the application, and whoever passes layer 1 can switch them off. How many now? (c) What do you change?

<details><summary>Solution</summary>

- (a) 500 × 20% = 100, × 25% = 25, × 40% = **10**.
- (b) The layers are no longer independent. After layer 1, nothing holds: **100**, ten times as many.
- (c) Put the controls where an attacker inside the application can't reach them. The rights are enforced by the database server, and changing them needs a different account. The log lines go immediately to a separate system, which raises the alarm. Then measure again whether the percentages are true.
</details>

### Exercise 5 — check the headline (hard)

A blog writes: "FBI report proves it: ransomware is harmless. Losses in 2025 were only 32 million dollars, while business email compromise cost 3,047 million. Companies should stop spending money on backups." The two numbers are correct. How big is the factor between them? Give three reasons why the conclusion is still wrong. Use section 7 and, if you like, the ransomware page of the [FBI report](https://www.ic3.gov/AnnualReport/Reports/2025_IC3Report.pdf).

<details><summary>Solution</summary>

3,047 ÷ 32 ≈ **95** (with the exact amounts 94). Reasons:

1. **What is counted?** The FBI writes that the ransomware figure normally doesn't include lost business, time, wages, files, equipment or outside help. For a company that stands still, these are a large part of the damage.
2. **Who is missing?** Only 3,611 complaints were about ransomware. Some victims gave no amount, which according to the FBI makes the total artificially low. Others reported directly to an FBI office, or not at all. The DBIR finds ransomware in 48% of breaches.
3. **Cause and effect.** Losses may be low *because* many victims have backups and don't pay (69% in the DBIR). To stop making backups would remove the reason.

What remains true: business email compromise is very expensive. The right conclusion is "do this as well", not "stop doing that".
</details>

## Do this first this week

You don't need the rest of the track to begin. CISA names [four core steps](https://www.cisa.gov/cybersecurity-awareness-month) for everybody: recognise and report phishing, use strong passwords, use a second factor and a password manager, and update software. Here they are as a plan for your own systems, accounts and code. Each day takes 30 to 60 minutes.

| Day | Do this | Risk it lowers |
|---|---|---|
| 1 | **Inventory:** write down your devices and your ten most important accounts. Mark the mailbox that receives your "forgot password" links. | you can't protect what you forgot |
| 2 | **Updates:** switch on automatic updates for system, browser, phone and router. Uninstall programs and browser extensions that you don't use. | known vulnerabilities |
| 3 | **Main mailbox:** a new, unique password from a password manager, plus a passkey or an authenticator app. Print the recovery codes and keep the paper at home. | takeover of everything else |
| 4 | **Second factor** for the password manager, code hosting, cloud provider and bank. Log out old sessions, delete unused access tokens. | stolen passwords and tokens |
| 5 | **Backup:** copy your important files to a disk, unplug it, and *restore one file* as a test. | ransomware, theft, a broken disk |
| 6 | **Code:** look for passwords and keys in your repositories. Revoke every key you find, so that it stops working: deleting the line isn't enough. Use lock files, which fix the versions of your libraries. | leaked keys, malicious packages |
| 7 | **Your top five:** make the table of section 5 for yourself. Put a date in the calendar to repeat it in three months. | the next, still unknown one |

If you do only **one** thing, do day 3. Whoever owns your mailbox can reset almost every other password. Set up the recovery codes *before* you rely on the second factor: locking yourself out is a loss of availability, too. [Lesson 03](03_personal_security_hygiene.ipynb), personal security hygiene, explains the technology behind each step.

## Recap

- The security mindset asks how something could be made to fail on purpose, and what happens then.
- Protect properties, not "security": confidentiality, integrity, availability, plus authenticity and non-repudiation.
- Most attackers want money, work automatically, and take what is easy. Being small doesn't protect you, being more work does.
- The attack surface includes people, devices and suppliers. First remove, then restrict, then harden.
- Risk = likelihood × impact gives an order for the work. Reduce, avoid, transfer or accept, and look at the residual risk.
- Defence in depth needs layers that fail independently: prevent, detect, recover.
- As of December 2026: unpatched software is the most common way in, ransomware is part of almost half of all breaches, and suppliers count as part of your own risk. Ask "percent of what?" before you quote a number.

## Go deeper

- [The Security Mindset](https://www.schneier.com/blog/archives/2008/03/the_security_mi_1.html) — Bruce Schneier's short essay on how security people look at the world.
- [Verizon Data Breach Investigations Report](https://www.verizon.com/business/resources/reports/dbir/) — the newest edition; begin with the executive summary and the page for your industry.
- [ENISA Threat Landscape 2026](https://www.enisa.europa.eu/publications/enisa-threat-landscape-2026) — the European view, with chapters on crime, state-linked groups and hacktivists.
- [NIST SP 800-30 Rev. 1 — Guide for Conducting Risk Assessments](https://csrc.nist.gov/pubs/sp/800/30/r1/final) — the thorough version of section 5, with example scales in the appendix.
- [CISA — #StopRansomware Guide](https://www.cisa.gov/stopransomware/ransomware-guide) — prevention and a response checklist, useful for much more than ransomware.
- [CISA — Cybersecurity Performance Goals 2.0](https://www.cisa.gov/cybersecurity-performance-goals-2-0-cpg-2-0) — a short list of basic measures, each with cost, impact and difficulty.

**Next:** [lesson 02 — Threat modeling](02_threat_modeling.md).
