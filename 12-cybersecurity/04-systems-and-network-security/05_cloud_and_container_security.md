# Cloud and container security — small rights, short keys, thick walls

**12 · Cybersecurity › Systems and network security · Lesson 05** · ~75 min · Level: Stretch · Prerequisites: [Privilege escalation and hardening](02_privilege_escalation_and_hardening.ipynb), [containers](../../02-core-cs/02-operating-systems/10_os_for_data_and_ml_engineers.md) (sections 1 to 3) · updated: 2026-12-26

## What you'll learn

- Say **who is responsible** for what when you rent a computer, a platform or finished software.
- Read an **IAM policy** line by line, and predict whether a request is allowed.
- Explain the two classic failures, the **leaked key** and the **public bucket**, and repair them in the right order.
- Replace passwords in files by a **secrets manager** or by an **identity** that needs no stored key.
- Compare a **weak and a hardened** Dockerfile and compose file, and check them with a small program.
- Use **image scanning** without drowning in its results.
- Know the first five safety settings in **Kubernetes**.

All account numbers, names and keys here are invented. You don't need a cloud account, and no container has to be started.

## Big picture

Moving to the cloud is like moving from your own house into a rented flat. The landlord takes care of the roof, the heating and the front door of the building. But if you leave your own door open, or put the key under the mat, that is your problem.

Most cloud accidents are of this kind. Nobody broke into the provider. Somebody gave too many rights, published a storage area by mistake, or left a key in a public place.

| Question | Answer in this lesson | Section |
|---|---|---|
| Who takes care of what? | shared responsibility | 1 |
| Who may do what? | IAM policies | 2 |
| What goes wrong most often? | leaked keys, public buckets | 3 |
| Where do passwords live? | identity, secrets manager | 4 |
| How thick is the wall of a container? | isolation, Dockerfile, compose | 5, 6 |
| What is inside the image? | scanning | 7 |
| And with many containers? | Kubernetes basics | 8 |

**Running example.** After the ransomware attack from [lesson 04](04_malware_and_ransomware.md), our made-up clinic *Foxglove* moves its website and its X-ray pictures to a cloud provider. Nora has read that "the cloud is secure". That is half of the truth.

The examples use the names of AWS and Docker, because they are common. Azure, Google Cloud and Podman have the same ideas under other names.

## 1. Shared responsibility: whose job is it?

Every provider publishes a list of who does what. AWS puts it into two phrases: the provider is responsible for security *of* the cloud, and you for security *in* the cloud ([AWS](https://aws.amazon.com/compliance/shared-responsibility-model/)). How much is left for you depends on what you rent:

| Task | Rented server (IaaS) | Managed platform (PaaS) | Finished software (SaaS) |
|---|---|---|---|
| Building, power, hardware | provider | provider | provider |
| Updates of the operating system | **you** | provider | provider |
| Updates of your program and its packages | **you** | **you** | provider |
| Accounts, rights, MFA | **you** | **you** | **you** |
| What is public and what isn't | **you** | **you** | **you** |
| Your data, and a copy of it elsewhere | **you** | **you** | **you** |

**What this shows:** the last three rows never change. A finished product takes the updates off your hands, but not the question of who may read the patient list. The rented server also needs everything from [lesson 02](02_privilege_escalation_and_hardening.ipynb).

**For Nora this means:** she takes a managed platform for the website. Fewer rows with "you" are worth more than a slightly lower price.

## 2. Reading an IAM policy

**IAM** (*identity and access management*) decides about every single request to the cloud: *who* wants to do *what* with *which thing*? The rules are written in **policies**. The website has to show some X-ray pictures to the pet owners. This is the first attempt:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "WebsiteNeedsPictures",
      "Effect": "Allow",
      "Action": "s3:*",
      "Resource": "*"
    }
  ]
}
```

Read it like a sentence. *Allow* (Effect) *every action of the storage service S3* (Action) *on everything* (Resource). `Sid` is only a label, and `Version` is the version of the policy language, not a date that you should update. Who gets these rights? The identity to which the policy is attached, here the website.

It works at once, and that is the trap. The website only has to *read* pictures from *one* folder. Now it may also delete the backups. The better version:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ReadWebPictures",
      "Effect": "Allow",
      "Action": "s3:GetObject",
      "Resource": "arn:aws:s3:::foxglove-xrays/web/*"
    },
    {
      "Sid": "NeverTouchBackups",
      "Effect": "Deny",
      "Action": "s3:*",
      "Resource": ["arn:aws:s3:::foxglove-backups", "arn:aws:s3:::foxglove-backups/*"]
    }
  ]
}
```

