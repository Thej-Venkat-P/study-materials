# TLS and HTTPS — how a connection becomes private and trustworthy

**02 · Core CS › Networking · Lesson 06** · ~100 min · Level: Core · Prerequisites: [lesson 03 — TCP and UDP](03_tcp_and_udp.md), [lesson 04 — DNS](04_dns.md), [lesson 05 — HTTP](05_http.md) · updated: 2026-11-20

## What you'll learn

- Name the three promises of **TLS**: **confidentiality**, **integrity** and **authentication**, and say which tool provides each.
- Explain **symmetric** versus **asymmetric** cryptography, and why TLS uses both.
- Explain how two strangers agree on a secret key in public (**Diffie-Hellman**), and what **forward secrecy** means.
- Walk through the **TLS 1.3 handshake** and say what is exchanged in each message.
- Explain **certificates**, **certificate authorities (CAs)** and the **chain of trust**, and diagnose the usual certificate errors.
- Explain **HSTS**, **mutual TLS (mTLS)**, and what TLS does **not** hide.

## Big picture

Everything in lessons 01 to 05 travels in the clear. Anyone on the path (a café Wi-Fi owner, an ISP, a compromised router) can **read** the bytes, **change** them, or **pretend to be the server**. **TLS** (Transport Layer Security) wraps a TCP connection ([lesson 03](03_tcp_and_udp.md)) so that none of those attacks works. **HTTPS** is simply HTTP ([lesson 05](05_http.md)) carried inside TLS, on port 443 by default. The same TLS protects email servers, databases, gRPC and message brokers.

An analogy: sending a valuable parcel through a dodgy postal system. First you need to be sure the **address really belongs to the person you mean** (authentication: an official ID checked by a trusted notary). Then you and the recipient agree on a **lock** whose key only the two of you hold (key agreement), and you put every parcel in a **tamper-evident box** that only that key opens (encryption plus integrity).

| Promise | Meaning | Provided by |
|---|---|---|
| **Confidentiality** | eavesdroppers see only random-looking bytes | symmetric encryption with a session key |
| **Integrity** | any change in transit is detected | authentication tag on every record (AEAD) |
| **Authentication** | you are talking to the real `example.com` | the server's certificate and a signature |

Versions: **TLS 1.3** is **RFC 8446** (2018) and the version you should expect today (as of November 2026, the large majority of HTTPS traffic uses it); **TLS 1.2** is RFC 5246 (2008) and is still common; SSL 2.0/3.0 and TLS 1.0/1.1 are obsolete and disabled in modern browsers. People still say "SSL certificate", but it is TLS that runs.

## 1. Symmetric and asymmetric cryptography, in five minutes

You do not need the mathematics to use TLS, but you do need the vocabulary.

**Symmetric encryption** uses **one shared secret key** to both lock and unlock. Examples: **AES** and **ChaCha20**. It is **fast** (hardware instructions exist for AES) and good for bulk data. The problem: how do two parties who have never met get the same key without anyone listening in?

**Asymmetric (public-key) cryptography** uses a **key pair**: a **public key** you can hand to anyone and a **private key** you never share. Two jobs matter:

- **Signatures.** The private key signs a message; anyone with the public key can verify that the signature is genuine and that the message is unchanged. (RSA and ECDSA signatures are the common ones; Ed25519 is a modern choice.) This proves *who* produced something.
- **Key agreement.** Two parties exchange public values and each computes the **same secret** that an observer cannot compute. This is **Diffie-Hellman**. In TLS 1.3 it is always the **elliptic-curve** version (ECDHE; the final E means *ephemeral*, a fresh key pair per connection).

Asymmetric operations are far slower than symmetric ones, so TLS uses each where it is strongest:

| | Symmetric (AES, ChaCha20) | Asymmetric (RSA, ECDSA, ECDH) |
|---|---|---|
| Keys | one shared secret | public and private pair |
| Speed | very fast | slow, used sparingly |
| Used in TLS for | encrypting every byte of the session | signing the handshake; agreeing on the key |

