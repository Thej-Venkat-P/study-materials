# Secure development and supply chain — keep the code safe that you write, and the code that you only install

**12 · Cybersecurity › Web application security · Lesson 06** · ~85 min · Level: Core · Prerequisites: [lesson 02 — Injection](02_injection.ipynb), [lesson 05 — Access control, SSRF and API security](05_access_control_ssrf_and_api_security.ipynb); helpful: [CI/CD](../../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md) · updated: 2026-12-26

## What you'll learn

- Give security a fixed place in **every phase** of a project, also in a team of two.
- Use the **OWASP Top 10:2025** as a checklist for your own application.
- Review a change with a **security eye**: seven questions that find most mistakes.
- Choose between **SAST, SCA, secret scanning and DAST**, and say what each of them can't see.
- React correctly when a **key was committed** to Git, and know why deleting the line isn't enough.
- Install dependencies so that a **changed or brand-new malicious package** doesn't reach you easily.
- Explain what a **hash, a signature, a provenance statement and an SBOM** prove, and what they don't.

## Big picture

Think of a restaurant kitchen. A good cook isn't enough. The dish is only as safe as the ingredients that were delivered, the fridge, and the list of people who have a key to the back door. Nobody can taste every tomato. So a good kitchen has *habits*: known suppliers, labels with dates, a check at the door, and a plan for a bad delivery.

Software works the same way. Lessons 01 to 05 were about cooking: queries, output, sessions, permissions. This lesson is about the kitchen:

| Kitchen | Software | Section |
|---|---|---|
| hygiene at every step, not only at the end | secure development life cycle | 1 |
| the inspector's checklist | OWASP Top 10 | 2 |
| a second pair of eyes | code review | 3 |
| thermometer, smoke detector | scanning tools | 4 |
| who has a key to the back door | secrets | 5 |
| ingredients and suppliers | dependencies | 6 |
| label and seal on the package | SBOM, signature, provenance | 7 |
| the supplier calls: "don't use batch 17" | vulnerability reports | 8 |

**Supply chain** means everything that takes part in making and delivering your software, but wasn't written by you: libraries, build tools, registries, and the accounts of all people involved.

**Running example.** *Juniper Cup*, our made-up tea shop, has two developers, a repository at a code host, a Python web application with 12 direct dependencies, and a pipeline that builds and deploys it.

## 1. Security in every phase

A **secure development life cycle** (secure SDLC) doesn't add one big "security phase" at the end. It adds one or two small activities to each phase that you have anyway:

```mermaid
flowchart LR
    P["Plan<br/>security<br/>requirements"] --> D["Design<br/>threat model"]
    D --> C["Code<br/>safe defaults,<br/>review"]
    C --> B["Build and test<br/>scans, security<br/>tests"]
    B --> R["Release<br/>signed, small,<br/>reversible"]
    R --> O["Operate<br/>updates, logs,<br/>reports"]
    O -- "what we learned" --> P
```

**Reading the diagram:** the arrow back is the important one. Every incident and every finding should end as a new requirement or a new test, so that the same mistake can't return quietly.

Three public documents help, each with a different question:

| Document | Answers | State in December 2026 |
|---|---|---|
| [NIST SSDF](https://csrc.nist.gov/projects/ssdf) (SP 800-218) | *how should a team work?* | version 1.1; [1.2 is a draft](https://csrc.nist.gov/pubs/sp/800/218/r1/ipd) from December 2025 |
| [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | *what must the application do?* A long list of testable requirements | version 5.0.0, May 2025 |
| [OWASP Top 10](https://top10.owasp.org/2025/) | *which mistakes are most critical?* | edition 2025 |

**A plan for a team of two.** This is what Juniper Cup does:

| When | What | Time |
|---|---|---|
| new feature | four questions of the [threat model](../01-foundations/02_threat_modeling.md), and one line "who may do this?" in the ticket | 15 min |
| every change | review by the other person, with the questions of section 3 | 10 min |
| every push | tests, code scan, dependency scan, secret scan | automatic |
| every week | merge the dependency updates | 20 min |
| every three months | go through the Top 10 list, close old accounts, restore a backup as a test | half a day |

**For you:** even a project of one person can do the third and the fourth line.

## 2. The OWASP Top 10:2025 as a checklist

The [current edition of the OWASP Top 10 is from 2025](https://top10.owasp.org/2025/0x00_2025-Introduction/). Compared with 2021 it has two new categories and one consolidation: SSRF ([lesson 05](05_access_control_ssrf_and_api_security.ipynb)) now belongs to number 1.

The [system design track](../../10-system-design/01-fundamentals/14_security_fundamentals.md) shows the list from a designer's view. Here is the version for somebody who has the code open. Answer each question with a *file name or a test*, not with "yes":

| # | Risk | Question for your project | More in |
|---|---|---|---|
| A01 | Broken Access Control | Which test proves that Mia can't open Tom's order? | [lesson 05](05_access_control_ssrf_and_api_security.ipynb) |
| A02 | Security Misconfiguration | Is debug mode off in production? Who can reach the admin page? Which headers do we send? | [lesson 01](01_web_security_model.ipynb) |
| A03 | Software Supply Chain Failures | Where is the list of everything we ship? Who can publish a release? | sections 5 to 7 |
| A04 | Cryptographic Failures | What is stored unencrypted? How are passwords stored? | [password storage](../02-cryptography/04_password_storage_and_cracking.ipynb) |
| A05 | Injection | Does any query, command or page mix text from outside with code? | lessons [02](02_injection.ipynb) and [03](03_xss_and_csrf.ipynb) |
| A06 | Insecure Design | Where is the threat model? What happens if somebody uses the feature 10,000 times? | [threat modeling](../01-foundations/02_threat_modeling.md) |
| A07 | Authentication Failures | What stops guessing? Does the session ID change at login? | [lesson 04](04_authentication_and_sessions.ipynb) |
| A08 | Software or Data Integrity Failures | Do we run or load anything without checking where it came from? | section 7 |
| A09 | Security Logging and Alerting Failures | Who gets a message when 500 logins fail, and how fast? | [logging and monitoring](../05-defensive-operations/01_logging_and_monitoring.ipynb) |
| A10 | Mishandling of Exceptional Conditions | What does the code answer when a check *can't be done*? | next paragraph |

**A list is a start, not a proof.** The Top 10 names groups of mistakes. For requirements that you can test one by one, use the ASVS.

### A10 in ten lines: when the check itself fails

[Number 10 is new](https://top10.owasp.org/2025/A10_2025-Mishandling_of_Exceptional_Conditions/). Its most important case: a security check ends with an error, and the program goes on as if the answer had been "yes". This is called **failing open**. At Juniper Cup only Ana (staff) may refund an order, and a small service knows the permissions:

```python
def may_refund_v1(service, user):
    try:
        if not service.allows(user, "refund"):
            return False
    except TimeoutError:
        pass                      # "it's only the permission service"
    return True
```

If the service answers "no", the result is `False`. If it doesn't answer at all, the exception is swallowed, and the function reaches `return True`. The repaired version **fails closed**: no answer means no. In the test, `PermissionService` is a small stand-in that raises `TimeoutError` when `working` is `False`.

```python
def may_refund_v2(service, user):
    try:
        return service.allows(user, "refund")
    except TimeoutError:
        return False              # and log it: somebody should look

def test_refund(may_refund):
    assert may_refund(PermissionService(working=True), "ana")
    assert not may_refund(PermissionService(working=True), "mia")
    assert not may_refund(PermissionService(working=False), "mia"), "open when the service is down"
```

```text
may_refund_v1 FAILED: open when the service is down
may_refund_v2 PASSED
```

**What just happened:** the first two lines of the test pass for both versions. Only the third one, with a broken service, tells them apart. So test three cases for every check that protects something: allowed, not allowed, and *can't tell*.

**For you:** search your code for `except` blocks that contain only `pass`. Was each one a decision, or an accident?

## 3. Review a change with a security eye

These seven questions work for a colleague's change, for your own, and for code that an AI assistant wrote:

1. **Input:** what comes from outside here, and where does it go? (Query, command, path, page, address of a request.)
2. **Permission:** where is the line that checks *this user, this object, this action*? If you have to search for it, it is probably missing.
3. **Error:** what happens if a call fails, times out or returns nothing?
4. **Output:** does the answer, the error message or the log contain more than the reader may know?
5. **Secrets:** is there a key, a password or an internal address in the change, also in tests and comments?
6. **New ingredients:** is there a new dependency, a new version, a new action in the pipeline? Why this one?
7. **Test:** which test would fail if somebody removed the protection next year?

Two habits make reviews work. **Keep changes small:** in 60 lines you find the missing check, in 1,500 lines you find a typing error. And **protect the main branch**: nobody merges alone, administrators included, and a change to the pipeline files needs a review as well, because the pipeline has the keys to production.

## 4. Four kinds of scanners

Each kind of scanner looks at something different, and each is blind in its own way:

| Kind | Looks at | Finds well | Can't see | Examples |
|---|---|---|---|---|
| **SAST** (static application security testing) | your source code, without running it | SQL built with an f-string, `shell=True` | whether a permission check is missing: it doesn't know your rules | Bandit, Semgrep, CodeQL |
| **SCA** (software composition analysis) | the list of your dependencies | versions with a *known* vulnerability | unknown weaknesses; whether you use the affected function at all | pip-audit, npm audit, Dependabot |
| **Secret scanning** | files and Git history | keys with a recognisable form | a password such as `summer-tea` in a normal sentence | Gitleaks, GitHub secret scanning |
| **DAST** (dynamic application security testing) | the running application, from outside | missing headers, error pages that say too much | code behind a login that it can't pass; the line where the mistake is | ZAP |

[Lesson 02](02_injection.ipynb) builds a tiny SAST tool, so you know how the first row works inside.

**No scanner finds "Mia can open Tom's order".** For the tool, the code is perfectly normal. Access control, the number one of the list, needs *your* tests and *your* review.

**Where they run.** The [CI/CD lesson](../../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md) explains pipelines. This job adds the first three kinds. It is an example, checked as YAML but not executed; replace each `<commit-sha>` by a real one (section 6 explains why):

```yaml
name: security
on:
  pull_request:
  schedule:
    - cron: "0 5 * * 1"          # Mondays too: new vulnerabilities appear in old code

permissions:
  contents: read                 # this job may read the code and nothing else

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<commit-sha>        # v6
        with:
          fetch-depth: 0         # the whole history, for the secret scan
      - uses: actions/setup-python@<commit-sha>    # v6
        with:
          python-version: "3.14"
      - run: pip install --require-hashes -r requirements-tools.lock
      - run: bandit -r shop                               # SAST
      - run: pip-audit --require-hashes -r requirements.lock   # SCA
      - run: gitleaks git --redact                        # secrets (installed beforehand)
```

DAST needs a running copy, so it comes later, against your *own* test environment. ZAP has a [baseline scan](https://www.zaproxy.org/docs/docker/baseline-scan/) for this: it visits the pages for about a minute and only looks at the answers, without attacking.

**A scanner is a dependency, too.** The `litellm` incident in section 6 began with an access token that leaked through a manipulated copy of a scanner. So the scan job gets no secrets, and may only read.

**False alarms are the real enemy.** If the first scan reports 140 findings and blocks every change, somebody soon switches it off. Better: let the build fail only for *new* and *serious* findings, put the old ones on a list with a date, and write a reason next to each finding that you ignore.

## 5. Secrets in repositories

A **secret** is a value that opens a door for whoever has it: an API key, a database password, a token, a private key. This is how it usually starts. The file `settings.py` in a commit called "Add payment":

```python
PAY_KEY = "FAKE-pay-key-123"
```

Somebody notices, and "removes" it in the next commit, "Read the key from the environment":

```python
import os

PAY_KEY = os.environ["PAY_KEY"]
```

The new code is right. But is the key gone? This is real output from a small practice repository with these two commits:

```text
$ grep -c FAKE settings.py
0
$ git log --oneline -S "FAKE-pay"
ab67986 Read the key from the environment
78290dc Add payment
$ git log -p -S "FAKE-pay" -- settings.py | grep FAKE
-PAY_KEY = "FAKE-pay-key-123"
+PAY_KEY = "FAKE-pay-key-123"
```

**What just happened:** the file contains no key any more (`0` matches). But `git log -S` lists every commit that added or removed the text, and `-p` shows the lines. Everybody with a copy of the repository has the key, and so does every fork and every backup.

So the order after a leak is this:

```mermaid
flowchart TD
    L["A key was pushed"] --> R["1 Revoke it at the provider,<br/>create a new one"]
    R --> U["2 Was it used?<br/>read the provider's log"]
    U -- "yes or unknown" --> I["Treat it as an incident:<br/>what could the key do?"]
    U -- "no" --> S["3 Store the new key in a<br/>secrets manager"]
    I --> S
    S --> T["4 Add a scanner, so that<br/>it doesn't happen again"]
    T --> H["5 Clean the history?<br/>Only for data that<br/>can't be revoked"]
```

**Reading the diagram:** revoking comes first, because it is the only step that stops an attacker. Cleaning the history comes last. [GitHub's guide](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository) recommends rewriting the history only for data that can't be revoked, such as personal data.

**Where secrets belong**, best first: no long-lived secret at all (the platform gives the program an identity and a token for minutes), a secrets manager, environment variables that the platform fills in. A local `.env` file is fine for development if it holds only test keys and is listed in `.gitignore`. Give each environment its own key, and let each key do only one thing. Then a leak is small.

**The test.** A few lines are enough to stop the simplest cases before they are committed:

```python
import re

PATTERNS = {
    "assigned secret": re.compile(
        r"""(?i)(password|passwd|secret|token|api_?key|pay_?key)\s*[:=]\s*["'][^"']{8,}["']"""),
    "private key": re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
}

def find_secrets(text):
    return [(number, name)
            for number, line in enumerate(text.splitlines(), 1)
            for name, pattern in PATTERNS.items() if pattern.search(line)]
```

```text
old settings.py: [(1, 'assigned secret')]
new settings.py: []
```

The first pattern means: a suspicious name, then `=` or `:`, then a quoted text of at least 8 characters. It misses a key with a harmless name, and it reports `password = "your password"` in the documentation. Real tools know the exact form of many key types; use one of them as a **pre-commit hook**, a check that runs on your computer before each commit. Code hosts can also refuse the push. On GitHub this [push protection](https://docs.github.com/en/code-security/concepts/secret-security/push-protection) is on by default for users who push to public repositories. For a whole repository, private ones included, somebody has to switch it on.

**For you:** run `git log -p | grep -i -E "api_?key|password|secret"` in your oldest project. If you find a real key, start with step 1, today.

## 6. Dependencies: code that you run but didn't write

Juniper Cup has 12 direct dependencies. Each of them needs others, the **transitive** dependencies, so 60 packages may end up on the server. Every one runs with the same rights as your own code, and many run something already *during the installation*.

A package can have a **mistake**, like the logging library Log4j in December 2021: SCA tools and quick updates help. Or it can be **hostile**, because somebody wanted it to be. This happens in five ways:

| Way in | What happens | Known case | First defence |
|---|---|---|---|
| **Typosquatting** | a package with almost the right name waits for typing errors | `requets` instead of `requests` (made-up example) | copy names from the project's own page; lock file |
| **Dependency confusion** | your *internal* package name is registered on the public registry, and the installer takes that one | [pip's documentation](https://pip.pypa.io/en/stable/cli/pip_install/) warns about `--extra-index-url` | one registry that you control, reserved names |
| **Stolen maintainer account** | a new version of a *genuine* package contains something new | "Shai-Hulud" on npm, 2025, more than 500 package versions | cooldown, hashes |
| **Attack on the build** | the source is clean, the finished package isn't | [SolarWinds](https://top10.owasp.org/2025/A03_2025-Software_Supply_Chain_Failures/) 2019, about 18,000 organisations | provenance (section 7) |
| **Patience** | somebody helps a project until they may publish releases, and then hides a back door in one | [XZ Utils](https://tukaani.org/xz-backdoor/), March 2024 | few dependencies, several maintainers |

**AI assistants add a sixth way.** They sometimes suggest packages that don't exist, and somebody can register the invented name. A study of 16 models, ["We Have a Package for You! A Comprehensive Analysis of Package Hallucinations by Code Generating LLMs"](https://arxiv.org/abs/2406.10279), measured at least 5.2% invented names for commercial models and 21.7% for open ones. Newer models may do better, but the rule stays: look at the package's page before you install a name that you have never seen.

### Step 1: lock the versions, with hashes

`teapot>=1.4` in a requirements file means "whatever is newest at that moment". A **lock file** names the exact version of every package, transitive ones included. With **hashes** it also names the exact *content* ([lesson on hashes](../02-cryptography/01_hashes_macs_and_randomness.ipynb)). A model of the difference:

```python
import hashlib

good = b"def brew(): return 'tea'"
changed = b"def brew(): return 'tea'  # plus something new"
LOCK = {"teapot==1.4.2": hashlib.sha256(good).hexdigest()}

def install_v1(name, file):            # looks only at the name and version
    return "installed"

def install_v2(name, file):            # looks at the content, too
    if hashlib.sha256(file).hexdigest() != LOCK.get(name):
        return "refused: the file isn't the one in the lock file"
    return "installed"

def test_changed_file(install):
    assert install("teapot==1.4.2", good) == "installed"
    assert install("teapot==1.4.2", changed) != "installed", "a changed file was installed"
```

```text
install_v1 FAILED: a changed file was installed
install_v2 PASSED
```

In practice you don't write this yourself. (The two commands are examples for Juniper Cup's files and were not run here.)

```bash
uv pip compile --generate-hashes requirements.in -o requirements.lock   # you list 12, it writes all 60
pip install --require-hashes --only-binary :all: -r requirements.lock
```

[`--require-hashes`](https://pip.pypa.io/en/stable/topics/secure-installs/) refuses everything that has no hash or the wrong one. `--only-binary :all:` accepts only finished packages, so no build script of a stranger runs during the installation. With npm, use `npm ci` (it installs exactly the lock file) and the setting `ignore-scripts`. Note that `pip freeze` writes versions but no hashes. The `requirements-lock.txt` of this course is of that kind: good for repeating a result, weaker as a protection.

### Step 2: wait a few days

A lock file protects you until you update. What if you update in the wrong hour? [PyPI's report of April 2026](https://blog.pypi.org/posts/2026-04-02-incident-report-litellm-telnyx-supply-chain-attack/) describes such a case: hostile versions of the popular package `litellm` were downloaded more than 119,000 times, although PyPI blocked them only 2 hours and 32 minutes after the upload.

The rule "we install nothing that is younger than 3 days" would have been enough: 72 hours are about 28 times longer than these versions were available. This is a **cooldown**, and it costs one line:

| Tool | Setting (December 2026) |
|---|---|
| pip 26.1 or newer | `--uploaded-prior-to P3D` |
| uv | `exclude-newer = "P3D"` |
| npm 11 | [`min-release-age=3`](https://docs.npmjs.com/cli/v11/using-npm/config) |

The price: a *security fix* also arrives three days later. So allow an exception for urgent fixes. Update tools such as Dependabot and Renovate skip the waiting time for security updates by themselves.

### Step 3: pin the actions of your pipeline, too

`uses: some-org/some-action@v4` looks like a fixed version. But `v4` is a **tag**, a label that its owner can move to other code. That happened in March 2025: the tags of [`tj-actions/changed-files`](https://github.com/advisories/GHSA-mrrh-fwg8-r2c3), used by more than 23,000 repositories, were moved to a version that wrote the secrets of the pipeline into its log. A full commit SHA can't be moved, because it is a hash of the content. [GitHub's guide](https://docs.github.com/en/actions/reference/security/secure-use) recommends exactly this.

### Before you add a package

The safest dependency is the one you don't have. Ask in this order: Can the standard library do it? Is it 20 lines that I could write and test? If not: is the name exactly right, and linked from the project's own page? Is there more than one maintainer, and a release within the last year? How many further packages does it bring? Does it run a script during installation, and why?

**For you:** `pip list --not-required` shows the packages that no other package needs. Do you recognise all of them?

## 7. Hash, signature, provenance, SBOM: what does each one prove?

| Proof | Answers | Doesn't answer |
|---|---|---|
| **Hash** | Is this the same file as the one in my list? | Was the file in my list good? |
| **Signature** | Did the owner of this key approve this file? | Was the owner careful, or was the key stolen? |
| **Provenance** | From which source, and on which build system, was it made? | Is the source harmless? |
| **SBOM** (software bill of materials) | What is inside? | Is it safe? Is the list complete? |

**Signatures** are explained in [public-key cryptography and PKI](../02-cryptography/03_public_key_crypto_and_pki.ipynb). They prove who, not what: the XZ releases with the back door were correctly signed, by the person who had built them. A second weak point is the private key that somebody must keep for years. [Sigstore](https://docs.sigstore.dev/about/overview/) avoids it: the signer logs in with an existing identity, gets a key that is valid for a few minutes, and the signature is written into a public log. On PyPI, with [trusted publishing](https://docs.pypi.org/trusted-publishers/) your pipeline proves who it is and gets a short-lived token, so no upload password lies around; with [attestations](https://docs.pypi.org/attestations/) the package carries a signed statement about the workflow that built it.

**Provenance** has levels. [SLSA](https://slsa.dev/spec/v1.2/build-track-basics) (say "salsa", version 1.2) defines them for builds: level 1, a provenance document exists; level 2, it is signed by a hosted build platform; level 3, the platform is hardened, so that even the build job itself can't forge it.

**An SBOM is the list of ingredients on the package.** You need it on the day after a disclosure: "Do we use Log4j anywhere, and which version?" Without a list, somebody has to look into every server. With SBOMs it is a search. An excerpt in the format CycloneDX (current version 1.7; the other common format is SPDX, version 3.0):

```json
{
  "bomFormat": "CycloneDX",
  "specVersion": "1.7",
  "components": [
    {"type": "library", "name": "teapot", "version": "1.4.2", "purl": "pkg:pypi/teapot@1.4.2"}
  ]
}
```

The `purl` (package URL) names the registry, too, so it is unambiguous. Generate the SBOM in the pipeline, from the real build, and keep it with each release.

**Authorities ask for this, too.** The US agency CISA published new recommendations, the [minimum elements for an SBOM](https://www.cisa.gov/resources-tools/resources/2026-minimum-elements-software-bill-materials-sbom) in July 2026. In the EU it is law: the [Cyber Resilience Act](https://digital-strategy.ec.europa.eu/en/policies/cyber-resilience-act) covers products with digital elements: manufacturers have had to report actively exploited vulnerabilities since September 2026, and most other duties start on 11 December 2027. (General information, not legal advice.)

## 8. When somebody reports a vulnerability

Prepare three things while it is quiet:

- **An address.** Put a file at `/.well-known/security.txt` with a contact and an expiry date; [RFC 9116](https://www.rfc-editor.org/rfc/rfc9116.html) defines it in a few lines. Thank people who report, never threaten them.
- **An order.** Is the affected code in use? Can it be reached from outside? Is it already being exploited? Three times "yes" means today. The lesson on [vulnerability management](../05-defensive-operations/04_vulnerability_management.ipynb) in section 05 shows how to rank findings.
- **A quick way out.** You must be able to update one package and deploy within an hour, tests included.

Afterwards ask which test or question would have found it earlier. That is the arrow back in the first diagram.

## Visualize it

The way of a line of code from a keyboard to production, and what can go wrong at each stop:

```mermaid
flowchart TD
    subgraph OWN["Your side"]
        A["1 Laptop"] --> B["2 Repository"]
        B --> C["3 Build"]
        C --> D["4 Your release"]
        D --> E["5 Production"]
    end
    subgraph OTHER["Other people's side"]
        X["6 Their repository"] --> Y["7 Their build"]
        Y --> Z["8 Package registry"]
    end
    Z -- "install" --> C
    Z -- "install" --> A
```

| Stop | What can go wrong | Control |
|---|---|---|
| 1 Laptop | a hostile package reads your tokens; a key gets into a commit | cooldown, pre-commit secret scan, short-lived tokens |
| 2 Repository | somebody pushes with a stolen account | second factor, protected branch, review |
| 3 Build | an action was changed; the job has too many rights | commit SHA, read-only permissions |
| 4 Your release | the finished file is exchanged | signature, provenance, SBOM |
| 5 Production | an old version with a known mistake keeps running | inventory from the SBOM, quick updates |
| 6 and 7 Their side | stolen account, manipulated build | you can't control it: choose carefully, check provenance |
| 8 Registry | similar names, new hostile versions | exact names, hashes, cooldown |

**Reading the diagram:** look at the "install" arrow that ends at the laptop. A hostile package doesn't need to reach production. Your laptop is enough, because it has your tokens. From there it can go to stop 2, and then the whole left side is open. That is how Shai-Hulud spread from one developer to the next.

## Common mistakes

- **"We deleted the key from the code."** It is still in the history. Revoke it.
- **Installing the newest version of everything on every build.** Then a stranger decides when your code changes. Use a lock file with hashes, and update on purpose.
- **Never updating.** A lock file that is two years old protects you from new attacks and keeps every old hole open. Locking and updating belong together.
- **Reading "0 findings" as "secure".** It means that this tool knows nothing bad about this code. It hasn't looked at your permission rules.
- **Giving the pipeline all rights.** A test job only needs to read the code.
- **Trusting a package because it is signed or popular.** Both were true for packages that were taken over.

## Interview corner

**Q1. A colleague pushed an API key to a public repository and removed it one minute later. What do you do?**

<details>
<summary>Answer</summary>

Revoke the key at the provider first and create a new one, because the old one is in the history and programs search public repositories all the time. Then read the provider's log: was it used? If yes, or if I can't tell, I treat it as an incident and check what the key could do. The new key goes into a secrets manager. Finally I add a pre-commit scan and push protection.
</details>

**Q2. What is the difference between SAST, SCA and DAST? What does none of them find?**

<details>
<summary>Answer</summary>

SAST reads my source code, SCA compares my list of dependencies with known vulnerabilities, and DAST tests the running application from outside. None of them finds errors in business rules or most access control errors, because the code is technically normal and only I know who may see what. For that I need a threat model, reviews and my own permission tests.
</details>

**Q3. How do you protect a project against a hostile version of a genuine package?**

<details>
<summary>Answer</summary>

In layers. A lock file with hashes, so that nothing changes without a commit. A cooldown of a few days, because most such versions are found quickly. No installation scripts where possible. A build job without secrets, so that a hostile package finds little. Fewer dependencies in general. And an SBOM, so that I can say within minutes whether we were affected.
</details>

**Q4. What does a signature on a package prove? And provenance?**

<details>
<summary>Answer</summary>

The signature proves that the owner of a key approved exactly this file. It doesn't prove that the content is harmless, or that the key wasn't stolen. Provenance says from which source and on which build system the file was made. It helps against a manipulated build, but not against hostile source code.
</details>

**Q5. The permission service is down. What should the shop do?**

<details>
<summary>Answer</summary>

Fail closed for everything that protects money or private data: refuse, show a friendly message, log it and alert somebody. Public pages can keep working. I add a test with a broken service, because "allow on error" usually happens by accident.
</details>

## Exercises

### Exercise 1 — which line of the checklist? (easy)

Assign each finding to one risk from A01 to A10: (a) The error page shows the database password. (b) Changing `?order=17` to `18` shows a stranger's order. (c) Nobody noticed 40,000 failed logins at the weekend. (d) A discount code can be used without limit, exactly as specified. (e) The server unpacks an update without checking its signature.

<details>
<summary>Solution</summary>

(a) A02, misconfiguration: detailed errors are switched on in production. A10 fits as well, because the error is handled badly. (b) A01. (c) A09. (d) A06: the code does what the plan says, the plan is wrong. (e) A08. Categories overlap; what counts is that somebody owns the repair.
</details>

### Exercise 2 — review this change (medium)

Find four problems with the questions of section 3, and name the repair for each.

```python
@app.post("/orders/<int:order_id>/refund")
def refund(order_id):
    order = db.execute(f"SELECT * FROM orders WHERE id = {order_id}").fetchone()
    try:
        audit.write("refund", order_id)
    except Exception:
        pass
    pay.refund(order["payment"], key="FAKE-live-key-9876")
    return {"order": dict(order)}
```

<details>
<summary>Solution</summary>

1. **Permission (the worst one):** nobody checks who is asking. Load the user from the session, require the right to refund, and answer 404 or 403 otherwise.
2. **Secret:** the key is in the code. Revoke it, then read a new one from the environment or the secrets manager.
3. **Error:** if the audit log fails, money moves without a trace. Refuse the refund, or at least raise an alarm. An `order` that doesn't exist also ends in an error page.
4. **Output:** `dict(order)` returns every column. List the fields that the page needs.

The f-string in the query is a fifth one. Here the route accepts only whole numbers, so it can't be abused today. Use a parameter anyway: the next person will copy the line. And question 7: where is the test that Mia can't refund an order?
</details>

### Exercise 3 — would you install it? (medium)

You need to turn titles into web addresses ("Green Tea" → `green-tea`). An AI assistant suggests `fast-slug-utils` (a name that I made up). Its page shows: first release 4 days ago, one maintainer, no link to a repository, a script that runs during installation, 11 dependencies. What do you do?

<details>
<summary>Solution</summary>

Don't install it. Each point alone may have a harmless reason, but together they are the picture of a package that waits for invented or mistyped names. The task is also small. For simple English titles, this is enough:

```python
import re

def slug(title):
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
```

`slug("Green Tea")` gives `green-tea`, and `slug(" Earl Grey, 100 g! ")` gives `earl-grey-100-g`. If you need accents and other alphabets, choose an established package, and look at its page and its repository first.
</details>

### Exercise 4 — a pipeline for Juniper Cup (hard)

The two developers have half a day. Choose at most five measures from this lesson, put them into order, and say for each one which risk it lowers and what it costs later. What do you leave out on purpose?

<details>
<summary>Solution</summary>

One good answer: (1) Protected main branch with review, and a second factor for both accounts: against stolen accounts and hasty changes; 10 minutes per change. (2) Secret scan before the commit and in the pipeline: against leaked keys; a false alarm now and then. (3) Lock file with hashes plus a 3-day cooldown: against hostile versions; 20 minutes per week for updates. (4) Dependency scan on every push and every Monday: against known vulnerabilities; the time to judge findings. (5) A permission test for each role and each route: against A01, the number one; some minutes per new route.

Left out for now: DAST (few pages) and SLSA level 3 (nobody else installs their software). An SBOM comes next. Another order is fine if you can defend it with likelihood and impact.
</details>

## Recap

- Security is a small habit in every phase, not a big phase at the end. Every finding becomes a rule or a test.
- The OWASP Top 10:2025 is a checklist of questions; answer them with a file or a test. When a check can't be done, the answer is *no*.
- Scanners find known patterns, known vulnerabilities and known key forms. They don't know who may see what.
- A key that was committed is public: revoke first, clean up later.
- Dependencies: few of them, exact names, lock file with hashes, a cooldown of some days, actions pinned to a commit SHA.
- Hash = unchanged, signature = who, provenance = from where, SBOM = what is inside. None of them means "harmless".

## Go deeper

- [OWASP Top 10:2025](https://top10.owasp.org/2025/) — each risk with examples and prevention; read A03 and A10 first, they are the new ones.
- [OWASP Application Security Verification Standard](https://owasp.org/www-project-application-security-verification-standard/) — testable requirements for the time after the Top 10.
- [NIST Secure Software Development Framework](https://csrc.nist.gov/projects/ssdf) — the practices of section 1, each with examples.
- [PyPI incident report on LiteLLM and Telnyx](https://blog.pypi.org/posts/2026-04-02-incident-report-litellm-telnyx-supply-chain-attack/) — a real attack hour by hour, and advice for users and maintainers of packages.
- [pip — Secure installs](https://pip.pypa.io/en/stable/topics/secure-installs/) — hashes in detail, including what they don't cover.
- [GitHub — Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use) — how to harden pipelines: permissions, secrets, commit SHAs.

**Next:** [04-systems-and-network-security · lesson 01 — Memory safety and exploit mitigations](../04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md).