An **ARN** is the full name of a thing at AWS. A **bucket** is a storage area in S3. Notice the two lines for the backups: the bucket itself and the objects in it (`/*`) are different things. To forget one of them is a very common mistake.

How is a request decided? Three rules are enough for the beginning:

```mermaid
flowchart TD
    A["Request: who, action, thing"] --> B{"Does any rule<br/>say Deny?"}
    B -->|"yes"| N["Refused"]
    B -->|"no"| C{"Does any rule<br/>say Allow?"}
    C -->|"no"| N
    C -->|"yes"| Y["Allowed"]
```

**Reading the diagram:** a Deny always wins, no matter how many Allows there are. And without any rule the answer is no. So you never have to forbid everything. You only list what is needed. (Large organisations add more layers, for example limits for whole accounts. The [AWS documentation](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies_evaluation-logic.html) describes them.)

We can build this decision in a few lines, and ask both policies the same four questions:

```python
from fnmatch import fnmatchcase

BUCKET = "arn:aws:s3:::foxglove-"
weak = {"Statement": [{"Effect": "Allow", "Action": "s3:*", "Resource": "*"}]}
tight = {"Statement": [
    {"Effect": "Allow", "Action": "s3:GetObject", "Resource": BUCKET + "xrays/web/*"},
    {"Effect": "Deny", "Action": "s3:*", "Resource": [BUCKET + "backups", BUCKET + "backups/*"]},
]}


def as_list(x):
    return x if isinstance(x, list) else [x]


def decide(policy, action, resource):
    answer = "no  (nothing allows it)"
    for s in policy["Statement"]:
        fits = (any(fnmatchcase(action.lower(), a.lower()) for a in as_list(s["Action"]))
                and any(fnmatchcase(resource, r) for r in as_list(s["Resource"])))
        if fits and s["Effect"] == "Deny":
            return "no  (explicit deny)"
        if fits:
            answer = "yes"
    return answer


for action, thing in [("s3:GetObject", "xrays/web/bello.png"), ("s3:GetObject", "xrays/archive/bello.png"),
                      ("s3:PutObject", "xrays/web/bello.png"), ("s3:DeleteObject", "backups/monday.tar")]:
    print(f"{action:16} {thing:24} weak: {decide(weak, action, BUCKET + thing):8} tight: {decide(tight, action, BUCKET + thing)}")
```

```text
s3:GetObject     xrays/web/bello.png      weak: yes      tight: yes
s3:GetObject     xrays/archive/bello.png  weak: yes      tight: no  (nothing allows it)
s3:PutObject     xrays/web/bello.png      weak: yes      tight: no  (nothing allows it)
s3:DeleteObject  backups/monday.tar       weak: yes      tight: no  (explicit deny)
```

**What just happened:** the website needs only the first line, and there both policies agree. The other three lines are what an attacker would gain with a hole in the website. The last one would be stage 5 of a ransomware attack. This is our model, not the real decision program. In a real account, use the provider's own simulator.

**Why keep the Deny, if nothing allows it anyway?** Because somebody may add a wide Allow next year. The Deny is a second lock.

**Where do you begin?** Start with zero rights, let the program fail in a test, and add what the error message names. Look every few months which rights were never used, and remove them. Most providers have a report for this.

## 3. Two classic failures

### The leaked key

