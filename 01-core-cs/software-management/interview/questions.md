<!-- kb_id: cs-sm-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Software Management

**Style:** beginner-detailed · **Count:** 10

Agile, git, testing, CI/CD.

### Q1. Scrum vs Kanban?
**Level:** Basic  
**Tags:** agile

**Terms to know:**
- **Scrum:** Time-boxed sprints with ceremonies.
- **Kanban:** Continuous flow with WIP limits.

**Answer:**
Scrum plans in sprints; Kanban optimizes flow. Pick based on interrupt rate and planning needs.

**Example:**
support team → Kanban

**Self-check:** What is WIP?

### Q2. Definition of Done?
**Level:** Basic  
**Tags:** quality

**Terms to know:**
- **DoD:** Shared checklist before work is 'finished'.

**Answer:**
Tests, review, docs, deployed to agreed env—prevents 'almost done' ambiguity.

**Example:**
PR merged + CI green + staging verified

**Self-check:** Why teams fight without DoD?

### Q3. Testing pyramid?
**Level:** Intermediate  
**Tags:** test

**Terms to know:**
- **Unit test:** Small fast test of one piece.

**Answer:**
Many unit, fewer integration, few e2e—balance speed and confidence.

**Example:**
pure transform unit tests

**Self-check:** What to unit test in ETL?

### Q4. Good PR traits?
**Level:** Intermediate  
**Tags:** git

**Terms to know:**
- **PR:** Pull/Merge request for review.

**Answer:**
Small, clear why, tests, no secrets, CI green, kind review culture.

**Example:**
200-line focused PR

**Self-check:** How split a huge change?

### Q5. CI vs CD?
**Level:** Intermediate  
**Tags:** cicd

**Terms to know:**
- **CI:** Continuous Integration—auto test on integrate.
- **CD:** Continuous Delivery/Deployment to environments.

**Answer:**
CI catches breaks early; CD automates release path with gates.

**Example:**
GitHub Actions on PR

**Self-check:** Canary release?

### Q6. Feature flags?
**Level:** Advanced  
**Tags:** flags

**Terms to know:**
- **Feature flag:** Toggle behavior without redeploying.

**Answer:**
Decouple deploy from release; targeted rollout; kill switch; avoid flag debt.

**Example:**
show_new_checkout=true for 5%

**Self-check:** Flag debt meaning?

### Q7. Technical debt?
**Level:** Intermediate  
**Tags:** debt

**Terms to know:**
- **Tech debt:** Shortcuts that cost future speed.

**Answer:**
Track and pay down intentionally; not all debt is bad if conscious.

**Example:**
skip tests to ship then schedule fix

**Self-check:** When rewrite vs refactor?

### Q8. Blameless postmortem?
**Level:** Advanced  
**Tags:** incident

**Terms to know:**
- **Postmortem:** Incident review document.

**Answer:**
Focus on systemic fixes not blame—improves safety culture and learning.

**Example:**
SEV2 outage writeup

**Self-check:** What must action items have?

### Q9. Semantic versioning?
**Level:** Basic  
**Tags:** semver

**Terms to know:**
- **SemVer:** MAJOR.MINOR.PATCH versioning rules.

**Answer:**
Breaking → major; feature → minor; fix → patch. Helps consumers.

**Example:**
1.4.2 → 2.0.0 for breaking API

**Self-check:** For ML models?

### Q10. Data contracts?
**Level:** Advanced  
**Tags:** data

**Terms to know:**
- **Data contract:** Agreed schema/SLA between producer and consumer.

**Answer:**
Break detection in CI; prevents silent dashboard/model failures.

**Example:**
orders.amount must be numeric

**Self-check:** Who owns a contract?

