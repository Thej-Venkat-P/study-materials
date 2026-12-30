# Network security basics — who may talk to whom, and how to keep it that way

**12 · Cybersecurity › Foundations · Lesson 05** · ~85 min · Level: Core · Prerequisites: [lesson 01 — Security mindset and threat landscape](01_security_mindset_and_threat_landscape.md), [IP addressing and routing](../../02-core-cs/03-networking/02_ip_addressing_and_routing.md), [TCP and UDP](../../02-core-cs/03-networking/03_tcp_and_udp.md) · updated: 2026-12-26

## What you'll learn

- Read a list of **listening ports**, and say who can reach each of them.
- Write **firewall** rules with **default deny**, and explain why replies come back without a rule of their own.
- Choose good **Wi-Fi** settings, and explain what WPA3 does better than WPA2.
- Divide a network into **segments**, and check the result with a small table.
- Explain what a **VPN** hides, from whom, and what it doesn't protect.
- Describe **zero trust** in plain words.
- Secure your own home network in about 30 minutes.

This lesson contains no attack and no scan. The commands are for your own computer or server only.

## Big picture

[Lesson 04](04_linux_security_basics.ipynb) was about the doors *inside* one computer. This lesson is about the doors *between* computers.

Think of an office building. First you need to know which doors exist at all (*ports*, section 1). At the entrance stands a doorman with a list (*firewall*, 2). Visitors have their own room (*guest Wi-Fi*, 3). Only two offices have a door to the archive (*segmentation*, 4). Colleagues elsewhere use a private tunnel (*VPN*, 5). And even inside, the archive asks for a badge each time (*zero trust*, 6).

**Running example.** This is the network of the music school Quill Lane at the beginning. The booking website and its database run on a rented server, `quill-web`.

```mermaid
flowchart LR
    I["Internet"]
    I -- "port 443" --> W["Booking website"]
    I -- "port 5432" --> D["Database on the<br/>same server"]
    I -- "remote<br/>administration" --> R["Office router"]
    R --- N["One single<br/>network"]
    N --- O["Office computer,<br/>backup disk"]
    N --- P["Printer"]
    N --- T["Teachers'<br/>laptops"]
    N --- G["Phones of students<br/>and visitors"]
    N --- H["TV, smart lamps"]
```

**Reading the diagram:** only the arrow to the website is needed. The database and the router's settings page answer to the whole world. And behind the router there is no border: a visitor's phone can reach the backup disk.

## 1. Ports and services: which doors exist?

A **port** is a number that says *which program* on a computer is meant. A **service** is a program that waits for connections; it **listens** on a port. If no program listens, there is nothing to talk to. So "close the port" often simply means: stop the program.

*Who* can reach a program depends on the address on which it listens:

| Listens on | Who can connect | Typical use |
|---|---|---|
| `127.0.0.1` or `[::1]` | only programs on the same computer | database next to its website |
| one address, such as `192.168.1.23` | whoever reaches this address | service for the office network |
| `0.0.0.0` or `[::]` | whoever reaches *any* address of the computer | public website |

`[::1]` and `[::]` are the same ideas for IPv6. On Linux, `ss -tln` lists the listening TCP ports of your own computer. This is a shortened, invented list from Mia's server:

```text
Local address:port   Program
0.0.0.0:443          web server
0.0.0.0:22           SSH
0.0.0.0:5432         database
127.0.0.1:8000       booking application
```

**What this shows:**

- **443** is the website. It has to be public.
- **22** is SSH. Only Mia needs it, so it should be restricted (sections 2 and 5).
- **5432** is the mistake. The website runs on the same computer, so the database can listen on `127.0.0.1`. One line in its configuration removes this door for everybody outside.
- **8000** is right: only the web server in front of it talks to the application.

This is the order from [lesson 01](01_security_mindset_and_threat_landscape.md) again: **remove, restrict, harden.**

