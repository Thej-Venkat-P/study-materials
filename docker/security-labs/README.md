# Security labs

Optional labs for the track [12 · Cybersecurity](../../12-cybersecurity/README.md). They give you a place where scanning and attacking is allowed: containers on your own computer that can't reach the internet or your home network. Every lesson also works without them.

> **The rule:** use these tools only inside this lab, or on systems for which you have explicit written permission.

## What's inside

| Service | What it is | Where you reach it |
|---|---|---|
| `toolbox` | A small Linux with the tools: `nmap`, `tshark`, `john`, `curl`, `dig`, `openssl`, `nc`, `strings`, `file`, `xxd` | `docker compose exec toolbox bash` |
| `target` | A practice server that reveals too much about itself. Everything on it is made up | from the toolbox, under the name `target` |
| `juice-shop` | [OWASP Juice Shop](https://owasp.org/www-project-juice-shop/), a web shop with security holes built in for practice | in your browser at `http://127.0.0.1:3000`, only when you start it |
| `juice-door` | A tiny forwarder that starts with Juice Shop. The shop has no way in or out of the lab network, so this container passes your browser's connections on | nothing to do |
| `workbench` | Compiler and debugger (`gcc`, `gdb`, `objdump`, `readelf`) for the reverse-engineering lesson. It has no network at all | `docker compose exec workbench bash`, only when you start it |

```mermaid
flowchart LR
    subgraph lab["Network without a way out"]
        T["toolbox"] --> G["target"]
        T --> J["juice-shop"]
    end
    J <--> D["juice-door"]
    D <--> B["Your browser<br/>127.0.0.1:3000"]
```

## Before a lab

You need Docker with the compose plugin. Run everything from this folder:

```bash
cd docker/security-labs
docker compose up -d --build                  # toolbox and target
docker compose --profile juice up -d          # the same plus Juice Shop
docker compose --profile workbench up -d --build workbench    # only the compiler and debugger
docker compose exec toolbox bash              # open a shell in the toolbox; leave it with "exit"
```

The first start downloads the images. The toolbox takes about 450 MB of disk space and the target about 180 MB. Juice Shop is an extra download of about 120 MB that takes about 530 MB on disk, and the workbench takes about 520 MB.

## A first look

In the toolbox shell:

```bash
nmap -sT -p- target             # which ports answer?
curl -I http://target:8080/     # what does the web server say about itself?
curl http://target:8080/robots.txt
```

The scan finds three open ports: 2121, 8080 and 9000. The lesson on reconnaissance explains what they give away and how to fix it.

## After a lab

```bash
docker compose --profile "*" down --rmi all --volumes
```

This removes the containers, networks and images of this lab, and nothing else. Check it with `docker compose --profile "*" ps -a` (an empty list) and `docker images`. The build cache stays; `docker builder prune` clears it, but for **all** your Docker projects.

## How the lab is kept apart

- The network `lab` is `internal` with an `isolated` gateway: containers on it have no route to the internet, to your home network or to programs on your own computer.
- `workbench` has no network, and it can only read the lesson's source files (`workbench/src`), not change them.
- `toolbox`, `target` and `juice-shop` publish no ports. Only `juice-door` publishes one, bound to `127.0.0.1`, so other devices in your network can't open it. It does nothing but pass bytes to Juice Shop.
- The containers run without extra Linux privileges (`cap_drop: ALL`, `no-new-privileges`) and with memory limits, and none of them runs as root.

You can test the first point yourself. This command has to fail:

```bash
docker compose exec toolbox curl -m 5 https://example.com
```

## Good to know

- **Juice Shop version:** tested with 20.5.0 (December 2026). Newer versions add challenges, so a screen can look a little different. Its progress is lost when you remove the container. The AI chatbot challenges need a language model and don't work in this lab.
- **Scan type:** without extra privileges, `nmap` uses normal connections (`-sT`). SYN scans (`-sS`) and operating-system detection (`-O`) need raw sockets and don't work here.
- **Version detection is slow here:** `nmap -sV` needs about a minute and a half for `target`, because the services are invented and nmap tries many questions. It also prints about 80 lines of raw answers. That is normal. With `--version-light` it takes about 12 seconds.
- **Copying files:** `docker compose cp notes.txt toolbox:/tmp/` puts a file into the toolbox.
- **Port 3000 is in use:** change the first number of `127.0.0.1:3000:3000` in `docker-compose.yml`, for example to `127.0.0.1:3001:3000`.
