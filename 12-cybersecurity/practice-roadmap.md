# Practice roadmap — twelve weeks of legal hacking practice

**12 · Cybersecurity › Track file** · about 5 hours per week · all sites checked: 2026-12-26

Reading about security is like reading about swimming. This plan gets you into the water: for each week it names the lessons to read first, what to practise, and how you know that you are done. Everything here is made to be attacked, so you break no law and no system.

> **The rule:** attack only what the site gives you as a target, and read the rules of each site before you start. The site itself, other players and everything else on the internet are off limits. The lesson *Ethics, law and rules of engagement* explains why.

## The plan at a glance

```mermaid
flowchart TD
    A["Weeks 1 and 2<br/>Linux and first flags"] --> B["Weeks 3 and 4<br/>Web basics"]
    B --> C["Weeks 5 and 6<br/>Cryptography"]
    C --> D["Weeks 7 and 8<br/>Web, second round"]
    D --> E["Weeks 9 and 10<br/>Machine level<br/>and defence"]
    E --> F["Weeks 11 and 12<br/>Guided path and<br/>your first CTF"]
```

A **flag** is a short secret text hidden in a challenge, for example `flag{well_done}`. Finding it proves that you solved the task. A **CTF** (capture the flag) is a competition made of such tasks. A **wargame** is the same without a clock.

**Five hours a week** could be: one evening for the lesson, two evenings for the challenges, half an hour for your journal. With less time, stretch the plan. Two hours every week take you further than one long weekend.

## Before week 1

