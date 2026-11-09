# Design {{TITLE}}

**10 · System design › Case studies** · ~60 min · Level: {{LEVEL}} · Prerequisites: {{PREREQ}} · updated: {{DATE}}

## What you'll learn

- how to scope {{TITLE}} in an interview
- the core design and its main trade-offs
- the deep dives interviewers usually push on

## Big picture

What the system does for users, and what makes it hard at scale.

## 1. Requirements

**Functional:** …

**Non-functional:** availability, latency, consistency, durability, scale targets.

**Out of scope:** …

## 2. Back-of-the-envelope estimates

| Quantity | Estimate | How |
|---|---|---|
| Daily active users | … | assumption |
| Writes per second | … | … |
| Reads per second | … | read:write ratio … |
| Storage per year | … | … |

## 3. API

```http
POST /v1/…
GET  /v1/…
```

## 4. Data model

```mermaid
erDiagram
    ENTITY_A ||--o{ ENTITY_B : has
```

## 5. High-level design

```mermaid
flowchart LR
    C[Client] --> LB[Load balancer] --> S[Service] --> DB[(Database)]
    S --> Cache[(Cache)]
```

Walk through one request end to end.

## 6. Deep dives

### 6.1 …

## 7. Trade-offs and bottlenecks

| Decision | Option A | Option B | Choice and why |
|---|---|---|---|

## Common mistakes

- …

## Interview corner

**Q: How would this change at 10× traffic?**

<details><summary>Answer</summary>

…
</details>

## Exercises

### Exercise 1 — variation (medium)

<details><summary>Solution</summary>

…
</details>

### Exercise 2 — …

<details><summary>Solution</summary>

…
</details>

### Exercise 3 — …

<details><summary>Solution</summary>

…
</details>

## Recap

- …

## Go deeper

- [Reference design](https://example.com) — …
- [Engineering blog post](https://example.com) — …
- [Paper or book chapter](https://example.com) — …