**Listening isn't the same as reachable.** A firewall may stand in between. To be sure, you have to test from the other side. The lesson [Reconnaissance and enumeration](../06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb) shows this, only on your own systems.

**For you:** the test server that you start while programming is a door, too. A setting like `--host 0.0.0.0` from a tutorial opens it for the whole café.

## 2. Firewalls: the doorman with a list

A **firewall** looks at each packet and decides with a list of rules: let it in, or drop it. The rules use addresses, ports and the direction.

### Default deny

"Forbid what is dangerous" needs a complete list of dangers, and nobody has one. "**Forbid everything except what we need**" is short and stays correct. This is **default deny**, also called an **allow-list**. [NIST's firewall guide](https://csrc.nist.gov/pubs/sp/800/41/r1/final) recommends it for both directions, incoming and outgoing.

Mia's list for incoming packets on `quill-web`:

| # | From | To | Decision |
|---|---|---|---|
| 1 | anywhere | part of a known connection | allow |
| 2 | anywhere | TCP 443 and 80 (website; 80 only redirects) | allow |
| 3 | anywhere | UDP 51820 (VPN, section 5) | allow |
| 4 | inside the VPN tunnel | TCP 22 (SSH) | allow |
| 5 | anywhere | anything else | **drop** |

The list is read from top to bottom, and in most firewalls **the first rule that fits decides**. Try it with four packets:

| Packet | Rule | Result |
|---|---|---|
| visitor `203.0.113.9` to port 443 | 2 | in |
| stranger `203.0.113.50` to port 22 | 5 | dropped |
| Mia over the VPN, `10.20.0.2`, to port 22 | 4 | in |
| anybody to port 5432 | 5 | dropped |

Port 5432 needs no rule of its own. That is the strength of default deny: a forgotten program stays closed.

### Why replies come back: state

When the office computer opens a website, the answer comes from outside. Yet no rule says "let this website in". A **stateful** firewall remembers which connections were started from inside, and this is rule 1:

```mermaid
sequenceDiagram
    participant O as Office computer
    participant F as Firewall
    participant W as Website
    participant S as Stranger
    O->>F: open a connection to the website
    Note over F: remember: office to website
    F->>W: passed on
    W->>F: answer
    Note over F: belongs to a known connection
    F->>O: let in
    S->>F: open a connection to the office computer
    Note over F: not known, no rule fits: drop
```

**Reading the diagram:** the direction of the *first* packet decides. Whoever is inside may start conversations. Whoever is outside may only answer. An old, **stateless** filter has no such memory. It must open thousands of high port numbers for possible answers, and strangers can use them, too.

### On a Linux server

`ufw` is a simple tool for the firewall of Linux. These are the rules from above as commands:

```bash
sudo ufw --dry-run allow 443/tcp    # only shows what would happen
sudo ufw default deny incoming
sudo ufw allow 443/tcp
sudo ufw allow 80/tcp
sudo ufw allow 51820/udp
sudo ufw allow in on wg0 to any port 22 proto tcp     # wg0: the VPN tunnel
sudo ufw enable                     # before this: is YOUR way in allowed?
sudo ufw status verbose
```

`ufw` adds the rule for known connections by itself. **Don't lock yourself out:** allow port 22 in general until the VPN works. Keep your connection open while you test a second one.

### Five traps

1. **Order.** With `ufw`, too, [the first match wins](https://manpages.ubuntu.com/manpages/noble/en/man8/ufw.8.html). A general "allow" above a special "deny" makes the "deny" useless.
2. **IPv6.** Every rule must exist for both protocols. A server that is closed on IPv4 and open on IPv6 is open.
3. **Docker.** Docker writes its own firewall rules. A port published with `-p 5432:5432` is reachable from outside, although `ufw` seems to block it. The documentation says it clearly: "[Publishing container ports is insecure by default](https://docs.docker.com/engine/network/port-publishing/)." Write `-p 127.0.0.1:5432:5432`.
4. **Forgetting the way out.** An intruder wants to download programs and send data away. If the server may only contact what it needs, such as updates and the payment provider, this becomes harder, and blocked attempts are a good alarm.
5. **Believing that NAT is a firewall.** Your router translates addresses ([NAT](../../02-core-cs/03-networking/02_ip_addressing_and_routing.md)), and as a side effect strangers don't get in. But NIST writes that NAT "is not part of the security functionality of a firewall". With IPv6 there is usually no NAT at all, so the router needs a real firewall rule.

**Where should the firewall be?** In two places: in the router or at the server provider ([security groups](../../02-core-cs/03-networking/10_networking_in_the_cloud.md)), *and* on each computer. The second also protects against the infected laptop at the next table.

## 3. Wi-Fi: the door made of radio

Radio doesn't end at the wall. So Wi-Fi needs two things: a check of who may join, and encryption for everything in the air.

| Name | What it means | Verdict |
|---|---|---|
| open | no passphrase, usually no encryption | only for guests; see "Other people's Wi-Fi" |
| WEP, WPA, WPA2 with TKIP | old encryption, broken or weak | replace the device |
| **WPA2** with AES | good encryption, one weakness at login | acceptable with a long passphrase |
| **WPA3** | new login method called **SAE** | the best choice |

[CISA](https://www.cisa.gov/audiences/high-risk-communities/projectupskill/module5) calls WPA3 and WPA2 with AES "the only two forms of encryption that are considered safe". Newly certified Wi-Fi devices [have to support WPA3](https://www.wi-fi.org/discover-wi-fi/security).

### What WPA3 does better

With WPA2, somebody nearby can record how a device logs in. At home they can then try passphrases against this recording, as fast as their hardware allows, and nobody notices. This is an **offline** attack. With WPA3 a recording is useless for this. Each guess needs a new conversation with your router, so it is slow and visible. WPA3 also protects old recordings if somebody learns the passphrase later (*forward secrecy*).

So with WPA2 the passphrase is your whole protection. Assume 10 million guesses per second (an assumption, for comparison only):

| Randomly chosen passphrase | Possibilities | All tried after |
|---|---|---|
| 8 digits | 10⁸ | 10 seconds |
| 8 lower-case letters | 2.1 × 10¹¹ | 5.8 hours |
| 4 words from a list of 7,776 | 3.7 × 10¹⁵ | 11.6 years |
| 5 words from a list of 7,776 | 2.8 × 10¹⁹ | about 90,000 years |

**What this shows:** on average the attacker needs half of this time. Each extra word multiplies it by 7,776. CISA recommends 5 to 7 unrelated words with at least 16 characters.

**Is WPA3 perfect?** No. In 2019 researchers found flaws in it, called [Dragonblood](https://papers.mathyvanhoef.com/dragonblood.pdf), and the manufacturers published updates. The mixed mode "WPA2/WPA3" is practical for old devices, but it also keeps the weakness of WPA2. Use it with a long passphrase.

### The passphrase that everybody knows

You can't take a shared passphrase back from one person. At Quill Lane the teachers, several former teachers and many students know it. Therefore:

- The office has its **own** Wi-Fi, and only office devices know its passphrase.
- Students and visitors use the **guest network** with another passphrase.
- When somebody leaves who knows the office passphrase, it changes. (Larger organisations give each person their own login: **WPA2/WPA3-Enterprise**.)
- Switch off **WPS**, the login with a button or a short number. The number is much easier to guess than your passphrase.

### Other people's Wi-Fi

Is the Wi-Fi in a café dangerous? Much less than it used to be. The US consumer authority FTC [wrote in 2023](https://consumer.ftc.gov/articles/are-public-wi-fi-networks-safe-what-you-need-know) that it is "usually safe", because nearly all websites encrypt with [HTTPS](../../02-core-cs/03-networking/06_tls_and_https.md). The operator sees *which* websites you visit, but not what you do there. What still matters:

- **Never click away a certificate warning.** It may be the only sign that somebody stands in between.
- The name of a network proves nothing. Everybody can call their network "Café Guest". Delete networks that you don't need any more.
- Tell your computer that it is a **public** network. Then it doesn't share folders or printers.
- Encrypted doesn't mean honest: a phishing site has HTTPS, too.

**Update note (December 2026): guest networks aren't perfect walls.** In February 2026 researchers published [AirSnitch](https://www.cs.ucr.edu/%7Ezhiyunq/pub/ndss26_airsnitch.pdf). They tested how well Wi-Fi devices separate their users from each other. Every tested router had at least one weakness, and with some of them even the border between guest and main network could be crossed. The attacker must already be in the Wi-Fi. A guest network is still much better than none. But keep the router updated, and don't let it be your only layer.

## 4. Segmentation: how far does an intruder get?

A teacher's laptop is infected. In a network without borders, the malware can now try every other device, also the backup disk. This movement from one device to the next is called **lateral movement**. **Segmentation** stops it. You divide the network into zones, and a firewall stands between them.

Quill Lane makes five zones: **office** (computer and backup disk), **printer**, **teachers** (their own laptops), **guests** (students and visitors) and **things** (TV, smart lamps). Then Mia asks for each pair: does this zone have to open connections to that one?

| From ↓ to → | Office | Printer | Teachers | Guests | Things |
|---|---|---|---|---|---|
| **Office** | – | yes | no | no | no |
| **Printer** | no | – | no | no | no |
| **Teachers** | no | yes | – | no | no |
| **Guests** | no | no | no | – | no |
| **Things** | no | no | no | no | – |

**What this shows:** five zones have 5 × 4 = 20 directed pairs. In the old network all 20 were open. Now 2 are left. The infected laptop still reaches the printer, but not the backup disk. The printer can answer, because the firewalls are stateful, but it can't start anything. Access to the internet is a separate decision for each zone.

```mermaid
flowchart LR
    I["Internet"] --- R["Router with<br/>firewall"]
    R --- O["Office<br/>computer, backup disk"]
    R --- T["Teachers<br/>own laptops"]
    R --- G["Guests<br/>phones"]
    R --- H["Things<br/>TV, lamps"]
    O -- "print" --> P["Printer"]
    T -- "print" --> P
```

**Reading the diagram:** the printer gets jobs from two zones, and there are no other ways between zones. No arrow leads in from the internet any more: remote administration is off.

Technically, a zone is often a **VLAN**: a virtual network on the same cables and devices. A simple home router usually offers two zones, *main* and *guest*. That is enough to begin with.

**Why separate the smart lamp?** It is a cheap computer, and it may never get updates. It needs the internet, but it doesn't need your laptop.

## 5. VPN: a private tunnel through foreign networks

A **VPN** (*virtual private network*) packs your packets into encrypted packets and sends them to a computer you trust. For everybody on the way, it is a sealed parcel.

```mermaid
flowchart LR
    L["Mia's laptop<br/>10.20.0.2"] == "sealed" ==> C["Café Wi-Fi"]
    C == "sealed" ==> P["Internet<br/>providers"]
    P == "sealed" ==> S["Server quill-web<br/>10.20.0.1"]
    S --> A["SSH and<br/>admin page"]
```

**Reading the diagram:** the café and the providers see that Mia's laptop talks to the server, and how much. They don't see what. SSH and the admin page are open only inside the tunnel, so for the rest of the world they don't exist.

### Two very different products with the same name

| | Your own or your company's VPN | Commercial VPN ("surf anonymously") |
|---|---|---|
| Ends at | your server or office | a server of the VPN company |
| Good for | reaching private services that aren't open to the internet | hiding from café and provider *which* websites you visit |
| Who sees the websites instead? | your organisation | the VPN company |
| Protects against phishing, malware, weak passwords? | no | no |

A commercial VPN doesn't remove trust, it moves it. [CISA's advice](https://www.cisa.gov/sites/default/files/2024-12/guidance-mobile-communications-best-practices.pdf) for people who are likely targets of spies (December 2024) goes as far as: "Do not use a personal virtual private network (VPN)." The reason: such services "simply shift residual risks" from your internet provider to the VPN provider.

### The idea of WireGuard

[WireGuard](https://www.wireguard.com/) is a modern, small VPN. It works like SSH keys: each device has a **key pair**, and each side knows the **public** key of the other. There are no passwords. The two sides are called **peers**. The server's file, with placeholders:

```ini
[Interface]
Address = 10.20.0.1/24
ListenPort = 51820
PrivateKey = <private key of the server>

# Mia's laptop
[Peer]
PublicKey = <public key of the laptop>
AllowedIPs = 10.20.0.2/32
```

The file on the laptop:

```ini
[Interface]
Address = 10.20.0.2/32
PrivateKey = <private key of the laptop>

# the server
[Peer]
PublicKey = <public key of the server>
Endpoint = 198.51.100.20:51820
AllowedIPs = 10.20.0.1/32
```

**What this shows:** the line `AllowedIPs` does two jobs. For outgoing packets it says *what goes into the tunnel*: here only packets to the server. (`0.0.0.0/0, ::/0` would send everything through it.) For incoming packets it says *which sender addresses this key may use*. So inside the tunnel, the address `10.20.0.2` really means "the owner of this key".

Two more properties are useful:

- A WireGuard server [doesn't answer](https://www.wireguard.com/papers/wireguard.pdf) packets without a valid key. For strangers the port looks as if nobody were there.
- If the laptop is lost, Mia deletes one block on the server. So: one key per device, mode 600 for the files ([lesson 04](04_linux_security_basics.ipynb)).

### What can go wrong

- **The VPN as a master key.** Whoever is "in the VPN" may reach everything? Then one stolen laptop is enough. The firewall rules also apply *behind* the tunnel.
- **The forgotten gateway.** Ready-made VPN boxes, firewalls and routers stand directly on the internet. When their updates end, they become open doors. In February 2026 CISA [ordered US federal agencies](https://www.cisa.gov/news-events/directives/bod-26-02-mitigating-risk-end-support-edge-devices) to remove all such devices without support within 18 months. It is a good rule for everybody: **no updates any more means replace it.**

## 6. Zero trust: "inside" is not a proof

The old picture of security is a castle: a thick wall, and inside everybody is trusted. But one infected laptop inside is enough. And today mail, files and people are often not inside at all.

**Zero trust** gives up the idea of a trusted inside. The standard text, [NIST SP 800-207](https://csrc.nist.gov/pubs/sp/800/207/final) of 2020, says: "Network location alone does not imply trust." Instead, each access is decided on its own:

```mermaid
flowchart LR
    P["Person<br/>login with<br/>second factor"] --> D{"Decision for<br/>this one access"}
    V["Device<br/>known, updated,<br/>encrypted"] --> D
    N["Right<br/>needed for<br/>the job?"] --> D
    D -- "all fine" --> A["Access, limited<br/>and logged"]
    D -- "something<br/>is missing" --> X["No access"]
```

**Reading the diagram:** "which network?" isn't one of the three proofs. And access to the student list doesn't open the accounting.

| | Castle | Zero trust |
|---|---|---|
| The question | Are you inside? | Who are you, with which device, and do you need this now? |
| A stolen laptop | reaches the whole network | reaches little, and can be blocked |

Zero trust is a way of building, **not a product**, even if advertisements say so. NIST published [19 example set-ups](https://csrc.nist.gov/news/2025/implementing-a-zero-trust-architecture-sp-1800-35) for big organisations in June 2025. Firewalls and segments don't disappear; they are just no longer the only proof.

**What Quill Lane does,** without buying anything:

1. Each person has their own account with a second factor, also for "internal" things.
2. The admin page asks for a login, even inside the VPN.
3. Connections inside the network are encrypted, too.
4. Teachers see only their own students ([lesson 02](02_threat_modeling.md)).
5. A lost device is blocked in the accounts and in the VPN on the same day.

## 7. Your home network in 30 minutes

This expands the router list from [lesson 03](03_personal_security_hygiene.ipynb). Do it from *inside* your own network, on the settings page of *your* router.

| Minutes | Step | Why |
|---|---|---|
| 5 | Find the model name, and look up whether the manufacturer still sends updates. No? Plan a replacement. | the [FBI warned in 2025](https://www.ic3.gov/PSA/2025/PSA250507) about attacks on such routers |
| 3 | Set a new, long administrator password. Switch on automatic updates. | standard passwords are public |
| 3 | Switch off remote administration and WPS. | remove doors that nobody uses |
| 4 | Switch off **UPnP**. Delete port forwardings that you don't know. | UPnP lets any program inside open the router's firewall |
| 5 | Wi-Fi: WPA3, or WPA2/WPA3 for old devices, or WPA2 with AES. 5 to 7 random words. | section 3 |
| 5 | Switch on the guest network, with its own passphrase, for visitors, TV and smart devices. | section 4 |
| 5 | Read the list of connected devices. You don't know one? Find it, or change the passphrase. | your inventory |

If a game stops working without UPnP, add one port forwarding for exactly this device.

Then check that the firewall of each computer is on. Windows: "Windows Security". Mac: "Network" in the system settings. Ubuntu: `sudo ufw status verbose` (off after the installation).

## Visualize it

Here is Mia's rule table from section 2 as the path of one packet:

```mermaid
flowchart TD
    A["Packet arrives<br/>at quill-web"] --> B{"Part of a known<br/>connection?"}
    B -- "no" --> C{"TCP 443<br/>or 80?"}
    C -- "no" --> D{"UDP 51820<br/>(VPN)?"}
    D -- "no" --> E{"TCP 22, inside<br/>the VPN?"}
    E -- "no" --> F["Drop and count"]
    B -- "yes" --> OK["Let in"]
    C -- "yes" --> OK
    D -- "yes" --> OK
    E -- "yes" --> OK
```

**Reading the diagram:** there are four ways in, and each has a reason. Everything else ends at the bottom. If somebody asks for a fifth way, ask: *who* needs it, from *where*, and until *when*?

## Common mistakes

- **"We have a firewall, so we are safe."** A firewall lets the website through, and with it every attack on the website. It is only one layer.
- **Opening a port "for a short test".** Nobody closes it again. Use the VPN or an SSH tunnel, or write down the end date.
- **The rule "allow all from the internal network".** It turns one infected device into many. Name the service and the zone that needs it.
- **Closing IPv4 and forgetting IPv6 or Docker.** Check both lists, and publish container ports on `127.0.0.1`.
- **Hiding the name of the Wi-Fi instead of using a good passphrase.** The name is still in the air when devices connect. It protects nothing.
- **Never looking again.** A rule list grows for years. Go through it twice a year, and delete what nobody can explain.

## Interview corner

**Q1. What is the difference between a stateful and a stateless firewall?**

<details><summary>Answer</summary>

A stateless filter judges each packet alone. To let answers in, it needs broad rules for high port numbers, and strangers can use these, too. A stateful firewall keeps a table of connections. Answers to a known connection are allowed; new connections need a rule.
</details>

**Q2. Is NAT a security feature?**

<details><summary>Answer</summary>

Not by design. NAT rewrites addresses. As a side effect, unexpected packets from outside have no entry in its table and go nowhere. A stateful firewall does the same on purpose, with rules that I can read. UPnP can open NAT from inside, and with IPv6 it is usually missing. So I always want an explicit firewall rule.
</details>

**Q3. You find a database port that is open to the internet. What do you do?**

<details><summary>Answer</summary>

Close it first: let the database listen locally or on a private address, and block the port in the firewall. Then I treat it as a possible incident. How long was it open? What do the logs show? Were there unknown logins or accounts? I change the database passwords, and I tell the person responsible, because there may be a legal duty to report. Finally: default deny, and a regular check of our own systems from outside.
</details>

**Q4. What does WPA3 improve compared with WPA2?**

<details><summary>Answer</summary>

The login. With WPA2 and a shared passphrase, a recorded login can be tested offline against many passphrases. WPA3 uses SAE, so each guess needs an exchange with the network. It also gives forward secrecy: somebody who learns the passphrase later can't decrypt old recordings. In mixed mode the weakness of WPA2 remains, so the passphrase must still be long.
</details>

**Q5. Explain zero trust to the head of a company with ten people.**

<details><summary>Answer</summary>

"Today, whoever is in our office network is believed. From now on every service checks for itself: who is it, is it one of our devices, and does this person need this?" In practice: personal accounts with a second factor, updated and encrypted devices, few rights, no shared passwords, and logs. Then one stolen laptop or one wrong click doesn't open everything. We can do it step by step.
</details>

## Exercises

### Exercise 1 — who can connect? (easy)

Your laptop is in the Wi-Fi of a library, with the address `192.168.1.23`. The firewall of the laptop is off, and the library doesn't separate its guests. These programs listen: (a) a database on `127.0.0.1:5432`, (b) the test version of your website on `0.0.0.0:8000`, (c) the printing service on `[::1]:631`, (d) SSH on `192.168.1.23:22`. Who can connect to each? What do you change?

<details><summary>Solution</summary>

- (a) and (c): only programs on the laptop itself. Nothing to do.
- (b): everybody in the library's Wi-Fi. Start the test server on `127.0.0.1`.
- (d): also everybody in this Wi-Fi. Do you need SSH *to* your laptop at all? If not, switch the service off.

And switch on the firewall with default deny. Then the next forgotten program isn't a problem.
</details>

### Exercise 2 — read the rules (medium)

A server has these incoming rules. The first rule that fits decides.

| # | From | To | Decision |
|---|---|---|---|
| 1 | anywhere | TCP 22 | allow |
| 2 | `203.0.113.0/24` | anything | drop |
| 3 | anywhere | TCP 443 | allow |
| 4 | anywhere | anything | drop |

What happens to (a) `203.0.113.50` to port 22, (b) `203.0.113.50` to port 443, (c) `192.0.2.10` to port 443, (d) `192.0.2.10` to port 5432? (e) The server asks `192.0.2.80` for an update. The answer comes back to port 40112 of the server. What happens, and what is missing? Improve the list.

<details><summary>Solution</summary>

(a) Allowed by rule 1, although rule 2 was probably meant to stop this network. (b) Dropped by rule 2. (c) Allowed by rule 3. (d) Dropped by rule 4. (e) Dropped by rule 4: the rule for known connections is missing, so the server can't even download updates.

Better: 1. allow known connections, 2. drop `203.0.113.0/24`, 3. allow TCP 443, 4. allow the VPN port, 5. allow TCP 22 only from the VPN, 6. drop everything else. Rule 2 is then hardly needed, and attackers change their addresses easily.
</details>

### Exercise 3 — which tool helps? (medium)

Name the measure from this lesson that helps most, or say that none does: (a) A neighbour has recorded the login of your phone and tries passphrases at home. (b) A smart lamp with old software looks for other devices in your home. (c) A mail with a fake invoice arrives. (d) You don't want the café to know which websites you visit. (e) The office router has had no updates since 2024.

<details><summary>Solution</summary>

- (a) WPA3, or a long random passphrase with WPA2.
- (b) Segmentation: the lamp belongs in the guest network.
- (c) None. The network can't see that an invoice is false. A call to a known number helps ([lesson 01](01_security_mindset_and_threat_landscape.md)).
- (d) A VPN, if you trust its provider more than the café, or your phone's own connection.
- (e) None of the settings. Replace the router.
</details>

### Exercise 4 — passphrase arithmetic (medium)

As in section 3, an attacker tries 10 million passphrases per second. (a) How long do they need at most for 10 random lower-case letters? (b) Now their hardware is 100 times faster. How long for 4 words and for 5 words from a list of 7,776? (c) Why isn't this calculation right for WPA3?

<details><summary>Solution</summary>

(a) 26¹⁰ ≈ 1.41 × 10¹⁴ possibilities. Divided by 10⁷ per second this is 1.41 × 10⁷ seconds, or about 163 days.

(b) 100 times faster means 100 times shorter. Four words: 11.6 years / 100 ≈ 42 days. Five words: about 90,000 years / 100 ≈ 900 years. Four words have no reserve. Five have.

(c) With WPA3 the attacker can't test guesses against a recording. Each guess needs an exchange with the router, which is far slower. A passphrase like "12345678" is still bad, because it is among the first guesses.
</details>

### Exercise 5 — zones for a dental practice (hard)

A practice has: two reception computers, a server with patient records, an X-ray device (it stores its images on the server; the manufacturer sometimes maintains it from outside), a card payment terminal, a Wi-Fi for the waiting room, and the private phones of the staff. Everything is in one network. Design the zones and the allowed connections between them. How many directed pairs of zones exist, and how many do you allow? How do you solve the maintenance from outside?

<details><summary>Solution</summary>

One good answer has five zones: **reception**, **server**, **X-ray**, **payment**, and **guests** (waiting room and private phones).

Five zones have 5 × 4 = 20 directed pairs. Two are needed:

- reception → server: only the port of the patient software
- X-ray → server: only the port for storing images

Payment and guests reach only the internet, and payment only its provider. The server opens no connections to other zones.

**Maintenance:** no open port and no permanently active remote program. The manufacturer gets its own VPN access with its own key. It reaches only the X-ray device, is switched on for the appointment and off afterwards, and every use is logged.

**Check:** test from the guest network that server and X-ray can't be reached. (These must be your own systems, or you need written permission.)
</details>

## Recap

- An open port is a program that listens. The address says who can reach it: `127.0.0.1` means only this computer.
- Firewall: default deny, few rules, the first match decides. A stateful firewall lets answers back in.
- Check IPv6, Docker's published ports and the outgoing direction. NAT isn't a firewall. Replace devices that get no updates.
- Wi-Fi: WPA3 if possible, otherwise WPA2 with AES. 5 to 7 random words, and a guest network with its own passphrase.
- Segments limit how far an intruder gets. Allow only pairs of zones with a reason.
- Your own VPN hides administration doors from the internet. A commercial VPN only moves the trust.
- Zero trust: the network is no proof. Check person, device and right for each access.

## Go deeper

- [CISA: Securing your home Wi-Fi](https://www.cisa.gov/audiences/high-risk-communities/projectupskill/module5) — the settings of section 7, with explanations for beginners.
- [NIST SP 800-41: Guidelines on Firewalls and Firewall Policy](https://csrc.nist.gov/pubs/sp/800/41/r1/final) — from 2009, but still the clearest text about rules, state and NAT.
- [WireGuard: quick start](https://www.wireguard.com/quickstart/) — how to create keys and connect two of your own devices.
- [Docker: port publishing](https://docs.docker.com/engine/network/port-publishing/) — what `-p` really opens, with examples for `127.0.0.1`.
- [NIST SP 800-207: Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final) — read section 2 with the seven basic rules; it is short.

**Next:** [02-cryptography · lesson 01 — Hashes, MACs and randomness](../02-cryptography/01_hashes_macs_and_randomness.ipynb).
