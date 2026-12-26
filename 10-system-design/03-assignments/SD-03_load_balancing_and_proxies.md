# SD-03 · Design the front door of a telemedicine platform

**Lesson:** [03 — Load balancing and proxies](../01-fundamentals/03_load_balancing_and_proxies.md) · ~45 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** Patients talk to doctors by video on this platform. The video itself flows directly between the participants. You design **everything that receives traffic** before it reaches the application code. Four kinds of traffic arrive at peak:

| Traffic | Load | Character |
|---|---|---|
| API of the web and mobile apps | 4,500 requests/s | short, about 50 ms each |
| Upload of medical images | 20 per second, 50 MB each on average, up to 200 MB | long and heavy |
| Live connections (WebSockets) for "the doctor is ready" and chat | 120,000 open at the same time | open for up to 40 minutes, few messages |
| API for 40 partner hospitals | 300 requests/s together | keys and quotas; one partner sometimes sends 10 × its share by mistake |

There are two regions, Europe and South America. The law requires that a patient's data stays in the **patient's home region**, even while the patient travels. The team deploys 10 times a day.

Targets:
- A dead server is noticed and avoided within **10 seconds**.
- **No live connection is lost without need**, and no request fails because of a deployment.
- Availability of the entrance: 99.99 %. Assume that one zone may fail.

**Deliver:**
- one diagram of the entrance in one region, and the way a user reaches the right region;
- layer 4 or layer 7 for each kind of traffic, with a reason;
- balancing algorithm, health check and timeouts for each group of servers;
- the number of API servers and of connection servers;
- the procedure of a deployment, for both groups;
- what a single misbehaving partner can and cannot do.

**Rubric — a strong answer:**

- [ ] Treats the four kinds of traffic differently instead of sending everything through one group of servers.
- [ ] Notices that uploads need about 8 Gbit/s and keeps them away from the API servers.
- [ ] Chooses the region by the patient's **home**, not by the nearest location.
- [ ] Sizes both groups so that the loss of one zone is covered.
- [ ] Defines health checks with interval and threshold that meet the 10 seconds, and does not let a database problem remove all servers.
- [ ] Explains draining for short requests and for connections of 40 minutes.
- [ ] Prevents a wave of reconnecting clients after a failure or deployment.
- [ ] Places quotas per partner before the application, and limits the damage to that partner.
- [ ] Says why the load balancer itself is not a single point of failure.

**Hints**

<details><summary>Hint 1</summary>

20 uploads per second × 50 MB: how many Gbit/s is that? Does the application need to see these bytes, or only to know that the file has arrived?
</details>

<details><summary>Hint 2</summary>

If each deployment restarts all connection servers, how many reconnects do 10 deployments a day cause? How often does the code that only *holds* connections really change?
</details>

<details><summary>Hint 3</summary>

A patient from Brazil spends a holiday in Spain. What does DNS-based routing by location do? At which moment do you know the patient's home region?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Region.** Two host names, `eu.…` and `sa.…`. A small, global sign-in service holds only the account name and the home region, and tells the app which name to use from then on. Routing by location would send the travelling patient to the wrong region.
2. **Entrance per region.** A managed layer 7 balancer with addresses in three zones terminates TLS and routes by host and path: `/api` to the API servers, `/live` to the connection servers, the partner host name to an API gateway. Being managed and present in every zone, it is not a single point of failure.
3. **Uploads.** 20 × 50 MB × 8 = **8 Gbit/s**. The API server checks the rights and returns a **signed upload link**, valid for a few minutes. The app sends the file directly to object storage in the same region, in parts, so that an interrupted upload continues. The API sees two tiny requests per upload.
4. **API servers.** 4,500 ÷ 600 = 7.5 → 8 needed. Three zones: **12 servers**, 4 per zone; after losing a zone 8 remain. Algorithm: least requests with two random choices. Requests time out after a few seconds.
5. **Connection servers.** Assume 20,000 connections each (a cautious start, to be measured; servers that only hold connections can carry far more). 120,000 ÷ 20,000 = 6 needed → **9 servers**, 3 per zone. Algorithm: least *connections*, because the number of open connections is the load here. Idle timeout longer than the heartbeat: heartbeat every 30 s, timeout 90 s.
6. **Health check.** Every 4 seconds, 2 failures → out after about 8 seconds. It tests the process itself, not the database. Dependencies are watched by monitoring. If more than half of the servers seem ill, the balancer ignores the checks and uses all (fail open).
7. **Deploying the API.** One server after the other: stop new requests, wait up to 30 seconds for open ones, replace, check, slow start.
8. **Deploying the connection servers.** Restarting all of them 10 times a day would cause 120,000 × 10 = **1.2 million reconnects**. So keep this layer thin and separate: it only holds connections and forwards messages, and it changes perhaps once a month. For that deployment, drain for 45 minutes, longer than a consultation.
9. **Reconnect wave.** If a server dies, 20,000 clients reconnect. Each waits a random time between 0 and 30 seconds: about **670 per second** instead of 20,000 at once. The app fetches missed messages after reconnecting.
10. **Partners.** The gateway checks the key and counts requests per partner. Above the quota it answers `429 Too Many Requests` at once. The partner traffic has its own small group of servers, so even an error in the quota cannot slow down patients.
11. **Trade-offs.** Two entrances (gateway and balancer) cost a little latency and work, but separate partners from patients. Signed links are cheap, but the virus scan must run after the upload, before anybody opens the file. Layer 7 everywhere is simpler than an additional layer 4 balancer; switch if the TLS load or the number of connections makes the managed balancer too expensive.
</details>

**More practice:**

- [Google SRE book — load balancing in the datacenter](https://sre.google/sre-book/load-balancing-datacenter/) — draining, uneven requests and weighted algorithms at a large scale.
- [AWS Builders' Library — implementing health checks](https://aws.amazon.com/builders-library/implementing-health-checks/) — what to check, what not to check, and when to ignore the result.
- [Envoy documentation — load balancing overview](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/upstream/load_balancing/load_balancing) — a tour of the options of a modern proxy.
