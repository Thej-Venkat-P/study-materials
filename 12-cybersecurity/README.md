# 12 · Cybersecurity

> **Status: complete (2026-12-27).** All 34 lessons in seven sections (23 notebooks), the 12-week practice roadmap and the interview bank (53 questions) are written and checked. Every lesson follows the [lesson format](../README.md#how-lessons-work); the notebooks run without Docker.

How to protect yourself, your systems and your code. The track starts with the basic ideas and personal security, goes on to cryptography, web applications, systems and networks, and then shows how defenders detect and handle incidents. A section on offensive techniques explains how attackers work, so that you know what you defend against, and prepares you for legal practice such as capture-the-flag games (CTFs).

> **The one rule of this track:** test only systems that you own, or for which you have explicit written permission. Every hands-on example here runs against code, sample files or containers on your own machine, and every attack is followed by its defence.

**Prerequisites:** [Python basics](../01-python/README.md), [operating systems](../02-core-cs/02-operating-systems/README.md) and [networking](../02-core-cs/03-networking/README.md). For the injection lesson also [SQL basics](../02-core-cs/01-databases/README.md), for the AI section the [Gen AI track](../07-gen-ai/README.md).
**Format:** Jupyter notebooks for hands-on topics, markdown with diagrams for concepts, and optional Docker labs.

## Map of the track

```mermaid
flowchart TD
    F["01 Foundations<br/>risk, hygiene, Linux, networks"] --> C["02 Cryptography"]
    F --> S["04 Systems and<br/>network security"]
    C --> W["03 Web application<br/>security"]
    W --> D["05 Defensive operations<br/>logs, detection, incidents"]
    S --> D
    D --> O["06 Offensive security<br/>and CTF"]
    W --> A["07 AI security"]
    O --> P["Practice roadmap<br/>12 weeks"]
```

**Reading the map:** an arrow means "read this first". Everything grows out of section 01. The offensive section comes late on purpose: by then you know how each hole is closed and how an attack shows up in a log. Section 07 needs the web section, the [Gen AI track](../07-gen-ai/README.md) and, for its second lesson, some [deep learning](../06-deep-learning/README.md).

**Short on time?** Read all of section 01, then 02/04 (passwords), 03/02 to 03/05 (web), 04/02 (hardening), 04/04 (ransomware) and 05/04 (what to patch first). These protect a small team against the most common attacks.

## Curriculum

### 01-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Security mindset and threat landscape](01-foundations/01_security_mindset_and_threat_landscape.md) | Core | markdown | confidentiality, integrity, availability; threat actors; attack surface; risk; defence in depth; the current landscape | ready |
| 02 | [Threat modeling](01-foundations/02_threat_modeling.md) | Core | markdown | data-flow diagrams; trust boundaries; STRIDE; attack trees; ranking risks; a worked model | ready |
| 03 | [Personal security hygiene](01-foundations/03_personal_security_hygiene.ipynb) | Core | notebook | passwords and entropy; password managers; MFA and passkeys; phishing; backups; home network; breach checks | ready |
| 04 | [Linux security basics](01-foundations/04_linux_security_basics.ipynb) | Core | notebook | users and permissions; SUID; sudo; services; SSH keys and hardening; logs | ready |
| 05 | [Network security basics](01-foundations/05_network_security_basics.md) | Core | markdown | ports and firewalls; VPNs; Wi-Fi security; segmentation; zero trust | ready |

### 02-cryptography

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Hashes MACs and randomness](02-cryptography/01_hashes_macs_and_randomness.ipynb) | Core | notebook | hash properties; SHA-2, SHA-3, BLAKE2; HMAC; secure random numbers; constant-time comparison | ready |
| 02 | [Symmetric encryption](02-cryptography/02_symmetric_encryption.ipynb) | Core | notebook | block ciphers and modes; authenticated encryption; why nonces must not repeat | ready |
| 03 | [Public key crypto and PKI](02-cryptography/03_public_key_crypto_and_pki.ipynb) | Core | notebook | RSA and Diffie–Hellman with toy numbers; elliptic curves; signatures; certificates and chains | ready |
| 04 | [Password storage and cracking](02-cryptography/04_password_storage_and_cracking.ipynb) | Core | notebook | salts; PBKDF2, scrypt, Argon2; cost tuning; why fast hashes fail; credential stuffing | ready |
| 05 | [Crypto failures and post quantum](02-cryptography/05_crypto_failures_and_post_quantum.ipynb) | Stretch | notebook | classic mistakes and their fixes; "don't roll your own"; ML-KEM and ML-DSA; migration | ready |