1. **Make a separate account for practice sites.** Use a password from your password manager that you use nowhere else, and a mail address that doesn't show your full name. Practice sites are visited by people who like to break things.
2. **Prepare the lab of this course.** The [security labs](../docker/security-labs/README.md) run in containers on your computer: a toolbox with `nmap`, `tshark` and `john`, and targets that can't reach the internet. Download them right before a lab and remove them right after it.
3. **Install only what a week needs.** For the first four weeks a terminal with `ssh`, a browser and [Burp Suite Community Edition](https://portswigger.net/burp/communitydownload) are enough. Burp sits between your browser and a website and shows every request.
4. **Start your journal** (template below). It is the most useful tool in this plan.
5. **Never open files from a challenge outside a container or a virtual machine** unless you know what they are. Most are harmless. Some forensics tasks contain real malicious code, and good sites say so.

## Weeks 1 to 4: basics

| Week | Read first | Practise | Done when |
|---|---|---|---|
| 1 | [Security mindset](01-foundations/01_security_mindset_and_threat_landscape.md), [Linux security basics](01-foundations/04_linux_security_basics.ipynb) | [OverTheWire Bandit](https://overthewire.org/wargames/bandit/), levels 0 to 10. You log in with SSH, and each level hides the password for the next one | you can find a file by size, owner and content without looking up the command |
| 2 | [Network security basics](01-foundations/05_network_security_basics.md), [Reconnaissance](06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb) | Bandit, levels 11 to 20. Then five easy challenges of your choice at the [CyLab Security Academy](https://www.cylabacademy.org/learners.html) (until 2026: picoCTF) | you have scanned the `target` container and can explain each open port |
| 3 | [Web security model](03-web-application-security/01_web_security_model.ipynb), [Injection](03-web-application-security/02_injection.ipynb) | [PortSwigger: SQL injection](https://portswigger.net/web-security/sql-injection) and [path traversal](https://portswigger.net/web-security/file-path-traversal), the easiest labs of each | you can say for each lab which line of code would have prevented it |
| 4 | [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb), [Authentication](03-web-application-security/04_authentication_and_sessions.ipynb), [Access control](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb) | PortSwigger: the easiest labs on [cross-site scripting](https://portswigger.net/web-security/cross-site-scripting), [authentication](https://portswigger.net/web-security/authentication) and [access control](https://portswigger.net/web-security/access-control) | you have solved one access control lab without a hint |

**Why Bandit first?** It looks like a game about passwords, but it teaches the terminal: files, permissions, pipes, SSH. Every later week needs that. OverTheWire itself recommends it as the starting point for absolute beginners.

## Weeks 5 to 8: cryptography and a second round of web

| Week | Read first | Practise | Done when |
|---|---|---|---|
| 5 | [Hashes, MACs and randomness](02-cryptography/01_hashes_macs_and_randomness.ipynb), [Symmetric encryption](02-cryptography/02_symmetric_encryption.ipynb) | [CryptoHack courses](https://cryptohack.org/courses/): Introduction. Then [Cryptopals](https://cryptopals.com/) set 1 in Python | your own program breaks a text that was encrypted with repeating XOR |
| 6 | [Public-key cryptography](02-cryptography/03_public_key_crypto_and_pki.ipynb), [Password storage](02-cryptography/04_password_storage_and_cracking.ipynb); Stretch: [Crypto failures](02-cryptography/05_crypto_failures_and_post_quantum.ipynb) | CryptoHack: Modular Arithmetic. Then either Cryptopals set 2 or [OverTheWire Krypton](https://overthewire.org/wargames/krypton/) (easier) | you can explain to a friend why ECB shows patterns |
| 7 | [Secure development and supply chain](03-web-application-security/06_secure_development_and_supply_chain.md) | [OverTheWire Natas](https://overthewire.org/wargames/natas/), levels 0 to 10. Only a browser is needed | you read the page source and the cookies first, without thinking about it |
| 8 | [Web exploitation walkthrough](06-offensive-security-and-ctf/03_web_exploitation_walkthrough.ipynb) | [OWASP Juice Shop](https://owasp.org/www-project-juice-shop/) in the [course lab](../docker/security-labs/README.md), with its [companion guide](https://pwning.owasp-juice.shop/) | you wrote a report on three findings: what, how serious, how to fix it |

**Write the report in week 8, even if nobody reads it.** In real work, a finding that nobody understands doesn't get fixed. The report is the product, and the attack is only the research for it.

## Weeks 9 to 12: machine level, defence, and a real CTF

| Week | Read first | Practise | Done when |
|---|---|---|---|
| 9 | [Memory safety](04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md), [Privilege escalation and hardening](04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb) | [pwn.college](https://pwn.college/): start with "Linux Luminarium", then "Computing 101". Stretch: the first levels of [Microcorruption](https://microcorruption.com/), a debugger for a small lock in your browser | you can follow ten assembly instructions with pencil and paper |
| 10 | [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb), [Detection engineering](05-defensive-operations/02_detection_engineering.ipynb), [Incident response](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb) | One easy free investigation each at [Blue Team Labs Online](https://blueteamlabs.online/) and [CyberDefenders](https://cyberdefenders.org/blueteam-ctf-challenges/) | you wrote a timeline of the attack with times and evidence |
| 11 | [LLM application security](07-ai-security/01_llm_application_security.ipynb) | One guided path at [TryHackMe](https://tryhackme.com/) **or** [HTB Academy](https://academy.hackthebox.com/), not both. For AI security: [Lakera's agent game](https://play.lakera.ai/agent-breaker) | you finished one path from start to end |
| 12 | [CTF playbook](06-offensive-security-and-ctf/06_ctf_playbook.md) | Your first live CTF. Choose a beginner-friendly one on [CTFtime](https://ctftime.org/event/list/upcoming), alone or with one friend | you took part, solved at least one task, and read the write-ups for two that you didn't solve |

**What to expect in week 12:** you will not solve most of the tasks. Nobody does at the first time. One solved task and three new ideas are a good result.

## After the twelve weeks

| When | What |
|---|---|
| every month | one weekend CTF from the [CTFtime](https://ctftime.org/) calendar |
| December | the [SANS Holiday Hack Challenge](https://sans.org/HolidayHack), a free, friendly event with a story. Challenges of past years stay online |
| when you want a hard one | [Google CTF](https://capturetheflag.withgoogle.com/). The [tasks of past years](https://github.com/google/google-ctf) are public, so you can try them without a clock |
| always | the [PortSwigger learning paths](https://portswigger.net/web-security/learning-paths) if you build websites, [pwn.college](https://pwn.college/) if you like the machine level |

**Three ways to go on.** Choose by what you enjoyed most, not by what sounds impressive:

- **You build software:** finish the PortSwigger topics, then review the code of your own projects with the questions from [secure development](03-web-application-security/06_secure_development_and_supply_chain.md).
- **You like puzzles in logs:** more labs at Blue Team Labs Online or CyberDefenders, and detection rules for your own home server.
- **You like numbers or machine code:** Cryptopals sets 3 to 8, or the belts of pwn.college.

## How to practise well

1. **Read the task twice, then write down what you know** before you type anything.
2. **Set a timer.** After 45 minutes without progress take a break. After another 45 minutes read *one* hint, not the solution.
3. **If you had to read the solution, solve the task again two days later** without it. Otherwise you have learned that a solution exists, not how to find it.
4. **Ask "how would I prevent this?"** after every solved task. This one question turns a game into a job skill.
5. **Don't copy commands that you don't understand.** Look up each option first. This is also the habit that protects you from hostile instructions on web pages.

**AI assistants:** they solve many beginner tasks at once, and then you have learned nothing. Use them like a teacher: ask for an explanation of a concept or an error message, not for the flag. Some competitions forbid them, so check the rules.

## Your journal

One entry per challenge, five minutes, always the same questions. A text file in a private repository is enough.

```markdown
## 2027-01-09 · course lab, container "target" · reconnaissance
Goal:        find out what the server says about itself
Tried:       nmap -sT -p- target; then curl -I on each web port
Stuck at:    port 2121. curl gave no answer; it isn't a web server
What helped: nc target 2121 shows the greeting of the service
Idea behind: every service has its own language; read the first line it sends
Defence:     no version numbers in greetings; close ports that nobody uses
Again in:    2 weeks, without notes
```

**Reading the example:** the most valuable lines are "Stuck at" and "Idea behind". After ten entries you will see your own pattern, for example that you always forget to look at the page source.

**Before you publish a solution, read the site's rules.** OverTheWire asks players not to spoil the game for others, and pwn.college asks people not to publish solutions, because its tasks are used to grade students. For most CTFs, write-ups are welcome after the end of the event. Never publish passwords, flags of running games, or anything about a system that isn't a game.

## The sites in one table

State: 26 December 2026. Free means that you can do what this plan asks for without paying. Offers change, so look at the site before you pay for anything.

| Site | Good for | Cost |
|---|---|---|
| [OverTheWire](https://overthewire.org/wargames/) | Linux, web and crypto basics over SSH and browser | free |
| [CyLab Security Academy](https://cylabacademy.org/) | first flags in every category; made by Carnegie Mellon University | free |
| [PortSwigger Web Security Academy](https://portswigger.net/web-security) | web security, from the first lab to the newest research | free |
| [CryptoHack](https://cryptohack.org/) | cryptography step by step, in Python | free |
| [Cryptopals](https://cryptopals.com/) | 8 sets of programming tasks that break real mistakes | free |
| [OWASP Juice Shop](https://owasp.org/www-project-juice-shop/) | a complete insecure shop on your own computer | free |
| [pwn.college](https://pwn.college/) | terminal, assembly, binary exploitation; made by Arizona State University | free |
| [Microcorruption](https://microcorruption.com/) | first steps with a debugger, in the browser | free |
| [Blue Team Labs Online](https://blueteamlabs.online/) | investigations for defenders | free and paid |
| [CyberDefenders](https://cyberdefenders.org/blueteam-ctf-challenges/) | logs, memory and network forensics | free and paid |
| [TryHackMe](https://tryhackme.com/) | guided rooms for beginners | free and paid |
| [Hack The Box](https://www.hackthebox.com/) | realistic machines; the Academy explains, the labs don't | free and paid |
| [CTFtime](https://ctftime.org/) | calendar of all CTFs, with write-ups | free |

## Certificates: optional

You don't need a certificate to learn, and none is a goal of this course. They can help if you want to work in security, because some employers filter by them. State: December 2026.

| Certificate | What it shows | Good to know |
|---|---|---|
| [ISC2 CC](https://www.isc2.org/certifications/cc) | basic terms and ideas | no work experience required |
| [CompTIA Security+](https://www.comptia.org/en/certifications/security/v8/) | broad basics, often asked for in job ads | a new exam (SY0-801) started on 17 November 2026. The English version of the old one ([SY0-701](https://www.comptia.org/en/certifications/security/v7/)) ends on 11 June 2027. Make sure that your book fits your exam |
| [Burp Suite Certified Practitioner](https://portswigger.net/web-security/certification) | practical web testing | fits people who finished the PortSwigger labs. The exam needs a paid subscription of Burp Suite Professional, and the certificate is valid for five years |
| [OffSec OSCP and OSCP+](https://www.offsec.com/courses/pen-200/) | practical penetration testing | a hard exam and a high price. The "+" has to be renewed after three years, the OSCP itself doesn't expire |

**A simple order:** finish the twelve weeks first. If you still want more, look at five job ads that you would like to answer, and see what they really ask for. A journal with fifty entries and two good reports is worth showing, too.

## Checklist

- [ ] Separate account, lab tested, journal started
- [ ] Week 1: Bandit 0 to 10
- [ ] Week 2: Bandit 11 to 20, five easy flags, `target` scanned
- [ ] Week 3: SQL injection and path traversal labs
- [ ] Week 4: XSS, authentication and access control labs
- [ ] Week 5: CryptoHack Introduction, Cryptopals set 1
- [ ] Week 6: Modular Arithmetic, plus Cryptopals set 2 or Krypton
- [ ] Week 7: Natas 0 to 10
- [ ] Week 8: Juice Shop and a report on three findings
- [ ] Week 9: pwn.college, two dojos started
- [ ] Week 10: two investigations with a timeline
- [ ] Week 11: one guided path finished
- [ ] Week 12: first live CTF, two write-ups read
- [ ] Lab containers and images removed

**Back to:** [track overview](README.md).