An **access key** is a pair of texts that proves to the cloud who you are. It works from everywhere, usually without a second factor, and often for years. How does it get out? In a commit, in a notebook output, in a screenshot, in an image layer, or through an infostealer on a laptop. The vendor GitGuardian counted about **28.6 million** new secrets in public GitHub commits in 2025, 34% more than the year before ([State of Secrets Sprawl 2026](https://www.gitguardian.com/state-of-secrets-sprawl-report-2026); the company sells secret scanners).

**What goes wrong:** programs search public places all the time. With the key, somebody copies data or starts hundreds of expensive servers. The first sign is often the bill.

**The repair, in this order:**

1. **Deactivate the key** at the provider. Now, before you clean anything up.
2. **Look into the log** (at AWS: CloudTrail): what was done with this key, since when, from where? Look for new accounts, new keys and new servers, also in regions that you never use.
3. **Undo** what you found, and create a new access, better without a long-lived key (section 4).
4. **Clean the place** where it leaked. The [supply-chain lesson](../03-web-application-security/06_secure_development_and_supply_chain.md) shows this for Git. Deleting the line is not enough, because the history keeps it.

**The prevention:** no keys for the *root user*, the owner of the account, and MFA for it. An alarm for the bill. A secret scan before each commit.

### The public bucket

**What goes wrong:** somebody wants to share one picture quickly and makes the whole bucket public. Nothing breaks, so nobody notices. Here is how it looks in a policy that is attached to the bucket itself. Such a policy has an additional field, `Principal`: *who* is meant.

```json
{
  "Sid": "QuickShare",
  "Effect": "Allow",
  "Principal": "*",
  "Action": "s3:GetObject",
  "Resource": "arn:aws:s3:::foxglove-xrays/*"
}
```

`"Principal": "*"` means everybody in the world, without a login. Read it as an alarm word.

**The repair:** switch on **Block Public Access** for the whole account. It overrules such a policy, also the next one that somebody writes in a hurry. Since April 2023, AWS switches it on for every *new* bucket ([announcement](https://aws.amazon.com/blogs/aws/heads-up-amazon-s3-security-changes-are-coming-in-april-of-2023/)). Older buckets keep what they had, so look at them. Then check the access log: was something downloaded? If patient or customer data was public, treat it as an incident.

**And if something really has to be shared?** Create a link that expires after some minutes (a *presigned URL*), or put a website with a login in front.

**The common pattern:** both failures are silent, both begin with a shortcut, and both are prevented by a default that makes the shortcut impossible.

## 4. Where do the passwords live?

The website needs the password of the database. From worst to best:

| Place | What is wrong or right with it |
|---|---|
| In the code or in the image | everybody with the code or the image has it, forever |
| In an environment variable | not in Git any more; but child processes inherit it, and it can end up in error reports |
| In a file that only the program can read | better; rights can be checked; still a copy on the disk |
| In a **secrets manager** | one central place, encrypted, with rights, a log of each access, and automatic change |
| **No password at all** | the platform gives the program an identity, and a pass that is valid for minutes |

A **secrets manager** is a service that hands out secrets to those who may have them. But the program has to prove who it is. With another password? That would only move the problem. The solution is the last row: the platform knows which program it has started, and vouches for it.

```mermaid
flowchart LR
    P["Cloud platform"] -->|"1. short-lived pass<br/>for the role 'website'"| W["Website"]
    W -->|"2. shows the pass"| S["Secrets<br/>manager"]
    S -->|"3. asks IAM:<br/>may 'website' read this?"| I["IAM policy"]
    S -->|"4. database password"| W
    W -->|"5. login"| D["Database"]
    S -.->|"every access"| L["Log"]
```

**Reading the diagram:** nowhere is a password stored in the code, in the image or on Nora's laptop. If somebody steals the pass, it's worthless after a short time. AWS recommends exactly this in its [IAM best practices](https://docs.aws.amazon.com/IAM/latest/UserGuide/best-practices.html): temporary credentials for people *and* for programs.

The same idea works for a build pipeline. With **OpenID Connect** (OIDC), GitHub vouches for the job, and the cloud gives it an access that ends with the job ([GitHub](https://docs.github.com/en/actions/concepts/security/openid-connect)). So there is no cloud key in the repository settings any more.

One attack belongs here: a program that fetches web addresses for its users can be tricked into asking for the pass at the internal address of the platform. That is SSRF, and [lesson 05 of the web section](../03-web-application-security/05_access_control_ssrf_and_api_security.ipynb) shows the defence.

## 5. How thick is the wall of a container?

A container isn't a small computer. It is a normal process that sees less: **namespaces** hide the other processes, files and networks, and **cgroups** limit memory and processor time. All containers share the kernel of the host with it. A virtual machine has its own kernel, so its wall is thicker.

Three consequences:

- **A flaw in the kernel concerns all containers.** Update the host, not only the images.
- **Root in the container is a powerful user.** Without special settings it has the same user number, 0, as root outside. If the wall has a hole, root comes through as root.
- **Some settings take the wall away.** No flaw is needed then:

| Setting | Why it is dangerous |
|---|---|
| `privileged: true` | access to all devices of the host, almost all limits are gone |
| `/var/run/docker.sock` as a volume | whoever talks to this socket can start new containers with any right; [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Docker_Security_Cheat_Sheet.html) puts it on the same level as root on the host |
| a folder such as `/` or `/etc` as a volume | the container changes the files of the host |
| `network_mode: host` | no network of its own; reaches services that listen only locally |

The same goes for people. On Linux, members of the group `docker` can become root on this computer ([Docker](https://docs.docker.com/engine/install/linux-postinstall/)). In [lesson 02](02_privilege_escalation_and_hardening.ipynb) you would have to put this group on the audit list. **Rootless mode** is an alternative: Docker itself runs as a normal user.

## 6. Weak and hardened, side by side

### The Dockerfile

```dockerfile
# weak
FROM python:latest
WORKDIR /app
COPY . .
ARG DB_PASSWORD
ENV DB_PASSWORD=$DB_PASSWORD
RUN pip install flask gunicorn
CMD gunicorn --bind 0.0.0.0:8080 app:app
```

```dockerfile
# hardened
FROM python:3.14-slim AS build
WORKDIR /app
COPY requirements.txt .
RUN python -m venv /venv && /venv/bin/pip install --no-cache-dir --require-hashes -r requirements.txt

FROM python:3.14-slim
COPY --from=build /venv /venv
WORKDIR /app
COPY app.py ./
COPY templates/ templates/
USER 10001:10001
CMD ["/venv/bin/gunicorn", "--bind", "0.0.0.0:8080", "app:app"]
```

| Weak | What goes wrong | Hardened |
|---|---|---|
| `python:latest` | tomorrow it is another version; a large image with many tools | a fixed version, `slim`; even stricter: with its digest `@sha256:…` |
| `COPY . .` | copies `.env`, `.git` and test data into the image | copy only what is needed, plus a `.dockerignore` |
| password as `ARG` and `ENV` | both stay readable in the finished image ([Docker](https://docs.docker.com/build/building/secrets/)) | comes at run time; for the build itself there are secret mounts |
| `pip install flask` | different packages at each build | list with versions and hashes |
| no `USER` | the website runs as root | user 10001 without rights |

Two stages (`AS build`) mean that tools for building don't come along into the final image. What isn't there can't be misused and needs no updates.

### The compose file

```yaml
# weak.yml
services:
  web:
    build: .
    privileged: true
    ports: ["8080:8080"]
    environment:
      DB_PASSWORD: summer-tea
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
  db:
    image: postgres:latest
    ports: ["5432:5432"]
    environment:
      POSTGRES_PASSWORD: summer-tea
```

```yaml
# strong.yml
services:
  web:
    build: .
    ports: ["127.0.0.1:8080:8080"]          # only this machine; a proxy in front adds HTTPS
    user: "10001:10001"
    read_only: true
    tmpfs: [/tmp]
    cap_drop: [ALL]
    security_opt: ["no-new-privileges:true"]
    mem_limit: 256m
    pids_limit: 100
    networks: [front, back]
    secrets: [db_password]
  db:
    image: postgres:18.7
    security_opt: ["no-new-privileges:true"]
    mem_limit: 512m
    pids_limit: 200
    networks: [back]
    environment:
      POSTGRES_PASSWORD_FILE: /run/secrets/db_password
    secrets: [db_password]
    volumes: ["db_data:/var/lib/postgresql"]

networks:
  front: {}
  back:
    internal: true                          # no way to the internet

secrets:
  db_password:
    file: ./secrets/db_password.txt         # not in Git, not in the image

volumes:
  db_data: {}
```

What the new lines do:

- **`127.0.0.1:`** in front of the port. Without it, Docker opens the port for the whole network. The [documentation](https://docs.docker.com/engine/network/port-publishing/) itself calls this "insecure by default". The database needs no port at all, because `web` reaches it through the network `back`.
- **`read_only`** and **`tmpfs`**: an intruder can't change the program, and the only place for writing is empty after a restart.
- **`cap_drop: [ALL]`** takes away the *capabilities*, the slices of root's power. **`no-new-privileges`** prevents a program with a SUID bit from gaining more.
- **`mem_limit`** and **`pids_limit`**: a bug or an attack can't take the whole host down.
- **`internal: true`**: the database can't call home, not even if it is taken over.
- **`secrets`**: the password appears as a file under `/run/secrets/`. The user 10001 must be allowed to read it, so test this.

The database has no `cap_drop: [ALL]`. The official image starts as root, prepares its folder and then switches to a normal user, and for this it needs a few capabilities. Hardening means: take away as much as possible, then *test that it still works*.

### A test that fails for the weak file

As in [lesson 02](02_privilege_escalation_and_hardening.ipynb), we turn the rules into a program. It reads compose files with the package PyYAML:

```python
import sys, yaml


def findings(compose):
    found = []
    for name, s in compose["services"].items():
        def note(text):
            found.append(f"{name}: {text}")

        if s.get("privileged"):
            note("privileged, almost no wall left")
        if any("docker.sock" in str(v) for v in s.get("volumes", [])):
            note("Docker socket inside, that is root on the host")
        for port in s.get("ports", []):
            if not str(port).startswith("127.0.0.1:"):
                note(f"port {port} is open for everybody")
        for key, value in s.get("environment", {}).items():
            if "PASSWORD" in key and not key.endswith("_FILE"):
                note(f"{key} is written in the file")
        if "no-new-privileges:true" not in s.get("security_opt", []):
            note("a program may gain more rights")
        if "mem_limit" not in s or "pids_limit" not in s:
            note("no limits for memory or processes")
        if s.get("image", "x:1").endswith(":latest"):
            note("version 'latest' changes without notice")
    return found


for file in sys.argv[1:]:
    with open(file, encoding="utf-8") as f:
        result = findings(yaml.safe_load(f))
    print(f"{file}: {len(result)} findings")
    for line in result:
        print("  -", line)
```

`python check.py weak.yml strong.yml` prints:

```text
weak.yml: 11 findings
  - web: privileged, almost no wall left
  - web: Docker socket inside, that is root on the host
  - web: port 8080:8080 is open for everybody
  - web: DB_PASSWORD is written in the file
  - web: a program may gain more rights
  - web: no limits for memory or processes
  - db: port 5432:5432 is open for everybody
  - db: POSTGRES_PASSWORD is written in the file
  - db: a program may gain more rights
  - db: no limits for memory or processes
  - db: version 'latest' changes without notice
strong.yml: 0 findings
```

**What just happened:** fifteen lines of YAML contain eleven findings, and it would have worked on the first day. "It works" is no proof of safety. The check itself is small. It understands only one way of writing each setting, and it doesn't look into the image. Real tools such as [Trivy](https://trivy.dev/) know hundreds of rules.

**A real example in this repository:** the [security labs](../../docker/security-labs/README.md) use the same settings: an internal network, `cap_drop: [ALL]`, `no-new-privileges`, limits, and `127.0.0.1` for the only open port. Read the compose file there and find each line.

## 7. What is inside the image?

An image contains a small Linux with many packages that you never chose. An **image scanner** makes a list of them and compares it with databases of known flaws. You also get the list itself, the **SBOM** (*software bill of materials*). Common tools are Trivy and [Docker Scout](https://docs.docker.com/scout/).

The first scan is usually a shock: a hundred findings. Don't start at the top of the list. Ask in this order:

1. **Is there a fixed version?** Then build the image again with a fresh base. This often removes most of the list, without any thinking.
2. **Is the package needed at all?** A smaller base image has fewer packages and fewer findings.
3. **Is the flaw being exploited, and can it be reached?** A flaw in a program that your website never starts can wait a little.

Two more habits. **Build again every week**, even if your code hasn't changed, because an old image collects flaws while it sits there. And **scan what is running**, not only what is being built. The scanner itself is also a program with access to your build, so give it no secrets.

What a scanner can't see: errors in your own logic, too many rights in the cloud, and flaws that nobody has published yet.

## 8. Kubernetes in five safety settings

**Kubernetes** runs containers on many computers. You describe what you want ("three copies of the website"), and it takes care of it. Version 1.38 appeared on 16 December 2026. Five words are enough here: a **node** is one computer, a **pod** is one or more containers that belong together, a **namespace** is a department inside the cluster (not the Linux kind from section 5), a **service account** is the identity of a program, and the **API server** is the front desk through which every order goes.

```mermaid
flowchart TD
    N["Nora"] -->|"login, RBAC"| A["API server"]
    A --> E["Memory of the cluster<br/>(etcd), contains Secrets"]
    A -->|"orders"| K1["Node 1"]
    A -->|"orders"| K2["Node 2"]
    K1 --> P1["Pod: website"]
    K2 --> P2["Pod: database"]
    P1 -->|"allowed by<br/>network policy"| P2
```

**Reading the diagram:** whoever controls the API server controls everything. That is why it doesn't belong on the open internet, and why the rights of programs *towards the API server* matter.

A new cluster is made to be easy, not to be tight. These are the first five things to change:

| # | What is loose at the beginning | What you set |
|---|---|---|
| 1 | a pod may ask for dangerous settings | **Pod Security Standards**, level `restricted`, per namespace |
| 2 | every pod can talk to every pod | a **network policy** that forbids everything, then single permissions |
| 3 | people and programs get wide roles "for now" | **RBAC** with small roles; nobody works daily as `cluster-admin` |
| 4 | each pod receives a token for the API server | switch it off if the program doesn't need it |
| 5 | Secrets are stored without encryption by default | encryption for etcd, or an external secrets manager |

This is how 1, 2 and 4 look for the website. You'll recognise the settings from the compose file:

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: clinic
  labels:
    pod-security.kubernetes.io/enforce: restricted
---
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: nothing-by-default
  namespace: clinic
spec:
  podSelector: {}                      # all pods of this namespace
  policyTypes: [Ingress, Egress]       # nothing in, nothing out
---
apiVersion: v1
kind: Pod
metadata:
  name: website
  namespace: clinic
spec:
  automountServiceAccountToken: false
  securityContext:
    runAsNonRoot: true
    runAsUser: 10001
    seccompProfile: {type: RuntimeDefault}
  containers:
    - name: web
      image: registry.example/foxglove/web:1.4.2
      securityContext:
        allowPrivilegeEscalation: false
        readOnlyRootFilesystem: true
        capabilities: {drop: [ALL]}
      resources:
        limits: {memory: 256Mi, cpu: 500m}
```

After the policy `nothing-by-default`, nothing works any more, not even the lookup of names. That is intended. Now you add one policy per needed connection, and in the end you have a list of all connections. Two warnings: a network policy only has an effect if the network plugin of the cluster supports it. And in real life you'd use a *Deployment*, which replaces broken pods, instead of a single pod.

**Base64 isn't encryption.** A Kubernetes Secret looks unreadable, for example `c3VtbWVyLXRlYQ==`. One command shows the content, without any key:

```bash
echo 'c3VtbWVyLXRlYQ==' | base64 -d
```

```text
summer-tea
```

So never commit such a file to Git. And note a trap in the [RBAC advice](https://kubernetes.io/docs/concepts/security/rbac-good-practices/) of the project: the right to *list* Secrets is enough to read all of them, and the right to *create pods* reaches the Secrets of the namespace, too.

**Do you need Kubernetes at all?** For one website and one database, no. A managed platform or one compose file has fewer parts that can be wrong. The safest component is the one that you don't run.

## Visualize it

The same hole in the website, once with the weak files and once with the hardened ones. The attacker can run commands in the web container. How far do they get?

```mermaid
flowchart TD
    H["Hole in the website"] --> W1["Weak container"]
    H --> S1["Hardened container"]
    W1 -->|"Docker socket,<br/>privileged"| W2["Root on the host"]
    W1 -->|"policy s3:*"| W3["All buckets,<br/>also the backups"]
    W1 -->|"password in<br/>environment"| W4["Database"]
    W2 --> W5["Everything on<br/>this computer"]
    S1 -->|"no capabilities,<br/>read-only"| S2["Stays inside"]
    S1 -->|"policy: read<br/>one folder"| S3["Public pictures<br/>of the website"]
    S1 -->|"secret file"| S4["Database, with<br/>the website's rights"]
```

**Reading the diagram:** the hole is the same, and it is bad in both cases. On the right, the database is *still* reachable, because the website needs it to work. So hardening doesn't replace the repair of the hole, and the database account of the website should have small rights, too. But on the left, the clinic loses its computer *and* its backups. That difference was made by about twenty lines of text.

## Common mistakes

- **"The provider takes care of security."** Of its part. Rights, public access and copies of your data are always your part.
- **`"Action": "*"` "only until it works".** It works, and nobody ever comes back. Start small and add.
- **Cleaning Git before deactivating the key.** Every minute counts for the key, not for the history.
- **One cloud account for everything.** Put tests, the website and the backups into separate accounts. Then one mistake doesn't reach all three.
- **Mounting the Docker socket because a tool asks for it.** It is root on the host. Look for a tool that doesn't need it.
- **Publishing a database port "for debugging".** Bind it to `127.0.0.1`, or use an SSH tunnel.
- **Scanning once.** New flaws are published daily for old images. Scan regularly and build again.
- **Treating base64 as protection.** It is another way of writing, like capital letters.

## Interview corner

**Q1. Explain the shared responsibility model with an example.**

<details><summary>Answer</summary>

The provider protects the infrastructure: buildings, hardware, the base services. The customer protects what they put on it: rights, configuration, data. The border moves. With a rented server I install the updates of the operating system, with a managed platform the provider does it. Accounts, public access and my data always stay with me. A public bucket is therefore the customer's mistake.
</details>

**Q2. How does AWS decide whether a request is allowed?**

<details><summary>Answer</summary>

By default everything is refused. If a matching policy says Allow, the request is allowed, unless any matching policy says Deny. An explicit Deny always wins. In an organisation there are additional limits, such as service control policies, which must also permit it. So I check: is there a Deny, is there an Allow, and is there a limit above?
</details>

**Q3. A colleague has pushed an access key to a public repository. What do you do?**

<details><summary>Answer</summary>

Deactivate the key at once. Then read the log: what was done with it, from where, in which regions? Look for new users, keys and servers. Undo what I find, and inform the responsible person, because it's an incident. Then replace the key, if possible with a role and temporary credentials. Cleaning the Git history comes last. And no blame, so that the next colleague reports it just as fast.
</details>

**Q4. Is a container as well isolated as a virtual machine?**

<details><summary>Answer</summary>

No. Containers share the kernel of the host, and namespaces and cgroups separate them. A flaw in the kernel or a loose setting (`privileged`, the Docker socket) can open the way to the host. A virtual machine has its own kernel, so an attacker also has to break the hypervisor. For code that I don't trust, I'd use virtual machines or a sandbox with its own kernel. For my own services, a hardened container is usually fine.
</details>

**Q5. Name five measures to harden a container.**

<details><summary>Answer</summary>

Run as a normal user. Drop all capabilities and set `no-new-privileges`. Use a read-only file system with a small temporary folder. Set limits for memory and processes. Use a small base image with a fixed version that is scanned and built again regularly. In addition: no socket, no secrets in the image, ports only where needed. Then test that the service still works.
</details>

## Exercises

### Exercise 1 — whose job? (easy)

Say for each case who is responsible, the provider or the customer, and why:

1. A hard disk in the data centre is thrown away without being erased.
2. A rented server has not been updated for eight months.
3. An employee who left still has access to the finished accounting software in the cloud.
4. A managed database runs an old version, although the provider offers an update button.

<details><summary>Solution</summary>

1. **Provider.** Hardware is its part in every model.
2. **Customer.** With a rented server (IaaS), the operating system belongs to the customer.
3. **Customer.** Accounts and rights always do, also with finished software. An exit checklist prevents this.
4. **Both, so read the contract.** The provider makes the update available and installs small ones. The jump to a new major version is usually a decision of the customer, because it can break their program.
</details>

### Exercise 2 — find the error in the policy (medium)

The backup program should write new files into `foxglove-backups`, and never delete anything. Is this policy right? Find two problems, and write a better version.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {"Effect": "Allow", "Action": ["s3:PutObject", "s3:Delete*"], "Resource": "arn:aws:s3:::foxglove-*/*"}
  ]
}
```

<details><summary>Solution</summary>

**Problem 1:** `s3:Delete*` allows deleting. **Problem 2:** `foxglove-*/*` fits every bucket whose name begins with `foxglove-`, so also the X-ray pictures.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {"Effect": "Allow", "Action": "s3:PutObject", "Resource": "arn:aws:s3:::foxglove-backups/*"},
    {"Effect": "Deny", "Action": "s3:Delete*", "Resource": ["arn:aws:s3:::foxglove-backups", "arn:aws:s3:::foxglove-backups/*"]}
  ]
}
```

One risk is left: `PutObject` can **overwrite** an old copy with a new file of the same name. The policy can't prevent that. For this you need *versioning* or a time lock on the bucket ([lesson 04](04_malware_and_ransomware.md): "out of reach").
</details>

### Exercise 3 — an alarm for public buckets (medium)

Write `public_statements(policy)`. It returns the `Sid` of each statement that lets **everybody** in: `Effect` is `Allow`, `Principal` is `"*"` or `{"AWS": "*"}`, and there is no `Condition`. A statement without a `Sid` is reported as `"(no name)"`.

<details><summary>Solution</summary>

```python
def public_statements(policy):
    return [s.get("Sid", "(no name)") for s in policy["Statement"]
            if s["Effect"] == "Allow" and s.get("Principal") in ("*", {"AWS": "*"}) and "Condition" not in s]


test = {"Statement": [
    {"Sid": "QuickShare", "Effect": "Allow", "Principal": "*", "Action": "s3:GetObject", "Resource": "*"},
    {"Sid": "Website", "Effect": "Allow", "Principal": {"AWS": "arn:aws:iam::111122223333:role/website"},
     "Action": "s3:GetObject", "Resource": "*"},
    {"Sid": "OnlyHttps", "Effect": "Deny", "Principal": "*", "Action": "s3:*", "Resource": "*"},
    {"Effect": "Allow", "Principal": {"AWS": "*"}, "Action": "s3:ListBucket", "Resource": "*"},
]}
print(public_statements(test))
```

```text
['QuickShare', '(no name)']
```

A Deny for everybody is good, not bad, so `OnlyHttps` isn't reported. **The limit:** a statement with a condition may still be public, if the condition is weak. And `{"AWS": ["*"]}`, written as a list, is missed. The provider's own check knows all of these forms, so use it. Ours shows what it looks for.
</details>

### Exercise 4 — the notebook server (hard)

A data team runs this on a rented server with a public address:

```yaml
services:
  notebook:
    image: jupyter-team:latest
    user: root
    ports: ["8888:8888"]
    command: start-notebook --no-password
    environment:
      CLOUD_KEY: YOUR_API_KEY
    volumes:
      - /:/host
```

List what an unknown visitor can do. Then write a better version, and name two things that no compose file can solve.

<details><summary>Solution</summary>

**What a visitor can do:** open the page, because the port is open for the whole internet and there is no password. A notebook runs any code, *that is its purpose*. As root with `/` of the host as a volume, they can change every file of the server, for example add their own SSH key. And they can read the cloud key and use it from home.

```yaml
services:
  notebook:
    image: jupyter-team:2026.12
    user: "10001:10001"
    ports: ["127.0.0.1:8888:8888"]      # reached through an SSH tunnel or a VPN
    cap_drop: [ALL]
    security_opt: ["no-new-privileges:true"]
    mem_limit: 8g
    pids_limit: 512
    volumes:
      - ./work:/home/team/work          # one folder instead of the whole disk
```

The command without a password is gone, so the notebook asks for its token again. The cloud key is gone, too. The rented server gets an *identity* with the right to read one bucket.

**What compose can't solve:** (1) The rights of this identity are set in IAM. (2) The old key was reachable, so it must be deactivated and the log must be checked. Also good answers: updates of the host, and whoever may use the notebook can still run code inside, so its data and its network access should be small.
</details>

## Recap

- The provider protects its part. Accounts, rights, public access and your data are always yours.
- A policy says who may do what with which thing. Without an Allow the answer is no, and a Deny always wins.
- Leaked keys: deactivate first, then read the log, then clean up. Public buckets: block them for the whole account.
- The best secret is one that doesn't exist: an identity with a pass for minutes.
- Containers share the kernel. `privileged`, the Docker socket and folders of the host take the wall away.
- Normal user, no capabilities, read-only, limits, internal network, fixed versions. Then test that it still works.
- Kubernetes begins loose: set pod security, network policies, small roles, no needless tokens, and encryption for Secrets.

## Go deeper

- [AWS — Security best practices in IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/best-practices.html) — one page, and most of it is valid for every provider.
- [OWASP — Docker Security Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Docker_Security_Cheat_Sheet.html) — the settings of section 6 as numbered rules, with reasons.
- [Docker — Docker Engine security](https://docs.docker.com/engine/security/) — what namespaces, cgroups and capabilities do, and why access to Docker means root.
- [OWASP — Secrets Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html) — rotation, logs, and what to do when a secret leaks.
- [NIST SP 800-190 — Application Container Security Guide](https://csrc.nist.gov/pubs/sp/800/190/final) — from 2017, still a good list of risks for image, registry and host.
- [Kubernetes — Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/) — what exactly the levels *baseline* and *restricted* forbid.
- [NSA and CISA — Kubernetes Hardening Guidance](https://media.defense.gov/2022/Aug/29/2003066362/-1/-1/0/CTR_KUBERNETES_HARDENING_GUIDANCE_1.2_20220829.PDF) — the long version of section 8, version 1.2 of August 2022.

**Next:** [05-defensive-operations · lesson 01 — Logging and monitoring](../05-defensive-operations/01_logging_and_monitoring.ipynb).