### 03-web-application-security

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Web security model](03-web-application-security/01_web_security_model.ipynb) | Core | notebook | same-origin policy; cookies and sessions; CORS; CSP and security headers | ready |
| 02 | [Injection](03-web-application-security/02_injection.ipynb) | Core | notebook | SQL injection on a local database; command injection; path traversal; fixes with tests | ready |
| 03 | [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb) | Core | notebook | stored, reflected and DOM XSS; output encoding; CSP; SameSite cookies and tokens | ready |
| 04 | [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb) | Core | notebook | login and reset flows; lockout; MFA; OAuth 2.0 and OIDC; JWT pitfalls | ready |
| 05 | [Access control SSRF and API security](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb) | Core | notebook | broken access control; mass assignment; SSRF; OWASP API Top 10 | ready |
| 06 | [Secure development and supply chain](03-web-application-security/06_secure_development_and_supply_chain.md) | Core | markdown | OWASP Top 10 as a checklist; secure SDLC; scanning tools; secrets; dependencies; SBOMs and signing | ready |

### 04-systems-and-network-security

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Memory safety and exploit mitigations](04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md) | Core | markdown | buffer overflow and use-after-free as concepts; ASLR, NX, canaries, CFI; memory-safe languages | ready |
| 02 | [Privilege escalation and hardening](04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb) | Core | notebook | common Linux misconfigurations as an audit checklist; hardening | ready |
| 03 | [Network attacks and defenses](04-systems-and-network-security/03_network_attacks_and_defenses.ipynb) | Core | notebook | spoofing and interception; DDoS; HSTS; intrusion detection; reading packet captures | ready |
| 04 | [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md) | Core | markdown | types and life cycle; warning signs; backups; endpoint protection; least privilege | ready |
| 05 | [Cloud and container security](04-systems-and-network-security/05_cloud_and_container_security.md) | Stretch | markdown | shared responsibility; IAM; leaked keys and public buckets; container isolation; Kubernetes basics | ready |

### 05-defensive-operations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb) | Core | notebook | what to log; parsing login and web logs with pandas; brute-force and impossible-travel detection | ready |
| 02 | [Detection engineering](05-defensive-operations/02_detection_engineering.ipynb) | Core | notebook | rules and anomalies; Sigma-style rules; MITRE ATT&CK; tuning with precision and recall | ready |
| 03 | [Incident response and forensics basics](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb) | Core | notebook | phases and playbooks; evidence; building a timeline; lessons learned | ready |
| 04 | [Vulnerability management](05-defensive-operations/04_vulnerability_management.ipynb) | Core | notebook | CVE, CVSS, EPSS, KEV; deciding what to patch first; disclosure and bug bounties | ready |
| 05 | [Frameworks and governance](05-defensive-operations/05_frameworks_and_governance.md) | Stretch | markdown | NIST CSF, CIS Controls, ISO 27001, SOC 2: what each one is for | ready |

### 06-offensive-security-and-ctf

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Ethics law and rules of engagement](06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md) | Core | markdown | authorisation; scope; responsible disclosure; what a test contract contains | ready |
| 02 | [Reconnaissance and enumeration](06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb) | Core | notebook | what a system reveals; ports and services; nmap in the lab; reducing your own exposure | ready |
| 03 | [Web exploitation walkthrough](06-offensive-security-and-ctf/03_web_exploitation_walkthrough.ipynb) | Core | notebook | a chain of small mistakes in a local practice app; OWASP Juice Shop; writing the report | ready |
| 04 | [Forensics and steganography for CTF](06-offensive-security-and-ctf/04_forensics_and_steganography_for_ctf.ipynb) | Core | notebook | file signatures; metadata; hidden data; packet-capture puzzles | ready |
| 05 | [Reverse engineering and binary exploitation intro](06-offensive-security-and-ctf/05_reverse_engineering_and_binary_exploitation_intro.md) | Stretch | markdown | reading a small program with a debugger; the stack; toy examples in a lab container | ready |
| 06 | [CTF playbook](06-offensive-security-and-ctf/06_ctf_playbook.md) | Core | markdown | categories; tools; learning from write-ups; teamwork; time management | ready |

### 07-ai-security

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [LLM application security](07-ai-security/01_llm_application_security.ipynb) | Core | notebook | OWASP Top 10 for LLM applications; prompt injection; tool and data leaks; defences | ready |
| 02 | [Attacks on ML models](07-ai-security/02_attacks_on_ml_models.ipynb) | Core | notebook | adversarial examples; data poisoning; model extraction; membership inference; defences | ready |

## Track files

- [practice-roadmap.md](practice-roadmap.md) — a 12-week plan with free and legal practice sites, a journal template and an optional note on certificates
- [interview.md](interview.md) — 53 questions with collapsible answers that connect several lessons, nine scenarios, a [decision tree](interview.md#something-looks-wrong-what-first), a table of [what each measure does not cover](interview.md#what-does-the-measure-not-cover) and a practice plan
- [Security labs](../docker/security-labs/README.md) — optional containers with the tools and two practice targets, cut off from the internet

## Sources and further study

- [OWASP Top 10](https://owasp.org/www-project-top-ten/)
- [OWASP Cheat Sheet Series](https://cheatsheetseries.owasp.org/)
- [NIST Cybersecurity Framework](https://www.nist.gov/cyberframework)
- [MITRE ATT&CK](https://attack.mitre.org/)
- [CIS Controls](https://www.cisecurity.org/controls)
- [CISA — Secure by Design](https://www.cisa.gov/securebydesign)
- [PortSwigger Web Security Academy](https://portswigger.net/web-security)