A third tool is the **hash function** (SHA-256, SHA-384): a one-way fingerprint of data. It appears in signatures, in key derivation and in **message authentication codes**. Modern TLS uses **AEAD** ciphers (authenticated encryption with associated data: AES-GCM and ChaCha20-Poly1305) which encrypt and attach a tag in one step, so tampering is detected.

**A toy Diffie-Hellman** with tiny numbers (real ones are hundreds of digits, or points on a curve). Public: modulus `p = 23`, base `g = 5`. Alice picks a private number `a = 6`, Bob picks `b = 15`.

| Step | Alice | Bob |
|---|---|---|
| private | `a = 6` | `b = 15` |
| sends (public) | `A = 5^6 mod 23 = 8` | `B = 5^15 mod 23 = 19` |
| computes | `B^a mod 23 = 19^6 mod 23 = 2` | `A^b mod 23 = 8^15 mod 23 = 2` |

Both arrive at **2**, yet an eavesdropper who saw only `p`, `g`, `8` and `19` would have to solve the **discrete logarithm problem** to find the secret, which is infeasible at real sizes. (The numbers above are exact; you can check them with Python's `pow(5, 6, 23)`.)

**What just happened:** TLS never sends the session key; it lets both sides *compute* it. Asymmetric maths is used once per connection to agree on a key and to prove identity; symmetric encryption does all the heavy lifting afterwards.

## 2. Why agreement alone is not enough: man in the middle

Diffie-Hellman defeats a passive eavesdropper, but an **active** attacker can sit in the middle, run one exchange with Alice and another with Bob, and relay (and read) everything. Neither side can tell, because the key agreement did not say **who** is at the other end.

```mermaid
sequenceDiagram
    participant C as Client
    participant M as Attacker in the middle
    participant S as Real server
    C->>M: key share (thinks M is the server)
    M->>S: its own key share
    S->>M: key share
    M->>C: key share
    Note over C,S: two keys, M can decrypt, read and re-encrypt everything
```

*Reading the diagram:* the client's secret is shared with the attacker, not with the server. The cure is **authentication**: the server must **sign** the handshake with a private key that matches a public key the client has reason to trust. That is what **certificates** are for.

## 3. Certificates and the chain of trust

A **certificate** (format: **X.509**, RFC 5280) is a signed statement: "the public key `K` belongs to the names `example.com` and `www.example.com`, valid from date A to date B". Important fields:

| Field | Meaning |
|---|---|
| **Subject Alternative Names (SAN)** | the DNS names (or IPs) the certificate is valid for; browsers check the host you typed against this list (the old "Common Name" is ignored) |
| **Public key** | the server's key, for verifying the handshake signature |
| **Validity period** | `Not Before` and `Not After`; outside it the certificate is rejected |
| **Issuer and signature** | the CA that vouches for it, and its signature over the certificate |
| **Key usage / basic constraints** | what the key may do, and whether it may itself sign other certificates (a CA) |

But why believe the signature? Because of a **chain of trust**:

```mermaid
flowchart TD
    R["Root CA certificate<br/>self-signed, pre-installed in the OS or browser trust store"]
    I["Intermediate CA certificate<br/>signed by the root"]
    L["Leaf certificate for example.com<br/>signed by the intermediate"]
    R -->|"signs"| I
    I -->|"signs"| L
    S["Server sends leaf plus intermediate"] --> L
    C["Client checks: signatures, dates, name, trusted root"] --> R
```

*Reading the diagram:* the server sends its **leaf** and the **intermediate(s)**. The client follows the signatures upward until it reaches a **root** it already has in its **trust store** (a list of a few hundred roots shipped with the operating system or browser). Roots are kept offline and rarely used; intermediates do the day-to-day signing, so a leak can be contained.

The client's checks, all of which must pass: every signature in the chain verifies; every certificate is within its dates; the chain ends at a trusted root; the **hostname matches a SAN**; the certificate has not been **revoked**; and (in browsers) it appears in **Certificate Transparency** logs (public, append-only lists of every certificate issued, RFC 6962 and its successor RFC 9162, so that a rogue certificate for your domain can be noticed).

**Getting a certificate.** A CA must verify you control the name. In the **ACME** protocol (RFC 8555) used by Let's Encrypt and other free or commercial CAs, you prove control by placing a token at a well-known URL on your site, or in a DNS TXT record ([lesson 04](04_dns.md)); software such as `certbot` automates this and renewal. Certificate lifetimes are shrinking: under CA/Browser Forum ballot SC-081 the maximum for public TLS certificates falls in steps: 200 days from 15 March 2026, 100 days from 15 March 2027 and 47 days from 15 March 2029, so **automatic renewal is not optional**: expired certificates are among the commonest causes of outages.

**Revocation** (cancelling a certificate before its end date) has always been weak: lists (CRLs) are large, and online checks (OCSP) add latency and privacy leaks; short lifetimes are now the main protection. **Self-signed** certificates (no CA) are fine in a lab or for internal mTLS where you distribute the trust yourself, and an error in a browser.

Typical certificate errors and their usual cause:

| Browser or client message | Usual cause |
|---|---|
| certificate **expired** | renewal failed or was forgotten |
| name **mismatch** (`ERR_CERT_COMMON_NAME_INVALID`) | the certificate lacks the hostname used, or you connected by IP |
| **untrusted issuer** or unable to get local issuer certificate | self-signed, a private CA not in the trust store, or the server **forgot to send the intermediate** |
| **clock** errors | the client's date is wrong, so valid certificates look expired or not-yet-valid |

**What just happened:** trust in TLS is **delegated**. You trust a short list of roots; they vouch for intermediates; those vouch for each website. The browser never "trusts" `example.com` directly: it trusts a chain.

## 4. The TLS 1.3 handshake

The **handshake** is the negotiation at the start of the connection: agree on parameters, agree on keys, authenticate the server (and optionally the client). TLS 1.3 needs **one round trip** after the TCP handshake ([lesson 03](03_tcp_and_udp.md)); TLS 1.2 needed two.

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Server
    C->>S: ClientHello: versions, cipher suites, key share, SNI, ALPN
    S->>C: ServerHello: chosen suite, key share
    Note over C,S: both compute handshake keys, everything below is encrypted
    S->>C: EncryptedExtensions
    S->>C: Certificate chain
    S->>C: CertificateVerify, a signature over the transcript
    S->>C: Finished
    C->>S: Finished
    Note over C,S: application keys derived, HTTP request can follow
    C->>S: GET /index.html, encrypted
    S->>C: 200 OK, encrypted
```

*Reading the diagram:* step by step:

1. **ClientHello.** The client lists the TLS versions and **cipher suites** it supports (in 1.3 there are only five, such as `TLS_AES_128_GCM_SHA256`, `TLS_AES_256_GCM_SHA384`, `TLS_CHACHA20_POLY1305_SHA256`: each names the AEAD cipher and the hash). It **guesses** a key-agreement group (typically X25519) and sends its public **key share** straight away; this guess is what saves a round trip. It also sends the **SNI** (Server Name Indication, the hostname wanted, so one IP address can host many certificates) and **ALPN** (the application protocols it speaks, such as `h2` and `http/1.1`, [lesson 05](05_http.md)).
2. **ServerHello.** The server picks a suite and returns its own key share. Now **both sides can compute the same shared secret**, derive keys from it with a key-derivation function (HKDF), and **everything after this message is encrypted**, including the certificate. (In TLS 1.2 the certificate was visible to observers.)
3. **EncryptedExtensions, Certificate, CertificateVerify.** The server sends its chain, then a **signature** over a hash of the whole handshake so far, made with the private key matching the certificate. This is the step that defeats the man in the middle: only the owner of the private key can produce it.
4. **Finished (both directions).** Each side sends a MAC over the full transcript, proving that nobody altered the handshake (for example by removing the strongest cipher from the offer: a **downgrade attack**). Then **application traffic keys** are derived and HTTP flows.

**Forward secrecy.** The key exchange uses fresh ephemeral values per connection and the private certificate key only **signs**; it never encrypts the session key. So if the server's private key is stolen next year, **past recorded traffic cannot be decrypted**. TLS 1.3 makes this mandatory (it removed the older RSA key transport that lacked it).

**Session resumption and 0-RTT.** After a handshake the server can hand the client a **session ticket**. On a later connection the client presents it and skips the certificate exchange (**resumption**). TLS 1.3 also allows **0-RTT early data**: the client sends the first request along with its ClientHello. The cost: early data can be **replayed** by an attacker, so it should be used only for idempotent requests (lesson 05, section 2).

**Cost summary.** A fresh HTTPS connection over TCP costs one RTT for TCP, one for TLS 1.3 (two for TLS 1.2), then the request. **HTTP/3 over QUIC** (RFC 9000) merges the transport and TLS handshakes (QUIC embeds TLS 1.3), so a first connection takes one RTT in total, and a resumed one can send data in the first flight.

**An example of what a client sees.** The command `openssl s_client -connect example.com:443 -servername example.com` prints, abridged and annotated (this is an **illustrative example**, not captured from a real server; real output is longer):

```
Certificate chain
 0 s:CN = example.com                      <- leaf: the subject name
   i:C = US, O = Example CA, CN = Example Intermediate 1   <- issued by this intermediate
 1 s:C = US, O = Example CA, CN = Example Intermediate 1
   i:C = US, O = Example CA, CN = Example Root             <- issued by the root
---
New, TLSv1.3, Cipher is TLS_AES_256_GCM_SHA384            <- negotiated version and AEAD suite
Server Temp Key: X25519, 253 bits                          <- the ephemeral key exchange
Verification: OK                                           <- chain, dates and signatures verified
```

In Python the standard `ssl` module does the same work: `ssl.create_default_context()` loads the system trust store and turns on both chain verification and hostname checking; the sockets lab ([lesson 08](08_socket_programming_lab.ipynb)) runs a TLS connection against a local server so you can see the negotiated version and cipher.

**What just happened:** the handshake is a compact sequence: offer and guess a key (1), answer with a key (2), prove identity with a certificate and signature (3), confirm nobody tampered (4). From then on, symmetric encryption protects each record.

## 5. HTTPS in practice: HSTS, redirects and mixed content

Typing `example.com` into a browser starts with plain **HTTP** on port 80 unless the browser knows better. The server answers `301` to the `https://` URL. That first request is unprotected: an attacker on the path can intercept it and **strip** the redirect (an **SSL-stripping** attack).

**HSTS** (HTTP Strict Transport Security, **RFC 6797**) closes the hole. The server sends, over HTTPS:

```
Strict-Transport-Security: max-age=31536000; includeSubDomains; preload
```

The browser remembers for `max-age` seconds (here one year) that this host is **HTTPS-only**: it rewrites `http://` to `https://` itself before sending anything and **refuses to let the user click through** certificate errors. `includeSubDomains` extends the rule to subdomains. The first visit is still exposed, so browsers ship a **preload list** of domains that are HTTPS-only from the start; adding `preload` and submitting the domain is a commitment that is hard to undo.

Other practical points:

- **Mixed content.** A page served over HTTPS that loads a script or image over plain HTTP undermines the page; browsers block or warn on it.
- **Where TLS ends.** Often a load balancer or CDN **terminates TLS** and talks plain HTTP (or re-encrypted TLS) to your servers inside the data centre ([lesson 10](10_networking_in_the_cloud.md)). Know which hop is encrypted.
- **Secure cookies** (`Secure` attribute, [lesson 05](05_http.md)) are only sent over HTTPS.
- **Performance.** On modern hardware the CPU cost is small; the real cost is the extra round trips, which resumption, TLS 1.3, HTTP/2 connection reuse and HTTP/3 reduce.

## 6. Mutual TLS (mTLS) and service-to-service security

In ordinary TLS only the **server** proves its identity; the client is anonymous at this layer (it logs in later with a password or token). In **mutual TLS** the server also sends a **CertificateRequest**, and the **client presents its own certificate** and signs the handshake with its private key. Both sides are now authenticated by cryptography.

```mermaid
sequenceDiagram
    participant C as Client with certificate
    participant S as Server
    C->>S: ClientHello
    S->>C: ServerHello, Certificate, CertificateRequest, Finished
    C->>S: Certificate, CertificateVerify, Finished
    Note over C,S: server knows exactly which client it is talking to
```

*Reading the diagram:* compared with the normal handshake, the server asks for a certificate and the client answers with its own chain and a signature. The server then trusts only clients whose certificate was issued by a CA that **it** chose (often a private, internal CA).

Where mTLS is used: **service-to-service** traffic inside a microservice system (a **service mesh**, [lesson 10](10_networking_in_the_cloud.md), issues short-lived certificates to every workload automatically); **zero-trust** networks, where "being inside the office network" proves nothing; device identity for IoT; and some partner APIs. The price is **certificate management**: issuing, distributing and renewing thousands of client certificates, which is why it is usually automated by a mesh or a platform.

## 7. What TLS does and does not protect

| TLS hides or guarantees | TLS does **not** hide |
|---|---|
| the HTTP request line, headers, cookies and body | the **IP address** you connect to |
| the response | the **hostname** in the SNI (until it is encrypted by the Encrypted Client Hello extension, which is still being rolled out) and, usually, your **DNS queries** ([lesson 04](04_dns.md)) unless you use DNS over HTTPS or TLS |
| that the data was not altered | the **size and timing** of messages: traffic analysis can reveal a lot |
| that the server holds the private key for the certificate | whether the **server itself is honest**: a valid certificate says "this is example.com", not "example.com is safe" |

Another limit: TLS protects data **in transit between two endpoints**. It says nothing about the data at rest, about a bug in the application, or about a **phishing** site that has a perfectly valid certificate for its own look-alike name.

## Visualize it

The costs of starting an HTTPS connection, as a timeline of round trips (RTT = one round trip, [lesson 01](01_networking_fundamentals.md)) to the first byte of response, with **no** DNS cost counted:

```mermaid
flowchart LR
    subgraph A["HTTPS over TCP with TLS 1.2"]
        A1["TCP: 1 RTT"] --> A2["TLS 1.2: 2 RTT"] --> A3["request: 1 RTT"]
    end
    subgraph B["HTTPS over TCP with TLS 1.3"]
        B1["TCP: 1 RTT"] --> B2["TLS 1.3: 1 RTT"] --> B3["request: 1 RTT"]
    end
    subgraph C["HTTP/3 over QUIC, first visit"]
        C1["QUIC plus TLS 1.3: 1 RTT"] --> C3["request: 1 RTT"]
    end
    subgraph D["TLS 1.3 resumed with 0-RTT early data"]
        D1["TCP: 1 RTT"] --> D3["request sent with the hello: 1 RTT"]
    end
```

*Reading the diagram:* time to first byte is `4 RTT` for TLS 1.2, `3 RTT` for TLS 1.3, `2 RTT` for a first HTTP/3 connection. With a 100 ms RTT to a distant server that is 400 ms versus 300 ms versus 200 ms before any content arrives. This is why the modern stack puts so much effort into removing round trips: TLS 1.3, connection reuse in HTTP/2, QUIC, and **moving servers closer to users** with CDNs ([lesson 10](10_networking_in_the_cloud.md)).

## Common mistakes

- **Disabling certificate verification to "fix" an error** (`verify=False`, `curl -k`, `NODE_TLS_REJECT_UNAUTHORIZED=0`). It removes the *authentication* promise, so the connection is encrypted to whoever answers, including an attacker. Fix the cause (expired certificate, missing intermediate, missing private CA in the trust store) instead.
- **Confusing encryption with trust.** An encrypted connection to a phishing site is still encrypted. The padlock means "private channel to the holder of a certificate for this name", nothing more.
- **Forgetting the intermediate certificate.** Browsers may cache and fetch missing intermediates, but scripts and other clients fail with "unable to get local issuer certificate". Serve the full chain.
- **Letting certificates expire.** Automate issuance and renewal, monitor expiry dates, and alert well before the date.
- **Certificate and hostname mismatch.** Connecting by IP address, or through an alias not listed in the SAN, fails verification. Use names that the certificate covers (or add them).
- **Using HSTS `preload` or a very long `max-age` before every subdomain really supports HTTPS.** It is hard to undo and can lock users out of an HTTP-only subdomain.
- **Assuming TLS ends at your application.** A CDN or load balancer may terminate it. Traffic behind it may be plain, so the "internal" network still needs protection (or re-encryption, or mTLS).
- **Using old protocol versions or weak suites for compatibility.** Allow TLS 1.2 and 1.3 only, and prefer the defaults of a current library over hand-written cipher lists.
- **Committing private keys to a repository** or baking them into container images. A leaked private key lets anyone impersonate the server; rotate and revoke immediately, and keep keys in a secrets manager.
- **Treating 0-RTT as free.** Early data can be replayed; accept it only for idempotent requests.

## Interview corner

**Q1. What problems does TLS solve, and how?**

<details><summary>Answer</summary>

Three: **confidentiality** (symmetric encryption of the traffic with a session key), **integrity** (an authentication tag on each record so tampering is detected) and **authentication** (the server proves its identity with a certificate and a signature over the handshake; optionally the client does too in mTLS). Asymmetric cryptography is used only to agree on the key and to sign; symmetric cryptography protects the data.
</details>

**Q2. Explain how an HTTPS connection is set up, from the TCP handshake on.**

<details><summary>Answer</summary>

After TCP, the client sends a ClientHello with supported versions and cipher suites, a key share, the hostname (SNI) and ALPN protocols. The server answers with a ServerHello and its key share; both derive the shared secret, and everything after is encrypted. The server sends its certificate chain and a signature over the handshake transcript, then Finished; the client verifies the chain, name and signature, sends Finished, and both switch to application keys. TLS 1.3 needs one round trip for this, TLS 1.2 needed two.
</details>

**Q3. Symmetric versus asymmetric encryption: why does TLS use both?**

<details><summary>Answer</summary>

Symmetric ciphers (AES, ChaCha20) are fast but need a shared secret; asymmetric ones (RSA, ECDSA, Diffie-Hellman) solve the problem of agreeing on or proving things in public but are slow. TLS uses asymmetric operations once per connection (key agreement and signatures) and symmetric encryption for all the data.
</details>

**Q4. What is a certificate authority, and what is the chain of trust?**

<details><summary>Answer</summary>

A CA is an organisation trusted to verify that a requester controls a domain and to sign a certificate binding the name to a public key. Browsers and operating systems ship a **trust store** of root CA certificates. A server sends its leaf certificate and intermediates; the client verifies each signature up to a root in its trust store, and checks dates, hostname (SAN) and revocation or transparency requirements. If any link fails, the connection is rejected.
</details>

**Q5. What is forward secrecy, and does TLS 1.3 provide it?**

<details><summary>Answer</summary>

Forward secrecy means that compromising a long-term key later does not let an attacker decrypt past sessions. It comes from using **ephemeral** Diffie-Hellman keys for each connection, with the certificate's private key used only to sign. TLS 1.3 requires ephemeral key exchange, so every connection has it; TLS 1.2 had it only with ECDHE or DHE suites, not with static RSA key exchange.
</details>

**Q6. What is HSTS and what attack does it prevent?**

<details><summary>Answer</summary>

The `Strict-Transport-Security` header (RFC 6797) tells the browser to use only HTTPS for a host for `max-age` seconds, rewriting `http://` links internally and refusing certificate-error click-through. It prevents SSL stripping and downgrade attacks on the first plain-HTTP request of later visits; preloading covers even the first visit.
</details>

**Q7. What is mutual TLS, and when would you use it?**

<details><summary>Answer</summary>

In mTLS both sides present certificates, so the server cryptographically identifies the client as well. It suits service-to-service traffic in microservices (often automated by a service mesh), zero-trust internal networks, device identity and strict partner APIs. The cost is operating a CA and issuing, distributing and rotating many certificates.
</details>

## Exercises

Reasoning exercises. No network is needed.

### Exercise 1 — name the promise (easy)

For each, say whether the property is confidentiality, integrity or authentication: (a) a coffee-shop owner cannot read your cookies; (b) a router cannot silently change a downloaded script; (c) you know you reached the real bank and not a copy.

<details><summary>Solution</summary>

(a) **Confidentiality** (encryption with the session key). (b) **Integrity** (the AEAD tag on each record fails if a byte changes). (c) **Authentication** (certificate chain, hostname match, signature in `CertificateVerify`).
</details>

### Exercise 2 — toy Diffie-Hellman (easy)

With `p = 23` and `g = 5`, Alice's private number is 4 and Bob's is 3. Compute what each sends and the shared secret. (Use `pow(base, exp, mod)` if you like.)

<details><summary>Solution</summary>

Alice sends `5^4 mod 23 = 625 mod 23 = 4` (625 = 27 x 23 + 4). Bob sends `5^3 mod 23 = 125 mod 23 = 10`. Alice computes `10^4 mod 23 = 10000 mod 23 = 18`; Bob computes `4^3 mod 23 = 64 mod 23 = 18`. The shared secret is **18**.
</details>

### Exercise 3 — diagnose the error (medium)

A script calling `https://api.internal.example.com` fails with "unable to get local issuer certificate", but the same URL works in your browser. List two likely causes and the right fix for each.

<details><summary>Solution</summary>

(1) The server sends only the leaf, not the **intermediate**; browsers can often fetch it, scripts cannot. Fix: configure the server to send the full chain. (2) The certificate comes from a **private CA** that your laptop's browser trusts (installed by IT) but the script's trust store (for Python, the `certifi` bundle or `SSL_CERT_FILE`) does not. Fix: point the client at the CA bundle containing the internal root. Not the fix: disabling verification.
</details>

### Exercise 4 — count the round trips (medium)

The RTT to a server is 80 ms. How long until the first response byte arrives (ignoring DNS and server think time) for (a) TCP + TLS 1.2, (b) TCP + TLS 1.3, (c) HTTP/3 on a first visit?

<details><summary>Solution</summary>

(a) TCP 1 + TLS 1.2 2 + request 1 = 4 RTT = **320 ms**. (b) 1 + 1 + 1 = 3 RTT = **240 ms**. (c) QUIC with TLS 1.3 needs 1 RTT, then the request 1 RTT = 2 RTT = **160 ms**.
</details>

### Exercise 5 — design the rollout (medium)

You are enabling HSTS on `shop.example.com`, which has the subdomains `www`, `api` and an old `legacy.example.com` that only speaks HTTP. Outline a safe rollout.

<details><summary>Solution</summary>

First make every host reachable over HTTPS with valid certificates and test; the legacy host must be upgraded or excluded. Start with a **short `max-age`** (for example 5 minutes), watch for breakage, then raise to a day, a week, a year. Add `includeSubDomains` only when **every** subdomain, including legacy ones, supports HTTPS. Add `preload` last and only deliberately, since removal from the preload list takes months.
</details>

### Exercise 6 — where does TLS end? (hard)

Users reach `https://app.example.com`. A CDN terminates TLS, forwards to a load balancer over HTTPS with a certificate the CDN verifies, and the load balancer terminates that connection and sends plain HTTP to application servers in a private network. Which hops are encrypted, what can an insider on the private network see, and what would you change for a regulated workload?

<details><summary>Solution</summary>

Encrypted: user to CDN, CDN to load balancer. **Plain**: load balancer to servers, so anyone with access to the private network (or a compromised host in it) sees requests, cookies and tokens. The CDN also sees the plaintext (it terminated TLS), which is a trust decision. For regulated data: **re-encrypt** to the servers (TLS from the load balancer to each server), or use **mTLS** inside the network (often via a service mesh) so that internal calls are encrypted and authenticated, restrict who can reach the segment ([lesson 10](10_networking_in_the_cloud.md)), and treat the CDN as a data processor in the risk assessment.
</details>

## Recap

- TLS gives **confidentiality, integrity and authentication**; HTTPS is HTTP inside TLS. TLS 1.3 is **RFC 8446**.
- **Asymmetric** cryptography (signatures, Diffie-Hellman key agreement) establishes identity and a shared secret once; **symmetric** AEAD ciphers protect all the data.
- A **certificate** binds names (SAN) to a public key and is signed by a CA; clients verify a **chain** up to a root in their trust store, plus dates, hostname and transparency.
- The **TLS 1.3 handshake** takes one round trip: hellos with key shares, then encrypted certificate, signature and Finished messages. **Ephemeral keys** give forward secrecy.
- **HSTS** (RFC 6797) makes browsers use HTTPS only; **mTLS** authenticates the client too and is the base of service-to-service security.
- TLS does not hide IP addresses, usually not the SNI or DNS queries, or message sizes and timing, and a valid certificate does not prove a site is honest.
- Never disable verification to silence an error; automate certificate renewal.

## Go deeper

- [RFC 8446 — The Transport Layer Security (TLS) Protocol Version 1.3](https://www.rfc-editor.org/rfc/rfc8446) — the specification; the handshake overview in section 2 is readable on its own.
- [The Illustrated TLS 1.3 Connection](https://tls13.xargs.org/) — every byte of a real handshake, annotated and colour-coded.
- [RFC 6797 — HTTP Strict Transport Security (HSTS)](https://www.rfc-editor.org/rfc/rfc6797) — the header, the browser behaviour and the threat model.
- [MDN Web Docs — Transport Layer Security](https://developer.mozilla.org/en-US/docs/Web/Security/Transport_Layer_Security) — a practical overview of TLS, certificates and configuration.
- [Let's Encrypt — How It Works](https://letsencrypt.org/how-it-works/) — how automated certificate issuance with ACME proves domain control.
- [High Performance Browser Networking: Transport Layer Security (TLS)](https://hpbn.co/transport-layer-security-tls/) — the performance cost of TLS, session resumption and certificate-chain tuning.
- [RFC 8555 — Automatic Certificate Management Environment (ACME)](https://www.rfc-editor.org/rfc/rfc8555) — the protocol behind free automated certificates.
- In this repository: [Public-key cryptography and PKI](../../12-cybersecurity/02-cryptography/03_public_key_crypto_and_pki.ipynb) builds signatures and a certificate chain step by step, and [Network attacks and defenses](../../12-cybersecurity/04-systems-and-network-security/03_network_attacks_and_defenses.ipynb) shows what HSTS prevents.

**Next:** [lesson 07 — APIs](07_apis_rest_grpc_graphql_websockets.md).
