<!-- kb_id: ml-mlops-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — MLOps Lite

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for MLOps Lite.

### Q1. What is MLOps?
**Level:** Basic  
**Tags:** mlops

**Terms to know:**
- **MLOps:** Practices to productionize and operate ML reliably.

**Answer:**
Like DevOps for models: version data/code/models, deploy safely, monitor, retrain.

**Example:**
MLflow tracking + CI

**Self-check:** Name three MLOps concerns.

### Q2. Experiment tracking?
**Level:** Intermediate  
**Tags:** tracking

**Terms to know:**
- **Run:** One training experiment record.

**Answer:**
Log params, metrics, artifacts, git commit, data version so you can reproduce winners.

**Example:**
lr=0.01 auc=0.81

**Self-check:** What happens without tracking?

### Q3. Model registry?
**Level:** Intermediate  
**Tags:** registry

**Terms to know:**
- **Stage:** Lifecycle label like Staging/Production.

**Answer:**
Central versioned models with approvals and rollback.

**Example:**
promote build 42 to prod

**Self-check:** Why not copy pickle to a random folder?

### Q4. Data drift vs concept drift?
**Level:** Intermediate  
**Tags:** drift

**Terms to know:**
- **Data drift:** Input distribution changes.
- **Concept drift:** P(y|x) changes.

**Answer:**
Both hurt models; need monitoring and retrain policy.

**Example:**
new user mix after launch in new country

**Self-check:** How detect?

### Q5. Canary deploy?
**Level:** Advanced  
**Tags:** deploy

**Terms to know:**
- **Canary:** Send small % traffic to new model first.

**Answer:**
Limits blast radius; compare metrics before full rollout.

**Example:**
5% traffic

**Self-check:** Shadow deploy difference?

### Q6. Feature parity?
**Level:** Advanced  
**Tags:** skew

**Terms to know:**
- **Parity:** Offline and online features match.

**Answer:**
Share libraries/definitions; monitor feature distributions in prod.

**Example:**
same transformer code

**Self-check:** Symptom of skew?

### Q7. When retrain?
**Level:** Intermediate  
**Tags:** retrain

**Terms to know:**
- **Schedule:** Time-based retrain.
- **Trigger:** Metric/drift-based retrain.

**Answer:**
Combine calendar jobs with drift/performance alerts—not only vibes.

**Example:**
weekly + alert if AUC drops

**Self-check:** Cost of too-frequent retrain?

### Q8. Rollback plan?
**Level:** Basic  
**Tags:** ops

**Terms to know:**
- **Rollback:** Revert to previous model version.

**Answer:**
Always keep previous champion ready; define kill criteria.

**Example:**
auto revert if error rate spikes

**Self-check:** What to store for rollback?

### Q9. Batch vs online scoring?
**Level:** Intermediate  
**Tags:** serving

**Terms to know:**
- **Batch:** Score many rows offline.
- **Online:** Score per request with latency SLO.

**Answer:**
Choose by latency needs and freshness.

**Example:**
nightly churn scores vs fraud at checkout

**Self-check:** Hybrid?

### Q10. Ownership in MLOps?
**Level:** Advanced  
**Tags:** org

**Terms to know:**
- **Oncall:** Person responsible for incidents.

**Answer:**
Clarify who owns data, model, service, and metrics—or incidents stall.

**Example:**
RACI chart

**Self-check:** What's a model SEV?

