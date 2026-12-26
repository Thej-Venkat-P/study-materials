# Cybersecurity interview questions — connect the lessons, decide, name the gap

**12 · Cybersecurity › Interview bank** · 53 questions · Level: Core · updated: 2026-12-27

**How to use this.** Read a question, answer it **aloud** for up to two minutes, and only then open the answer. Every lesson has its own "Interview corner" about its details. The questions here are different: they connect several lessons, make you decide something, or show a short piece of code with a mistake in it. If your answer was shaky, go back to the lesson named at the end.

**Contents:** [Foundations](#foundations) (Q1–Q6) · [Cryptography](#cryptography) (Q7–Q12) · [Web](#web-application-security) (Q13–Q20) · [Systems and networks](#systems-and-networks) (Q21–Q27) · [Defence](#defensive-operations) (Q28–Q34) · [Offence and CTF](#offensive-security-and-ctf) (Q35–Q40) · [AI](#ai-security) (Q41–Q44) · [Scenarios](#scenarios) (Q45–Q53) · [Decision tree](#something-looks-wrong-what-first) · [The gaps](#what-does-the-measure-not-cover) · [Numbers](#numbers-to-know) · [Phrases](#phrases-that-help-and-phrases-that-hurt) · [Practice plan](#practice-plan)

**The marks.** *Easy*: you should answer it after one reading of the lesson. *Medium*: you need two lessons, or a decision. *Hard*: there is no perfect answer, and the interviewer wants to hear how you weigh the options. For a first round, take only the easy ones of every group.

**How you are assessed.** Interviewers listen for four things: whether you know what is being protected, whether your measure fits the attack, whether you see its limits, and whether you stay calm, honest and inside your permission. A long list of tools impresses nobody.

**A good spoken answer** has four parts: the risk in one sentence, the measure, **what the measure does not cover**, and the next step. "Somebody could try leaked passwords on our login. I would offer passkeys. They don't cover a session that is stolen after the login, so I also keep sessions short and ask again before a payout."

All companies and people here are invented. The code marked as wrong is wrong on purpose. Test only what belongs to you, or what you have written permission for.

---

## Foundations

**Q1 (easy). A small firm says: "We have a firewall, virus protection and an online backup, so we have defence in depth." One administrator account manages all three. Do you agree?**

<details><summary>Answer</summary>

No. That is three controls on paper and one in reality: whoever gets this account switches off the first two and deletes the third. Layers only help each other if they **fail independently**. If each of three independent layers lets one attack in ten through, one in a thousand is left. If one password opens all three, nothing is multiplied.

I would give the backup its own login with a second factor, keep one copy that the administrator account can't delete, and send an alarm to a second person when a protection is switched off.

**Not covered:** independent layers don't stop somebody who uses permitted actions, such as an employee who pays a well-made fake invoice. That needs a rule for people: call back on a known number.

Lesson: [Security mindset](01-foundations/01_security_mindset_and_threat_landscape.md)
</details>

**Q2 (easy). Somebody changed the prices of a farm shop during the night. All five employees use the login "office". Which security properties are broken, and what do you change first?**

<details><summary>Answer</summary>

- **Integrity:** the prices are wrong.
- **Authenticity:** the system can't tell who is really behind "office".
- **Non-repudiation:** everybody can say "it wasn't me", and nobody can check it.
- **Confidentiality** is unclear: perhaps the visitor read things, too. **Availability** isn't affected; the shop is running.

First change: **one account per person**. Without it, no log means anything, and you can't take a right away from one person. After that: only two people may change prices, every change is logged with the old and the new value, and yesterday's list can be restored.

**Not covered:** a personal account shows which *account* did it, not who sat at the keyboard. It doesn't stop a stolen password either, so a second factor comes next.

Lessons: [Security mindset](01-foundations/01_security_mindset_and_threat_landscape.md), [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb)
</details>

**Q3 (easy). Threat model, risk list, penetration test: a start-up can afford one of them before it writes the first line of code. Which one, and what are the other two for?**

<details><summary>Answer</summary>

The **threat model**. It needs only a drawing, the team and an afternoon, and it finds design mistakes while they still cost nothing. There isn't even a program yet that somebody could test.

The **risk list** is where its results go: each risk with likelihood, impact, owner and date. It answers "what do we do first?", and it is updated for as long as the product lives.

The **penetration test** comes later, when something is running. It finds what was built differently from the drawing. If you pay for it too early, the testers find things that you could have found at the whiteboard.

**Not covered:** a threat model sees only what is in the drawing, so it misses programming mistakes and forgotten servers. A penetration test covers the agreed scope and days. "Nothing found" is not "nothing there".

Lessons: [Threat modeling](01-foundations/02_threat_modeling.md), [Rules of engagement](06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md)
</details>

**Q4 (medium). Rank these second steps for a login: code by text message, code from an app, "tap yes" on the phone, passkey. What does even the best one not cover?**

<details><summary>Answer</summary>

1. **Passkey** (or a security key). The browser adds the real address of the page to what is signed. So it is the only one of the four that works against a **fake page**.
2. **Code from an app**, about level with **"tap yes"**, if you must also type a number from the login page. Without the number, tired people tap yes.
3. **Code by text message:** better than nothing, but the phone number can be taken over.

All four stop a password that was stolen alone. The last three fail against a page that passes everything on within seconds.

**Not covered:** a session that is stolen *after* the login, malware on the device, and the way back in. If "I lost my phone" sends a link to a mailbox without a second factor, that mailbox is the real door. So I register two devices and print the recovery codes.

Lessons: [Personal security hygiene](01-foundations/03_personal_security_hygiene.ipynb), [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb)
</details>

**Q5 (easy). This is the list of open doors on a small web server. Which line do you deal with first, and how?**

```text
State   Local Address:Port
LISTEN  0.0.0.0:443
LISTEN  0.0.0.0:5432
LISTEN  0.0.0.0:22
LISTEN  127.0.0.1:6379
```

<details><summary>Answer</summary>

**5432**, the PostgreSQL database. `0.0.0.0` means that it listens on every network card, and a database has no business with strangers. My order is always: remove, then restrict, then harden. If only the web app on this machine needs it, I bind it to `127.0.0.1`. If another server needs it, the firewall allows exactly that one.

Next is 22 (SSH): keys only, and if possible reachable only through the VPN. 443 is the purpose of the machine. 6379 (Redis) listens only locally, which is right.

A trap: if the database runs in Docker with `-p 5432:5432`, the port is open although `ufw` says no. Write `127.0.0.1:5432:5432`, or no port at all.

**Not covered:** the list says what *listens*, not what is *reachable*. It also shows only IPv4. So I check from outside, with permission, and look at IPv6 as well.

Lessons: [Network security basics](01-foundations/05_network_security_basics.md), [Reconnaissance](06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb)
</details>

**Q6 (medium). "Everybody works through our VPN, so we have zero trust." What do you answer?**

<details><summary>Answer</summary>

That is nearly the opposite. The VPN decides **once, at the door**: you are inside. Zero trust gives up the idea that "inside" proves anything. NIST writes: "Network location alone does not imply trust." Every access is decided on its own, with three questions: who is this, which device is it, and does this person need this now?

The practical test: somebody steals one laptop. If it can reach accounting, the backups and every admin page, the VPN is a **master key**.

I would keep the VPN, because it hides services from the internet. Then I add a login with a second factor to every internal page, firewall rules *behind* the tunnel, and a way to block one device within minutes. No product is needed for that.

**Not covered:** zero trust limits how far an attacker gets. It doesn't stop a person with the right to see the data from misusing it.

Lesson: [Network security basics](01-foundations/05_network_security_basics.md)
</details>

---

## Cryptography

**Q7 (easy). Choose the tool: passwords of users, a health note in a database, a message from a payment provider to your server, a program that customers download. And what is base64 good for?**

<details><summary>Answer</summary>

- **Passwords:** Argon2id with a salt. Slow on purpose, and nobody can turn it back.
- **Health note:** AES-256-GCM. I must be able to read it again, and I want to notice changes. The key lives outside the database.
- **Message from the provider:** HMAC with a shared secret. Both sides know the key, and it proves "from them, and unchanged".
- **Download:** a digital signature. Customers can check it with the public key, but can't create one.
- **Base64:** for none of this. It is a way of writing, without any key. Everybody can read it.

The questions behind the choice: must I read it again? Who has to check it, and may the checker also be able to create it?

**Not covered:** HMAC and signatures prove where a message comes from, not that it is new. Against a repeated message I need a time or a number that is used once.

Lessons: [Hashes and MACs](02-cryptography/01_hashes_macs_and_randomness.ipynb), [Symmetric encryption](02-cryptography/02_symmetric_encryption.ipynb), [Password storage](02-cryptography/04_password_storage_and_cracking.ipynb)
</details>

**Q8 (medium). A colleague wrote this check for login tokens. Find at least three mistakes.**

```python
import base64, hashlib, hmac, json

KEY = b"changeme"

def sign(body):
    return hmac.new(KEY, body.encode(), hashlib.sha256).hexdigest()

def user_from(token):
    body, mark = token.split(".")
    user = json.loads(base64.urlsafe_b64decode(body))
    if user["role"] == "admin":
        return user                      # admins may always come in
    if mark == sign(body):
        return user
```

<details><summary>Answer</summary>

1. **The content is believed before it is checked.** Whoever writes `"role": "admin"` into the token is let in without any valid mark. This is the worst one.
2. **The key can be guessed.** `changeme` is in every word list, and it is in the repository. With it, anybody creates valid tokens.
3. **No end.** A token that is stolen today still works in five years.
4. **`==` on a secret value** can reveal through its timing how much of it was right. `hmac.compare_digest` doesn't.

The repair turns the order around: compare the mark first, then read the content, then check the expiry time.

```python
def user_from(token, now):
    body, _, mark = token.partition(".")
    if not hmac.compare_digest(mark.encode(), sign(body).encode()):
        return None
    user = json.loads(base64.urlsafe_b64decode(body))
    return user if now < user["exp"] else None
```

The key becomes 32 random bytes from a secrets manager. In a real project I would use a library.

**Not covered:** a correctly signed token that was stolen. Only a short lifetime or a list of blocked tokens helps there.

Lessons: [Hashes and MACs](02-cryptography/01_hashes_macs_and_randomness.ipynb), [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb)
</details>

**Q9 (medium). Bank details are encrypted in the database with AES-256-GCM. A tester with write access to the database copies the encrypted field of customer A into the row of customer B. It decrypts without an error. Is AES-GCM broken?**

<details><summary>Answer</summary>

No. GCM proves that this box was packed with our key and wasn't changed. It doesn't know **where the box belongs**. Nobody told it.

The repair is **associated data**: when I encrypt, I also pass the table, the column and the row number, for example `customers|iban|17`. They aren't encrypted, but they are part of the check. In row 18 the same box now fails. Old entries must be encrypted again once.

**Not covered:** somebody who controls the *application*. It holds the key and builds the correct associated data itself. An old value of the same row also still fits, unless a version number is included. And somebody with write access can still delete rows. So the rights in the database need the next look.

Lesson: [Symmetric encryption](02-cryptography/02_symmetric_encryption.ipynb)
</details>

**Q10 (easy). "The site has a valid certificate, so it is safe to pay there." What does the certificate really tell you?**

<details><summary>Answer</summary>

Two things: I am connected to the owner of **exactly this name**, and nobody on the way can read or change the traffic.

It doesn't say whether the owner is honest. Everybody can get a certificate for a name of their own, also for `my-bank-login.example`. It also says nothing about how well the shop stores my data.

For my *own* site I would add: automatic renewal, because the maximum lifetime is getting shorter (200 days since March 2026, 100 from March 2027, 47 from March 2029). HSTS, so that browsers don't even try HTTP. And a look into the public certificate logs, which show me when somebody gets a certificate for my name.

**Not covered:** look-alike names and a hacked server. The first needs a password manager or passkeys, because they compare the name exactly.

Lessons: [Public keys and PKI](02-cryptography/03_public_key_crypto_and_pki.ipynb), [Personal security hygiene](01-foundations/03_personal_security_hygiene.ipynb)
</details>

**Q11 (medium). You store passwords with Argon2id and 64 MiB per hash. The server has 8 GiB of memory left for logins. How many can be checked at once, and why might an attacker like this number?**

<details><summary>Answer</summary>

8 GiB ÷ 64 MiB = **128 logins at the same moment**. A thousand login attempts together would need more than 62 GiB. So a stranger can stop the server with a small script, without a single correct password. The strong protection has become a weak point for availability.

I limit how many checks run at once and let the others wait in a queue, I limit attempts per account and address, and I limit the password length to something generous. If necessary, I reduce the memory. OWASP's minimum is 19 MiB with 2 passes, which allows about 430 checks at once. I measure this on the real server.

**Not covered:** Argon2id only matters after the table has been stolen, and even then it doesn't save a password among the first 10,000 guesses. It does nothing against leaked passwords that are tried at the login page. For that I need a blocklist and a second factor.

Lesson: [Password storage](02-cryptography/04_password_storage_and_cracking.ipynb)
</details>

**Q12 (hard). Your company wants to become "quantum-safe". Put these in order: session cookies, a table of Argon2id hashes, patient files sent over TLS, the key that checks updates in devices which stay in use for 20 years, backups encrypted with AES-256.**

<details><summary>Answer</summary>

My rule: years the data must stay secret, plus years I need for the change. If the sum is longer than the time until a large quantum computer exists, I am already late. Nobody knows that time, so I look at the two numbers that I know.

1. **Patient files over TLS.** Somebody can record them today and decrypt them later. TLS 1.3 with the hybrid group X25519MLKEM768 often arrives with a normal library update, so I update and check it.
2. **The update key in the devices.** Nobody can misuse it today, but I can't easily replace it in 20 years of use. New devices must be able to accept a second kind of signature.
3. **Nothing urgent for the rest.** AES-256 and Argon2id don't rest on the mathematics that a quantum computer breaks, and a session cookie is worthless tomorrow.

NIST's dates help in meetings: RSA and elliptic curves are deprecated after 2030 and disallowed after 2035.

**Not covered:** files that somebody has already recorded. And no new algorithm repairs a stolen key or a wrong permission, which are today's real problems.

Lesson: [Crypto failures and post-quantum](02-cryptography/05_crypto_failures_and_post_quantum.ipynb)
</details>

---

## Web application security

**Q13 (easy). XSS, CSRF, SSRF: three similar names. Who is deceived in each case, and what is the main defence?**

<details><summary>Answer</summary>

| | Who is deceived | Main defence | What it doesn't cover |
|---|---|---|---|
| **XSS** | the *browser*: it runs a stranger's text as code of your site | encode the text for the place where it is shown | links with `javascript:`, HTML that you allow on purpose |
| **CSRF** | your *server*: it takes a request from a foreign page for the user's wish, because the cookie came along | a CSRF token, plus `SameSite` cookies | XSS on your own site, which can read the token |
| **SSRF** | your server as an *errand boy*: it opens an address inside your network for a stranger | a list of allowed hosts, no redirects | a permitted host that forwards requests |

The common pattern: somebody uses the trust that belongs to another. So the question for every request is: who *wanted* this, and how do I know?

Lessons: [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb), [Access control and SSRF](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

**Q14 (easy). Same-origin policy, CORS, CSP, `SameSite`: explain each in one sentence. Which one makes your API safer against a stranger with a script?**

<details><summary>Answer</summary>

- **Same-origin policy:** a page may not *read* the answers of another origin.
- **CORS:** your server *loosens* this rule for origins that you name.
- **CSP:** your page tells the browser from where it may load and run things.
- **`SameSite`:** the browser doesn't send a cookie along when the request starts on a foreign site (with `Lax`, a normal click on a link is the exception).

Which one stops the stranger with a script? **None.** All four are rules that *browsers* follow, to protect their users. A script isn't a browser and ignores them. The API is protected only by its own checks: who are you, may you do this, and how often?

That is why "we have a CORS problem, let's allow everything" is dangerous, and "CORS protects our API" is wrong as well.

**Not covered:** `SameSite` looks at the site, not at the origin. A badly protected subdomain still counts as "same".

Lesson: [The web security model](03-web-application-security/01_web_security_model.ipynb)
</details>

**Q15 (medium). The team says: "This is safe, we use parameters." Are they right?**

```python
def invoice(db, user_id, invoice_id):
    return db.execute(
        "SELECT number, total FROM invoices WHERE id = ?", (invoice_id,)
    ).fetchone()
```

<details><summary>Answer</summary>

They are right about SQL injection: the parameter stays data. But `user_id` comes in and is **never used**. Every logged-in customer sees every invoice by changing a number. This is broken access control at the level of objects, often called IDOR or BOLA.

```python
def invoice(db, user_id, invoice_id):
    return db.execute(
        "SELECT number, total FROM invoices WHERE id = ? AND owner = ?",
        (invoice_id, user_id),
    ).fetchone()
```

No row means 404, the same answer as for a number that doesn't exist. The `user_id` must come from the session, never from the request. The test needs **two users**: Mia asks for Tom's invoice and must get nothing.

**Not covered:** the same mistake in the list, the export, the PDF and the "change" function. Each needs the rule. Random numbers instead of 1, 2, 3 make guessing harder, but they are no check. A scanner won't report this either, because the code looks normal.

Lessons: [Injection](03-web-application-security/02_injection.ipynb), [Access control](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

**Q16 (medium). These headers come from a shop at `www.pinepebble.example`. The server copies the origin of every request into the second line. What do you change?**

```http
Set-Cookie: session=8412; Domain=pinepebble.example; Path=/
Access-Control-Allow-Origin: https://anything.example
Access-Control-Allow-Credentials: true
Content-Security-Policy: script-src 'self' 'unsafe-inline'
```

<details><summary>Answer</summary>

**The cookie, first of all.** `8412` can be guessed: try 8411. I need a long random value. `Secure`, `HttpOnly` and `SameSite` are missing, and `Domain` hands the cookie to every subdomain. Better:

```http
Set-Cookie: __Host-session=<32 random bytes>; Path=/; Secure; HttpOnly; SameSite=Lax
```

**CORS.** The server allows every origin, together with cookies. So a foreign page may read what the logged-in customer sees, as far as the browser sends the cookie along. Name the two or three origins that need it, or remove both lines.

**CSP.** `'unsafe-inline'` permits exactly what an XSS attack brings: script inside the page. Use a nonce for your own scripts.

**Not covered:** `HttpOnly` keeps a script from *reading* the cookie. A script on the page can still act with it. The headers are a second layer; the first one is encoding.

Lessons: [The web security model](03-web-application-security/01_web_security_model.ipynb), [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb)
</details>

**Q17 (medium). A customer lost a laptop and clicks "log out everywhere". What has to happen on your side?**

<details><summary>Answer</summary>

It depends on where the login lives:

- **Sessions on the server:** delete every session of this user. They end at once.
- **Signed tokens (JWT):** they stay valid until they expire, whatever the button says. So they live for minutes only, or every service checks a list of blocked tokens.
- **Refresh tokens:** revoke them. Otherwise the laptop gets a fresh access token in five minutes.
- **The side doors:** open reset links, keys for apps, "remember this device".

Then I tell the customer by mail what was ended. The test is simple: log in on two devices, click, and try both.

**Not covered:** what the finder did *before* the click. So payouts, a new address or a new password ask for the password or passkey again, even within a session. And if the browser has saved the password, logging out isn't enough: change it, too.

Lesson: [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb)
</details>

**Q18 (hard). Partners give you the address of a product picture, and your server fetches it. The code was reviewed and "checks everything". What is still wrong?**

```python
def fetch_picture(url):
    if not url.startswith("https://cdn.partner.example"):
        raise ValueError("not allowed")
    address = socket.gethostbyname(urlsplit(url).hostname)
    if ipaddress.ip_address(address).is_private:
        raise ValueError("internal address")
    return requests.get(url).content
```

<details><summary>Answer</summary>

1. **`startswith` isn't a check of the host.** `https://cdn.partner.example.other.example/` passes. Split the address and compare the host exactly.
2. **The name is looked up twice**, once for the check and once by `requests`. In between, the answer can change to an internal address (DNS rebinding). Connect to exactly the address that you checked.
3. **Redirects** are followed, and the new address isn't checked. Switch them off.
4. **`is_private` isn't the same as "not public".** `100.64.0.1`, for example, is neither private nor global. Ask for `is_global`.
5. **No limits** for time and size, and nobody checks that a picture came back.

With a fixed list of partners, exact comparison and no redirects, most of this disappears.

**Not covered:** a partner's server that forwards requests, or the next mistake in this function. So the second layer is the network: the fetching service may reach the internet, but nothing inside. In a cloud, the metadata service must demand a token (IMDSv2).

Lesson: [Access control and SSRF](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

**Q19 (easy). SAST, SCA, secret scan, DAST: which one finds each of these? (a) an f-string in an SQL query, (b) a known hole in a library, (c) a missing security header, (d) a cloud key in an old commit, (e) "Mia can cancel Tom's order".**

<details><summary>Answer</summary>

- (a) **SAST**, which reads the source code.
- (b) **SCA**, which compares the list of dependencies with known vulnerabilities.
- (c) **DAST**, which looks at the running application from outside.
- (d) **Secret scan**, if it reads the whole Git history and not only the newest files.
- (e) **None.** For a tool this code is perfectly normal, because it doesn't know your rules. You need a test with two users and a person who reviews the change.

(e) is the important one: broken access control is number one of the OWASP Top 10:2025.

**Not covered** by any scanner: a design that is wrong. And a scanner with 140 old findings that blocks every change is switched off within a week. So I block only new and serious findings, and put the old ones on a list with dates.

Lesson: [Secure development and supply chain](03-web-application-security/06_secure_development_and_supply_chain.md)
</details>

**Q20 (medium). One colleague says "pin all versions and never touch them", another "always install the newest". Who is right?**

<details><summary>Answer</summary>

Neither. The first collects **known** holes. The second is the first victim when somebody publishes a **hostile** version of a real package.

My middle way has three parts:

1. **A lock file with hashes**, so that every installation gets exactly the same files.
2. **Regular updates with a waiting time**, for example 3 days. In 2026, hostile versions of `litellm` were downloaded more than 119,000 times, although they were available for only 2 hours and 32 minutes. Three days of patience would have been plenty.
3. **An exception for security fixes** that concern us. They go out at once, with tests.

And the best dependency is the one we don't have.

**Not covered:** a back door that somebody prepares with patience and that nobody notices for weeks, as in XZ Utils in 2024. The waiting time doesn't help there. Few rights for the build, no secrets in it, and limited outgoing connections make the damage smaller.

Lesson: [Secure development and supply chain](03-web-application-security/06_secure_development_and_supply_chain.md)
</details>

---

## Systems and networks

**Q21 (medium). A buffer overflow and an SQL injection look completely different. What do they have in common, and why is one of them so much easier to get rid of?**

<details><summary>Answer</summary>

In both cases **data becomes control**. In SQL injection, text from outside becomes part of the command. In a buffer overflow, bytes from outside land on memory that decides what the program does next.

SQL injection has a clean cure: parameters. Command and data travel separately, so the mistake is impossible at this place. In C, a buffer and its neighbours lie in the same memory, and every single copy needs a correct length check. One forgotten check in a million lines is enough. The equally clean cure is a memory-safe language, but you can't rewrite old code in an afternoon.

So for old C code I combine: updates, mitigations in the compiler, fuzzing, and few rights for the program.

**Not covered:** neither cure knows your rules. A Rust program with perfect SQL parameters can still show Tom's data to Mia.

Lessons: [Memory safety](04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md), [Injection](03-web-application-security/02_injection.ipynb)
</details>

**Q22 (hard). This C code is built with stack canary, NX, ASLR and CFI. A guest types a name of 17 letters. Which of the four notices it?**

```c
struct guest {
    char name[16];
    int  is_staff;
};

void set_name(struct guest *g, const char *input) {
    strcpy(g->name, input);
}
```

<details><summary>Answer</summary>

**None of them.** The name needs 17 bytes plus the final zero. The last two bytes land in `is_staff`, which is now no longer 0, and the guest counts as staff. Inside one `struct` the order is fixed, so the compiler can't move the buffer away.

- The **canary** guards the way to the return address. The overflow never gets that far.
- **NX** prevents smuggled code from running. Here no code came in.
- **ASLR** hides addresses. The attacker needs none, because the neighbour is always next door.
- **CFI** checks jumps. Only a value has changed.

Checked library functions (`_FORTIFY_SOURCE`) do stop this simple case, because the compiler knows the size. They don't stop a loop that you wrote yourself.

The repair is a length check *before* copying, with a refusal if the name is too long.

**Not covered:** the check repairs this one line. For the rest you need tests with a sanitizer, fuzzing, or a memory-safe language.

Lesson: [Memory safety](04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md)
</details>

**Q23 (medium). You check a Linux server for ways from a normal user to root. What do you say about these three findings?**

```text
/etc/crontab:   PATH=/opt/tools/bin:/usr/bin:/bin
/etc/crontab:   30 3 * * *  root  cleanup --old
/opt/tools/bin  drwxrwxrwx  root root
```

<details><summary>Answer</summary>

Each line looks harmless, but **together** they are a way to root. The job runs as root and calls `cleanup` without a full path. The search begins in `/opt/tools/bin`, and everybody may write there. So anybody can put a program with this name into the folder, and root runs it at 03:30.

Three repairs, and I want all of them: mode 755 for the folder, the full path in the job, and a short `PATH`. Best of all, the job doesn't run as root, if it only cleans up its own files.

Then I look for traces: is there already a file that doesn't belong, and since when? After that I run the **whole** check again, because a second way may lead to the same place.

The general rule: a job is only as safe as every file *and every folder* on its path.

**Not covered:** correct rights don't help against a hole in the kernel or in `sudo` itself. Those need updates.

Lessons: [Privilege escalation](04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb), [Linux security basics](01-foundations/04_linux_security_basics.ipynb)
</details>

**Q24 (medium). Your server has a line of 1 Gbit/s. A flood of 20 Gbit/s arrives. A colleague wants to block the senders with firewall rules on the server. Good idea?**

<details><summary>Answer</summary>

No. The line in front of the server is already full. The rule throws packets away *after* they have used up the line, so customers still don't get through. The senders are probably forged as well, and I might block a partner.

Volume must be stopped **further out**, at the provider or at a CDN. That has to be arranged *before* the attack: contract, phone number, and how to switch it on. And my server may then accept only the traffic of the filter, or the attackers simply go around it.

Two other kinds of attack do belong on my side:

- half-open connections that fill a table: SYN cookies in the operating system;
- expensive requests, such as a search over everything: cache, limits, a cheaper query.

**Not covered:** filters against volume don't see a few hundred expensive but correct requests per second. And a DDoS is sometimes a distraction, so somebody keeps watching the other alarms.

Lesson: [Network attacks and defenses](04-systems-and-network-security/03_network_attacks_and_defenses.ipynb)
</details>

**Q25 (medium). "We are safe from ransomware: 2 TB are synchronised to the cloud every hour." The line has 100 Mbit/s. What do you object, and how long does a complete restore take?**

<details><summary>Answer</summary>

**A synchronised copy isn't a backup.** The encrypted files are synchronised, too, within the hour. Old versions may help, if the attacker's account can't delete them.

The restore: 2 TB are 16 × 10¹² bits. At 10⁸ bits per second that is 160,000 seconds, or **about 44 hours**, if the line is perfect. From a local disk with 110 MB/s it takes about 5 hours. Can the company stand still for two days? If not, it needs a local copy as well.

What I would build: one copy nearby for speed, one that nobody can change or delete for a fixed time, with its own login, and versions that go back further than an unnoticed intruder. And a regular restore test, with a stopwatch.

**Not covered:** backups bring data back. They don't help when the attackers have *copied* it and threaten to publish it. Against that, only storing less, giving fewer rights and noticing it early help.

Lesson: [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md)
</details>

**Q26 (medium). The author of this policy says: "The app can work with its files, and nobody can delete our backups." Is that true?**

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {"Sid": "AppFiles", "Effect": "Allow", "Action": "s3:*", "Resource": "*"},
    {"Sid": "SaveTheBackups", "Effect": "Deny", "Action": "s3:Delete*",
     "Resource": "arn:aws:s3:::larkfield-backups"}
  ]
}
```

<details><summary>Answer</summary>

No. The idea is right, because a Deny always wins. But it names only the **bucket**, not the objects in it. Those are called `larkfield-backups/*`. So every single backup can be deleted.

Even with the right name, two gaps would remain. The app could *overwrite* the backups with garbage, because only `Delete` is forbidden. And it can read everything, since the Allow covers all actions on all buckets.

I would turn it around: allow only reading and writing in the app's own folder. Everything else is refused by default. The Deny stays as a second lock, for `s3:*`, with both lines: the bucket and `/*`.

**Not covered:** a policy doesn't help when the administrator of the account is taken over, because that person can change the policy. So one copy belongs in another account, with a time lock.

Lessons: [Cloud and container security](04-systems-and-network-security/05_cloud_and_container_security.md), [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md)
</details>

**Q27 (medium). You may change only one thing in this file today. Which one, and why?**

```yaml
services:
  web:
    image: larkfield/web:latest
    ports: ["8080:8080"]
    environment:
      DB_PASSWORD: summer-tea
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
  db:
    image: postgres:latest
    ports: ["5432:5432"]
```

<details><summary>Answer</summary>

The **Docker socket**. Whoever can talk to it can start a new container with any rights, so it is the same as root on the host. One hole in the web app is then enough for the whole machine, all other containers included. Adding `:ro` doesn't help, because the socket still takes commands. If the app really needs one Docker function, a small service in between offers exactly this one.

Tomorrow, in this order: the port of the database disappears, because `web` reaches it through the internal network. The password moves to a secret and is **changed**, since it is in the file's history. Then a fixed version instead of `latest`, a normal user, `cap_drop`, limits.

**Not covered:** even a perfect file shares the kernel of the host. A hole there concerns all containers, so the host needs updates, and very different customers belong on separate virtual machines.

Lesson: [Cloud and container security](04-systems-and-network-security/05_cloud_and_container_security.md)
</details>

---

## Defensive operations

**Q28 (easy). This line writes your login log. Find three problems.**

```python
log.write(f"{datetime.now():%H:%M} login failed: {name} / {password}\n")
```

<details><summary>Answer</summary>

1. **The password is in the log.** Even a wrong one: it is often the right one with a typing mistake, or the password of another site. Everybody who may read logs can use it.
2. **The time is useless later:** no date and no time zone. When you compare three systems, nothing fits together. Use UTC with the date.
3. **The name comes from outside.** If it contains a line break, a stranger writes complete log lines of their own, for example an invented successful login. That is log injection.

```python
event = {"time": datetime.now(UTC).isoformat(timespec="seconds"),
         "event": "login", "result": "failed", "user": name, "source": source}
log.write(json.dumps(event) + "\n")
```

JSON turns the line break into the two characters `\n`, so one event stays one line. The source address was missing as well.

**Not covered:** a perfect log on the same server. Whoever takes over the server can delete it. So copies go to another machine at once, and somebody has to look at them.

Lesson: [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb)
</details>

**Q29 (medium). Last month there were 20 real attacks. Rule A has a precision of 0.5 and a recall of 0.4. Rule B has a precision of 0.05 and a recall of 0.95. Which one do you take?**

<details><summary>Answer</summary>

First I translate the numbers into work:

| | Found | Missed | Alerts per month | False ones |
|---|---|---|---|---|
| Rule A | 8 of 20 | 12 | 16 | 8 |
| Rule B | 19 of 20 | 1 | 380 | 361 |

I take **both, for different purposes**. A may wake somebody at night: every second alarm is real. B means about 13 alerts per day. At night nobody would take it seriously after a week. So it goes on a list that somebody reads in the morning, or it only counts together with a second, independent sign.

If the attack is a disaster within minutes, I accept more false alarms. That is a question of damage, not of statistics.

**Not covered:** both numbers are measured on *known* attacks. They say nothing about a kind of attack that nobody has labelled yet. And I check regularly whether the rule still gets data at all: silence can also mean a broken log source.

Lesson: [Detection engineering](05-defensive-operations/02_detection_engineering.ipynb)
</details>

**Q30 (hard). Your login is excellent: passkeys, limits, and alarms for strange logins. Still, an attacker works in a customer's account, and no alarm goes off. How is that possible?**

<details><summary>Answer</summary>

Most likely there was **no login**. A malicious program on the customer's computer copied the session cookie, and the attacker simply continues the session. All my protection stands at the door, and the attacker came in through the window.

What could notice it: one session that suddenly has a different country *and* a different browser; two addresses at the same time in one session; actions that don't fit, such as an export of everything at 3 a.m. For that, the log needs a mark for the session (not the session ID itself) and the important actions, not only logins.

What limits the damage: short sessions, asking for the passkey again before a payout or a new address, limits on exports, and one button that ends all sessions.

**Not covered:** if the attacker works *on the customer's own computer*, address and browser are right. Then only the unusual action, the extra confirmation or the customer can stop it.

Lessons: [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb), [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb), [Malware](04-systems-and-network-security/04_malware_and_ransomware.md)
</details>

**Q31 (medium). First foreign login: Monday, 22:10. Files encrypted: Thursday, 03:00. Backups run every night at 23:00. Which backup do you restore?**

<details><summary>Answer</summary>

Two answers, because systems and documents are different.

- **Systems** (programs, settings): the state from *before* the first access, so **Sunday 23:00**. Monday's backup is already 50 minutes too late. Installing them fresh is even better.
- **Documents:** the newest, **Wednesday 23:00**, after a check of the content. The work of four hours is lost.

If I put Wednesday's *systems* back, I bring the attacker's hidden access back, too.

But first I ask how sure "Monday, 22:10" is. It is the first login that we have *found*. Perhaps the logs begin on Monday. So I look for older traces, close the way in, and change the passwords and keys. Only then do I restore, the most important system first, and watch it closely for some weeks.

**Not covered:** a restore doesn't close the hole, and it doesn't bring copied data back.

Lessons: [Incident response](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb), [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md)
</details>

**Q32 (medium). Four open vulnerabilities, two people, one week. In which order?**

| | Where | CVSS | EPSS | On the KEV list? |
|---|---|---|---|---|
| A | library in an internal report tool | 9.8 | 0.004 | no |
| B | VPN gateway, reachable from the internet | 7.5 | 0.62 | yes |
| C | public web shop | 8.1 | 0.35 | no |
| D | editor on the laptops | 5.5 | 0.02 | yes |

<details><summary>Answer</summary>

**B, then C and D, then A.** The one with the highest score comes last.

- **B:** reachable by everybody and already used by attackers. Today or within three days, and I look for traces of an earlier break-in. The update doesn't throw out somebody who is already inside.
- **C:** reachable, and with a probability of 35 % that somebody somewhere exploits it within the next 30 days.
- **D:** on the KEV list, so somebody has really used it. That counts more than the low EPSS value. But it isn't reachable from outside.
- **A:** severe *if* it happens, but internal and quiet. It comes with the next planned update, once I have checked whether we use the affected function at all.

I don't multiply CVSS by EPSS. One is a severity, the other a probability, and the product looks more exact than it is.

**Not covered:** the lists know only holes with a number. Wrong settings, weak passwords and mistakes in our own code don't appear there.

Lesson: [Vulnerability management](05-defensive-operations/04_vulnerability_management.ipynb)
</details>

**Q33 (medium). Somebody logged in with a stolen password. Now the boss of an eight-person company says: "We buy ISO 27001, then this won't happen again." What do you advise?**

<details><summary>Answer</summary>

The wish is good, the order is wrong. An ISO 27001 certificate shows that security is *managed* in an orderly way: risks, responsibilities, checks, improvement. It doesn't switch on a second factor.

What stops a repetition is concrete, so I begin with the **CIS Controls**, group IG1. These are 56 basic safeguards, meant for exactly such companies: a second factor for everything that can be reached from outside, a list of accounts with names, updates, an isolated backup. I would add two things that come later in that list: somebody reads the logs, and somebody tests the restore.

For the boss I write **one page** in the language of the NIST CSF: today, target, date.

Then I ask who demands a certificate. If a contract or several customers do, we plan it, and the work so far counts. If only one form asks, honest answers with evidence are often enough.

**Not covered:** no framework proves that nobody can break in. An audit sees a scope, a period and a sample. The attacker looks for what lies outside.

Lesson: [Frameworks and governance](05-defensive-operations/05_frameworks_and_governance.md)
</details>

**Q34 (medium). You want to buy "Harbour Time", an online time clock for your staff. The seller sends this page and says: "All audited, no more questions needed." What do you notice? Today is 27 December 2026.**

```text
Report:     SOC 2, Type 2
System:     Harbour Payroll
Period:     1 January to 30 June 2026
Topics:     security
Exception:  3 of 25 former employees still had access after 30 days
```

<details><summary>Answer</summary>

1. **The wrong product.** The report is about *Payroll*, and we are buying *Time*. Perhaps they share everything, perhaps nothing. Ask.
2. **Old.** The period ended almost six months ago. What has changed, and when does the next report come?
3. **Topics.** Only security was examined. A time clock must also *work* at seven in the morning, so I ask about availability and the last restore test.
4. **The exception matters most.** Three of 25 in the sample, that is 12 %. Former employees with access could see our data. What was the cause, and what is different now?

The good news: it is Type 2, so the auditor tested whether the controls worked over a period, and the seller shows an unpleasant result.

My own questions remain: which data do they really need, how fast do they report an incident, and how do we get our data out?

**Not covered:** even a perfect report looks back. So I plan for the seller's bad day: little data, few rights, an access that we can block, and a contact on paper.

Lesson: [Frameworks and governance](05-defensive-operations/05_frameworks_and_governance.md)
</details>

---

## Offensive security and CTF

**Q35 (easy). You want to practise. Which of these may you test, and what is missing in the others? (a) your own app on your laptop, (b) your own rented server in the cloud, (c) a friend's shop, "sure, go ahead" on the phone, (d) your employer's website, to surprise the boss, (e) a system on a company's bug-bounty list.**

<details><summary>Answer</summary>

- (a) **Yes.** Stay on `127.0.0.1` and use invented data.
- (b) **Mostly.** The server is yours, the network isn't. The provider's terms say what is allowed.
- (c) **Not yet.** Get it in writing: what, when, how. And if the shop runs on a rented platform, its operator must agree as well.
- (d) **No.** Good intentions aren't a permission. Ask first; the surprise could be the end of your job.
- (e) **Yes, within the rules:** the listed systems, the permitted methods, only your own accounts.

The three questions for every case: does the permission come from somebody who *can* give it? Does it cover exactly this? Can I prove it?

**Not covered:** a permission for the system is no permission for the data of other people. If I see some, I stop and report it. (Laws differ between countries. This is general information, not legal advice.)

Lesson: [Rules of engagement](06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md)
</details>

**Q36 (medium). On the server, the list of open doors shows `0.0.0.0:3306`. Your authorised scan from outside gets no answer on 3306. The administrator says: "So it's fine." And you?**

<details><summary>Answer</summary>

It works, but it hangs on **one** layer. The database (3306 is MySQL) listens for everybody, and only a firewall is in the way. One new rule, a move to another network or a Docker setting, and it is open. No answer means "filtered on this path". It doesn't mean "closed".

I would do three things:

1. Bind the database to `127.0.0.1`, or to the one internal address that needs it. Then it stays closed even without the firewall.
2. Test from other places, within my permission: over IPv6, and from inside the network. An infected laptop in the office isn't stopped by the outer firewall.
3. Write an automatic check that fails when the list of open doors changes.

**Not covered:** the web server on the same machine still reaches the database. If somebody takes over the web app, only the rights of its database user protect the data.

Lessons: [Reconnaissance](06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb), [Network security basics](01-foundations/05_network_security_basics.md)
</details>

**Q37 (medium). A new tester writes: "XSS!!! CRITICAL. Your notes field is hacked. Fix ASAP. Screenshot attached." The finding is real. What do you improve?**

<details><summary>Answer</summary>

A director and a developer must both be able to work with it. So:

- **Title with who and what:** "Every customer can run their own code in the browser of the support staff".
- **Severity with a reason:** how likely, how bad. "High: any account is enough, and the code acts with the rights of the staff." Then it can be discussed.
- **Place and version:** which address, which test system.
- **Steps** that a stranger can repeat, with *expected* and *observed*.
- **Evidence**, with personal data and secrets masked. Reports get forwarded.
- **Cause and repair:** where the encoding is missing, and what helps until then.
- **What wasn't tested**, and later the result of the re-test.

And no exclamation marks. The tone decides whether people repair or defend themselves.

**Not covered:** one good finding isn't the whole picture. The same mistake probably exists in other fields, so the report recommends a search for the *pattern*.

Lessons: [Web exploitation walkthrough](06-offensive-security-and-ctf/03_web_exploitation_walkthrough.ipynb), [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb)
</details>

**Q38 (medium). A desktop program contains the key for your mail service. A colleague ran `strings` on the finished file, found nothing, and says: "Nobody can read it." Do you ship it?**

<details><summary>Answer</summary>

No. `strings` shows only readable text that lies in one piece. The key can be put together by the instructions, or be stored in another form, and a disassembler still shows it. And however well it is hidden: at some moment the program must *use* the key, and then it is in the memory of a computer that belongs to the customer.

The rule: **what you give away isn't secret.** Every customer has the same key, and I can't change it without breaking all installed copies.

So the key moves to my server. The program logs in as *this user*, and my server sends the mail, with a limit per account. If a key has already been shipped, it counts as leaked: replace it and read the provider's log.

**Not covered:** a user can still misuse the service with their own account. But now I see who it is, and I can block one account instead of all of them.

Lessons: [Reverse engineering](06-offensive-security-and-ctf/05_reverse_engineering_and_binary_exploitation_intro.md), [Secure development](03-web-application-security/06_secure_development_and_supply_chain.md)
</details>

**Q39 (easy). A CTF task gives you `holiday.jpg`, but no program opens it. These are its first bytes. What do you see, and what do you try next?**

```text
00000000: 8950 4e47 0d0a 1a0a 0000 000d 4948 4452  .PNG........IHDR
```

<details><summary>Answer</summary>

It isn't a JPEG. `89 50 4E 47 0D 0A 1A 0A` is the fixed beginning of a **PNG** file; a JPEG begins with `FF D8 FF`. The ending of a file name is only a label. The first bytes, the *magic bytes*, tell more, and `file` reads them for me.

My order, always on a **copy**, and with the hash of the original written down:

1. Rename it to `.png` and open it.
2. Read the metadata, and look for readable text with `strings`.
3. Look *behind* the end of the picture. A PNG ends with the block `IEND`. Whatever comes after it was added, and picture viewers ignore it.
4. Only then special tools for hidden data.

If I'm stuck, I write down what I have ruled out and work on another task for a while.

**Not covered:** magic bytes can be written by anybody, too. They are a hint about the content, not a proof that the file is harmless.

Lessons: [Forensics and steganography](06-offensive-security-and-ctf/04_forensics_and_steganography_for_ctf.ipynb); for the method: [CTF playbook](06-offensive-security-and-ctf/06_ctf_playbook.md)
</details>

**Q40 (medium). Your website builds every uploaded picture anew from its pixels. The boss says: "So nobody can hide anything in our pictures any more." Is that right?**

<details><summary>Answer</summary>

Half right. The rebuilding removes everything that lies *beside* the picture: a second file behind the end marker, the metadata with place and time, a wrong file type.

What lies *in* the pixels stays. With **steganography**, a text sits in the lowest bit of each colour value. Nobody sees it, and PNG keeps every bit. Saving as JPEG destroys this simple method, but not every method. If the text was also encrypted, it looks like noise, and I can't even prove that it is there.

Then I ask whether it matters. A hidden text in a holiday picture does nothing on its own. For a club, the dangerous things were the program in disguise and the place of somebody's home, and both are solved. For a company with secret plans it is different. There I limit **who may read the plans** and what may leave the network, because a filter for pictures won't find it.

**Not covered:** what everybody can see. The picture may still show a street sign or a badge.

Lessons: [Forensics and steganography](06-offensive-security-and-ctf/04_forensics_and_steganography_for_ctf.ipynb); for access rights: [Access control](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

---

## AI security

**Q41 (hard). Stored XSS and indirect prompt injection follow the same pattern. Why does encoding solve the first one, but not the second?**

<details><summary>Answer</summary>

The pattern: a stranger leaves text somewhere, and later it is read by something that has *more rights* than the stranger. For XSS that is the browser of an employee. For prompt injection it is the assistant that reads a mail, a web page or a document.

HTML has fixed rules for what is code and what is text. Encoding uses these rules, and the browser obeys them always. A language model has **no such border**. Instructions and data are both just text, and the model decides by probability. Marking the foreign text helps, but it is a request, not a lock.

So I protect the *surroundings*: as soon as foreign text is in the context, the assistant loses the dangerous tools, or a person confirms the exact action.

**Not covered:** the answer itself can still be wrong or misleading, because somebody else has influenced it. And its text goes into a web page, so I encode it as well.

Lessons: [LLM application security](07-ai-security/01_llm_application_security.ipynb), [XSS and CSRF](03-web-application-security/03_xss_and_csrf.ipynb)
</details>

**Q42 (medium). A shop assistant can pay money back. The model calls this tool and fills in the arguments. What is wrong, and what does the better version look like?**

```python
def refund(args):                            # args: written by the model
    order = ORDERS[args["order_id"]]
    if order["owner"] == args["user"]:
        pay_back(order, args["amount"])
        return "done"
```

<details><summary>Answer</summary>

The check compares two values, and **one of them comes from the model**. Whoever chats writes "I am Tom", and the model hands over `user = "tom"`. The amount isn't checked either.

```python
def refund(session_user, args):
    order = ORDERS.get(args["order_id"])
    if order is None or order["owner"] != session_user:
        return "no such order"
    if not 0 < args["amount"] <= order["paid"] - order["refunded"]:
        return "this amount isn't possible"
    return ask_a_person(order, args["amount"])
```

The user comes from the login session. The limit comes from the database. A person sees **the exact order and the exact amount**, not a summary by the model. A sentence in the system prompt would be no replacement for any of this.

**Not covered:** the customer who really owns the order and lies about the broken cup. That is a question for the shop's rules, with a limit per customer and a log.

Lessons: [LLM application security](07-ai-security/01_llm_application_security.ipynb), [Access control](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

**Q43 (medium). A vendor promises: "Our filter blocks 99 % of all prompt injections." Is that enough for an assistant that reads your mail and may send mail?**

<details><summary>Answer</summary>

No. An attacker doesn't try once. If each attempt has an independent chance of 1 %, then the chance that at least one of 500 gets through is 1 − 0.99⁵⁰⁰ = **99.3 %**. And real attackers do better than chance: they adapt their text to the filter. A study of October 2025 broke twelve published defences this way, most of them in more than 90 % of the cases.

A filter is useful against noise. I don't build on it. I look at the combination instead: this assistant reads **foreign text**, sees **private data**, and has **a way out**. One of the three has to go, or a person confirms. For example, it may write drafts, and a person presses "send".

**Not covered:** people who confirm fifty times a day stop reading. So the confirmation is only for the few actions with consequences, and it shows the address and the content.

Lesson: [LLM application security](07-ai-security/01_llm_application_security.ipynb)
</details>

**Q44 (hard). Four models: a plant recogniser inside a phone app, a clinic's model for a rare disease, a paid price-forecast API, and a spam filter that learns from its users. Which attack worries you most in each case, and what do you do?**

<details><summary>Answer</summary>

- **Phone app: evasion.** Everybody has the model file, so small changes that fool it can be calculated at leisure. A wrong plant name does little harm, so I accept it. But nobody may decide from it whether a mushroom can be eaten.
- **Clinic: membership inference.** "This person was in the training data" is already a diagnosis. Stop overfitting, give out no probabilities, and consider differential privacy.
- **Paid API: extraction.** In our lesson 400 answers were enough for a copy that agreed in 96 % of the cases. Limits per account and logs make it more expensive.
- **Spam filter: poisoning.** Strangers write the training data. In our lesson 30 marked pictures of 1,078 planted a trigger, and the normal test accuracy didn't fall. So: no automatic training, a trusted data set, the source of every example.

**Not covered:** limits per account don't stop somebody with ten accounts. And a test finds only the triggers that you already know.

Lesson: [Attacks on ML models](07-ai-security/02_attacks_on_ml_models.ipynb)
</details>

---

## Scenarios

There is no perfect answer here. Say what you would do **first**, what you need to know, and what you leave for later.

**Q45 (medium). Your colleague pushed a cloud key eight months ago, and you find it today. "It's a private repository," says the colleague. "I'll just delete the line." What do you do?**

<details><summary>Answer</summary>

Private means fewer people, not nobody: former colleagues, forks, laptops, backups, every tool with read access. And deleting the line changes nothing, because the Git history keeps it.

1. **Deactivate the key at the provider.** Now. It is the only step that stops somebody. If a service depends on it, I create the new key first, but in minutes, not next week.
2. **Read the provider's log**, for all eight months: actions, addresses, new accounts, new keys, unknown regions. If I find something, or the log doesn't go back far enough, I treat it as an incident.
3. **New access**, if possible without a long-lived key, and with fewer rights.
4. **A secret scan before each commit** and for the whole history, because this key is rarely the only one.
5. Cleaning the history comes last. The key is dead by then.

And no blame. Whoever is punished for reporting will stay silent next time.

**Not covered:** a scanner knows typical forms of keys. It misses a password in an ordinary sentence.

Lessons: [Secure development](03-web-application-security/06_secure_development_and_supply_chain.md), [Cloud and container security](04-systems-and-network-security/05_cloud_and_container_security.md)
</details>

**Q46 (hard). At 2:40 a.m. a file server sends 40 GB to an address that nobody knows. You are on call. What do you do in the first hour?**

<details><summary>Answer</summary>

**Two minutes for the harmless explanation:** is there a new cloud backup, a planned move? Which program sends, under which account, where to? If nobody can explain it, I assume the worse case. It is still running, so it has the highest level.

1. **Take the server off the network, but don't switch it off.** The outflow stops, and the memory with its traces stays.
2. **Phone the incident lead.** No mail and no chat, because somebody may be reading along.
3. **Start a log book:** time, observation, action, person.
4. **Block the account**, end its sessions, and disconnect the backup system.
5. **Save evidence**, the short-lived things first: memory, connections, processes, then logs.
6. **Scope:** what was in the 40 GB? Where else was this account?

If personal data is affected, deadlines may start, in the EU usually 72 hours for the report to the authority (general information, not legal advice). Management decides that, not I alone.

**Not covered:** disconnecting doesn't bring the data back, and a backup doesn't either. For next time: limits and alarms for outgoing traffic.

Lessons: [Incident response](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb), [Logging and monitoring](05-defensive-operations/01_logging_and_monitoring.ipynb)
</details>

**Q47 (hard). Design the login for the portal of a sports club: 3,000 members, among them many parents, and health notes about children. Two volunteers look after it.**

<details><summary>Answer</summary>

With two volunteers, a proven login service or library beats anything of our own. The decisions stay ours:

- **Passkeys first.** Password as the second way: at least 15 characters if it stands alone, at least 8 with a second factor, no rules about special characters, but a blocklist of leaked ones. Trainers who see health notes *must* have a second factor.
- **Storage:** Argon2id.
- **Guessing:** a growing delay per account, limits per address, one answer for every kind of failure.
- **Session:** a new random ID after login, in a `__Host-` cookie. Ask again before health notes are shown or an address is changed.
- **Forgotten password:** a random link, valid once and for 15 minutes, stored only as a hash. It doesn't remove the second factor.
- **Logs** for logins, resets and views of health notes, without passwords.

**Not covered:** a login says *who* somebody is. Whether a parent sees only their own child must be checked at every access. A stolen session passes, too. And the best protection is data that we don't have: does the club need the health notes at all?

Lessons: [Authentication and sessions](03-web-application-security/04_authentication_and_sessions.ipynb), [Password storage](02-cryptography/04_password_storage_and_cracking.ipynb), [Access control](03-web-application-security/05_access_control_ssrf_and_api_security.ipynb)
</details>

**Q48 (easy). A colleague calls: "Twenty minutes ago I typed my password and the code on a page that looked like our mail login. Was that bad?" What do you say and do?**

<details><summary>Answer</summary>

I say: **"Thank you for calling at once."** That sentence decides whether the next person calls, too.

The code doesn't calm me, because a fake page can pass it on within seconds. So I assume that somebody is in the mailbox:

1. **End all sessions** of the account. A new password alone often doesn't end them.
2. **New password**, on the real site, and everywhere else where it was used.
3. **Look for what was left behind:** forwarding rules, new devices, a new second factor, changed recovery address, connected apps.
4. **Read the log** since the click: what was opened, what was sent in the colleague's name? Were bank details mentioned?
5. **Who else got the mail?** Search for it, remove it, warn people by another channel.

Lasting repair: passkeys for mail. They simply don't work on a wrong address.

**Not covered:** passkeys don't stop a mail that asks for a payment. For that there is the call-back on a known number. And training makes reports faster, but it never brings the clicks to zero.

Lessons: [Personal security hygiene](01-foundations/03_personal_security_hygiene.ipynb), [Incident response](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb)
</details>

**Q49 (medium). A firm with twelve people gives you one day and 500 euros. What do you do, and what do you openly leave out?**

<details><summary>Answer</summary>

I choose what stops the *usual* attacks, not the interesting ones:

1. **One hour: a list.** Devices, accounts, services, and who has administrator rights. Remove what nobody uses, above all accounts of people who have left.
2. **Two hours: mailboxes.** Passkey or second factor for all, because whoever has the mailbox can reset everything else. For the two administrators I buy security keys, two each.
3. **One hour: automatic updates**, for computers, phones, and the router. What gets no updates any more goes on the shopping list.
4. **Two hours: a backup** on an external disk that is unplugged afterwards, and one *real* restore.
5. **Half an hour: one rule for money.** New bank details are confirmed by phone, on the number we already know.
6. **The rest:** one page on paper with "what to do and whom to call".

**Not covered**, and I say it: no monitoring at night, no test of the website, no protection against a patient attacker. That belongs in writing, with a date for the next step.

Lessons: [Security mindset](01-foundations/01_security_mindset_and_threat_landscape.md), [Personal security hygiene](01-foundations/03_personal_security_hygiene.ipynb), [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md)
</details>

**Q50 (hard). Friday, 5 p.m. A hole in your shop software is being exploited worldwide. A patch exists, but the last one broke the payment for two hours. What do you do?**

<details><summary>Answer</summary>

Three questions, ten minutes: do we have the affected version? Can the function be reached from outside? Is it on the KEV list, or do we see attempts in our own log?

If all three are "yes", waiting until Monday is a decision *for* the attacker. My plan:

1. **At once: reduce the exposure.** Switch off the affected function, or block it at the firewall. Selling without product reviews is better than not selling.
2. **Test the patch** on a copy, above all the payment.
3. **Install it tonight**, with a fresh backup and a way back that I have tried. Somebody watches for two hours.
4. **Look back:** were we attacked before the patch? The patch closes the door, but it doesn't throw anybody out.

If it really can't be done tonight, it becomes an **exception**: with an owner, a replacement measure and an end date.

**Not covered:** a rule in the firewall knows the attacks of yesterday. A small change can get past it, so it buys time and nothing more.

Lesson: [Vulnerability management](05-defensive-operations/04_vulnerability_management.ipynb)
</details>

**Q51 (medium). A stranger writes: "I found a serious hole in your website. How much do you pay?" Your boss wants to call a lawyer. What do you suggest?**

<details><summary>Answer</summary>

First a friendly answer, today: thank you, please send us the place and the steps, here is a safe way. We have no rewards, but we are glad to thank you by name. That is honest, and most people who write such mails want exactly this: to be heard.

Then the work: repeat it on a test system, look into the logs for others who used it, repair it, write a test, tell the finder.

The lawyer comes in when the tone changes: "pay by tomorrow, or I publish the data". That is **extortion**, not a report. Then management, a lawyer and the police decide, and we save every message. A threat against an honest finder, however, has one result: the next one doesn't write to us, but to the public.

For the future: a `security.txt` with a contact, and one page of rules about what is allowed.

**Not covered:** `security.txt` is no permission to test, and it finds no holes. It only makes sure that a warning arrives.

Lessons: [Rules of engagement](06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md), [Vulnerability management](05-defensive-operations/04_vulnerability_management.ipynb)
</details>

**Q52 (medium). You inherit a Linux server. The predecessor is gone, nothing is written down, and customers use it every day. How do you begin?**

<details><summary>Answer</summary>

**Look first, change later.** And before anything else: a backup that I have restored once on another machine.

Then an inventory, all of it only reading:

- open doors, seen from inside (`ss -tulnp`) and from outside, with permission;
- accounts, SSH keys, members of `sudo` and `docker`;
- timed jobs, services, programs with the SUID bit;
- system version, missing updates, end of support;
- where the secrets are, and who else knows them.

Then in small steps, one at a time, with a second SSH session open so that I don't lock myself out. First the predecessor's access and all shared passwords. Next, services that nobody needs and doors that needn't be open. Then updates.

In the end there is a script that builds the server anew. Only then do I really know what is on it.

**Not covered:** if somebody broke in long ago, a list made *on this machine* may lie. If I find serious signs, I stop tidying up and treat it as an incident.

Lessons: [Linux security basics](01-foundations/04_linux_security_basics.ipynb), [Privilege escalation and hardening](04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb), [Reconnaissance](06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb)
</details>

**Q53 (hard). Ransomware. The boss: "Every hour costs us 5,000 euros. Restore everything now, or we pay." What do you answer?**

<details><summary>Answer</summary>

"I want the same thing, as fast as possible. If we restore now and the attackers still have an account, they encrypt everything a second time tonight. Give me until noon for one question: **how did they get in?**"

What happens until then, at the same time:

- affected machines off the network, backups disconnected and checked;
- close the way in, change passwords and keys, begin with the administrators;
- prepare fresh systems, while others are still searching;
- **the order of the restore:** what do we need to earn money again? Perhaps 4 GB of orders, not 2 TB of archive.

About paying: nobody guarantees that the key works or that the copies are deleted. It can even be illegal. Management decides this with a lawyer and the police.

**Not covered:** a fast restore doesn't answer whether data was stolen. That question stays, with its deadlines for reporting. And I give the boss a time for the next message, because silence is what makes people nervous.

Lessons: [Malware and ransomware](04-systems-and-network-security/04_malware_and_ransomware.md), [Incident response](05-defensive-operations/03_incident_response_and_forensics_basics.ipynb)
</details>

---

## Something looks wrong: what first?

Many scenarios above have the same skeleton. This tree gives the first moves, not the complete answer:

```mermaid
flowchart TD
    A["Something<br/>looks wrong"] --> B{"Can it still<br/>do damage?"}
    B -->|"yes, or<br/>we don't know"| C["Stop it: revoke the key,<br/>end the sessions, take the<br/>machine off the network"]
    B -->|"no"| D["Write down time and facts,<br/>save the logs"]
    C --> D
    D --> E{"Did somebody<br/>use the hole?"}
    E -->|"yes, or<br/>we don't know"| F["Incident: find out how far<br/>it goes, remove everything,<br/>then restore"]
    E -->|"no"| G["Repair it, with a test<br/>that keeps it repaired"]
    F --> G
    G --> H["Review without blame:<br/>what would have<br/>noticed it earlier?"]
```

*Reading the diagram:* "we don't know" always counts as "yes". Stopping comes before searching, and repairing comes after you know how far it goes.

---

## What does the measure not cover?

The most useful table for the night before an interview. Cover the right-hand columns, and say the gap aloud for each measure.

| Measure | Helps against | Doesn't cover | Lesson |
|---|---|---|---|
| **Passkey** | stolen passwords, fake login pages | stolen sessions, a weak way back in | [01/03](01-foundations/03_personal_security_hygiene.ipynb) |
| **Firewall** | doors that nobody should reach | attacks through the door that must be open | [01/05](01-foundations/05_network_security_basics.md) |
| **VPN** | listeners on the way, open admin pages | an infected device that is inside | [01/05](01-foundations/05_network_security_basics.md) |
| **Argon2id** | guessing after the table was stolen | very common passwords, leaked pairs tried at the login | [02/04](02-cryptography/04_password_storage_and_cracking.ipynb) |
| **Encrypted database fields** | a stolen database file or backup | an attacker who controls the application with its key | [02/02](02-cryptography/02_symmetric_encryption.ipynb) |
| **TLS certificate** | listening and changing on the way | a dishonest owner, a look-alike name | [02/03](02-cryptography/03_public_key_crypto_and_pki.ipynb) |
| **SQL parameters** | data that becomes a command | a missing owner check | [03/02](03-web-application-security/02_injection.ipynb) |
| **CSP** | many injected scripts | the hole itself; `'unsafe-inline'` switches the protection off | [03/03](03-web-application-security/03_xss_and_csrf.ipynb) |
| **CSRF token** | requests started by foreign pages | XSS on your own page | [03/03](03-web-application-security/03_xss_and_csrf.ipynb) |
| **Scanner in the pipeline** | known patterns and known holes | wrong permissions, wrong design | [03/06](03-web-application-security/06_secure_development_and_supply_chain.md) |
| **Lock file with hashes** | a file that was swapped | a version that was hostile when you locked it | [03/06](03-web-application-security/06_secure_development_and_supply_chain.md) |
| **Stack canary** | overwriting the return address | heap, use-after-free, neighbours in the same `struct` | [04/01](04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md) |
| **Container** | a program that sees too much | holes in the shared kernel, the Docker socket | [04/05](04-systems-and-network-security/05_cloud_and_container_security.md) |
| **Offline backup** | encryption and deletion | publication of copied data | [04/04](04-systems-and-network-security/04_malware_and_ransomware.md) |
| **Detection rule** | the attacks it was measured on | new kinds, and a log source that has gone silent | [05/02](05-defensive-operations/02_detection_engineering.ipynb) |
| **Patch** | the next attempt | somebody who is already inside | [05/04](05-defensive-operations/04_vulnerability_management.ipynb) |
| **Penetration test** | mistakes inside the scope | everything outside the scope, and next month's changes | [06/01](06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md) |
| **Prompt-injection filter** | clumsy attempts | attackers who adapt | [07/01](07-ai-security/01_llm_application_security.ipynb) |

---

## Numbers to know

Dated numbers get old. Say the year with them. The lessons name the sources.

| Quantity | Value | Good for |
|---|---|---|
| Password length (NIST SP 800-63B-4, 2025) | at least 15 characters alone, at least 8 with a second factor | arguing against "one capital letter and one digit" |
| Argon2id minimum (OWASP, December 2026) | 19 MiB, 2 passes, 1 thread | password storage |
| Longest lifetime of a web certificate | 200 days since 15 March 2026, 100 from 2027, 47 from 2029 | why renewal must be automatic |
| RSA and elliptic curves (NIST, October 2026) | deprecated after 2030, disallowed after 2035 | planning the change to post-quantum methods |
| Hostile `litellm` versions (2026) | available for 2 h 32 min, more than 119,000 downloads | why three days of patience help |
| KEV list (23 December 2026) | 1,867 entries, about 0.5 % of all CVEs | why the list is worth more than a high score |
| EPSS | a probability for the next **30 days** | not a severity |
| Report to the authority (GDPR, Article 33) | 72 hours after becoming aware, with exceptions | why the clock belongs in the incident plan |
| Disclosure deadlines (December 2026) | CERT/CC 45 days, Project Zero 90 days (60 from February 2027) | talking about fair deadlines |
| 100 flaws, each with 5 % probability | 99.4 % that at least one is used | why "only 5 %" isn't a comfort |

---

## Phrases that help and phrases that hurt

| Instead of … | say … | Because |
|---|---|---|
| "That's secure." | "It stops X. It doesn't stop Y, and for that we have Z." | nothing is secure against everything |
| "We encrypt everything." | "The disk is encrypted against theft. A running server still shows the data to the app." | encryption without "against whom?" says nothing |
| "The user was stupid." | "The page was convincing. Which measure works even if somebody clicks?" | people who are blamed stop reporting |
| "Nobody will find that." | "Assume that the attacker knows how it works. What still protects us?" | hiding isn't a lock |
| "The scanner is green." | "The scanner sees known patterns. We test permissions with two users." | a tool doesn't know your rules |
| "CVSS 9.8, drop everything!" | "Do we use it, can it be reached, is it being exploited?" | severity isn't risk |
| "I'd hack back." | "I save evidence, stop the damage and call for help." | the other option is usually illegal and often hits the wrong people |
| "I tried it on their website." | "I tried it in my lab, and I can show you the notes." | testing without permission ends the interview |
| *(a bluff)* | "I haven't done that myself. I know the principle, and I would check …" | in this job, people must be able to rely on your word |

---

## Practice plan

Four rounds of about 45 minutes. Speak aloud, and if possible, let somebody else read the questions to you.

| Round | Questions | Rule | You are done when |
|---|---|---|---|
| 1 | all *easy* ones: Q1–Q3, Q5, Q7, Q10, Q13, Q14, Q19, Q28, Q35, Q39, Q48 | one minute each | you name one gap in each answer without being asked |
| 2 | the ones with code or settings: Q8, Q15, Q16, Q18, Q22, Q23, Q26, Q27, Q42 | find the mistake *before* you scroll, then write the repair | your repair has a test that fails for the old version |
| 3 | six *medium* ones, one per section | two minutes each; the partner always asks "and what does that not cover?" | you don't run out of answers at the second "and then?" |
| 4 | two scenarios: Q46 or Q53, and Q47 | 15 minutes each; after five minutes the partner changes one fact ("the log only goes back three days") | you change the plan, not only the words |

**Scoring.** One point each for: the risk in one sentence, a measure that fits, the gap, the next step. **Three of four** is a good answer. Write down the questions with fewer points, read the lesson, and repeat them after a week.

Interviewers often ask what you have *done*. The [practice roadmap](practice-roadmap.md) gives you things to talk about: labs, write-ups, and a report that you wrote yourself.
