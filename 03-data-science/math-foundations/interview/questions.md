<!-- kb_id: ds-math-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Math Foundations

**Style:** beginner-detailed · **Count:** 10

Probability, stats, A/B testing.

### Q1. Mean vs median?
**Level:** Basic  
**Tags:** stats

**Terms to know:**
- **Mean:** Average.
- **Median:** 50th percentile.

**Answer:**
Median resists outliers; mean uses all mass—pick based on skew and goal.

**Example:**
income distribution → median

**Self-check:** When mean OK?

### Q2. Variance / std?
**Level:** Basic  
**Tags:** var

**Terms to know:**
- **Variance:** Average squared deviation.
- **Std:** Sqrt(variance), same units as data.

**Answer:**
Spread measures; std nicer for interpretation.

**Example:**
heights σ≈7cm

**Self-check:** Population vs sample variance?

### Q3. p-value meaning?
**Level:** Intermediate  
**Tags:** ptest

**Terms to know:**
- **p-value:** Prob of data as extreme under null.
- **Null hypothesis:** Baseline 'no effect' claim.

**Answer:**
Low p ≠ practical importance; not P(null true). Always check effect size and design.

**Example:**
p=0.03 A/B

**Self-check:** Multiple testing issue?

### Q4. Type I vs Type II?
**Level:** Intermediate  
**Tags:** errors

**Terms to know:**
- **Type I:** False positive (reject true null).
- **Type II:** False negative (miss real effect).

**Answer:**
α controls Type I; power = 1−β. Tradeoffs in sample size planning.

**Example:**
α=0.05

**Self-check:** How raise power?

### Q5. Confidence interval?
**Level:** Intermediate  
**Tags:** ci

**Terms to know:**
- **CI:** Range of plausible parameter values under a procedure.

**Answer:**
95% CI ≠ 95% chance the true value is inside this realized interval—frequentist coverage statement.

**Example:**
lift 2% ± 0.5%

**Self-check:** Narrow CI needs?

### Q6. Bayes vs frequentist intuition?
**Level:** Advanced  
**Tags:** bayes

**Terms to know:**
- **Prior:** Belief before data.
- **Posterior:** Updated belief after data.

**Answer:**
Bayes updates beliefs with likelihood; frequentist focuses on long-run error rates of procedures.

**Example:**
A/B with strong prior

**Self-check:** When prior hurts?

### Q7. Central Limit Theorem?
**Level:** Intermediate  
**Tags:** clt

**Terms to know:**
- **CLT:** Sample means tend toward Normal as n grows.

**Answer:**
Justifies many CI/tests for means even if raw data aren't Normal (with caveats).

**Example:**
n=1000 click rates

**Self-check:** When CLT weak?

### Q8. Correlation vs causation?
**Level:** Basic  
**Tags:** causal

**Terms to know:**
- **Confounder:** Common cause of X and Y.

**Answer:**
Correlation alone doesn't prove cause—need design/experiments/causal methods.

**Example:**
ice cream vs drownings

**Self-check:** RCT role?

### Q9. A/B test pitfalls?
**Level:** Advanced  
**Tags:** ab

**Terms to know:**
- **Peeking:** Checking early and stopping biasedly.
- **SRM:** Sample ratio mismatch.

**Answer:**
Pre-register metric/window; correct peeking; check SRM; segment carefully; don't ship on noise.

**Example:**
primary metric + guardrails

**Self-check:** Novelty effect?

### Q10. Bias-variance tradeoff?
**Level:** Intermediate  
**Tags:** ml

**Terms to know:**
- **Bias:** Systematic error from model assumptions.
- **Variance:** Sensitivity to training sample.

**Answer:**
Underfit high bias; overfit high variance—regularize/complexity to balance.

**Example:**
deep tree vs stump

**Self-check:** How diagnose?

