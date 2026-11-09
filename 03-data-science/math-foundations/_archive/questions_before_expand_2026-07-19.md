<!-- kb_id: ds-math-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Math & Stats

**Style:** beginner-detailed · **Count:** 5

Probability, testing, A/B — explained from zero.

### Q1. What is a p-value? (Assume I don't know stats jargon.)
**Level:** Intermediate  
**Tags:** hypothesis

**Terms to know:**
- **Hypothesis test:** A procedure to decide if data is surprising under a default assumption.
- **Null hypothesis (H0):** The default claim, often 'no difference' or 'no effect'.
- **p-value:** The probability of seeing results at least as extreme as yours if H0 were true.

**Answer:**
Imagine you assume 'drug does nothing' (H0). You run an experiment and see a big improvement. The p-value asks: if the drug truly did nothing, how often would random chance produce a result this large or larger? A small p-value means 'this would be rare under H0,' so we question H0. It is NOT the probability that H0 is true, and NOT the probability you made a mistake in isolation. Also, statistical significance ≠ practical importance.

**Example:**
p=0.03 means: under H0, there's about a 3% chance of data this extreme. It does not mean '97% chance the drug works.'

**Self-check:** State two common misinterpretations of p-values.

### Q2. Explain an A/B test from scratch.
**Level:** Intermediate  
**Tags:** ab

**Terms to know:**
- **A/B test:** Randomized experiment comparing variant A vs B on a metric.
- **Randomization:** Assigning users by chance so groups are comparable on average.
- **Guardrail metric:** Secondary metric that must not degrade while you optimize the primary.

**Answer:**
You randomly show some users the old experience (A) and others the new (B). Because assignment is random, differences in the outcome metric are attributable to the change (plus noise). You need enough sample size (power), a pre-registered primary metric, and awareness of pitfalls: peeking at results early, testing too many things, broken traffic splits (SRM), and users influencing each other.

**Example:**
Test a new checkout button color; primary metric = purchase rate; guardrail = page load time / refund rate.

**Self-check:** Why is peeking at p-values every hour dangerous?

### Q3. Mean vs median — when prefer median?
**Level:** Basic  
**Tags:** descriptive

**Terms to know:**
- **Mean:** Arithmetic average — sum divided by count.
- **Median:** Middle value when data is sorted.
- **Outlier:** An extreme value far from most data.

**Answer:**
The mean uses every value, so a few huge numbers can drag it. The median is the middle—robust to outliers and skew. For income, house prices, or latency, median (or percentiles) often tells a better 'typical' story. Means still matter for totals (total revenue = mean×count).

**Example:**
Salaries [30, 32, 31, 33, 1000]: mean pulled up; median stays near 32.

**Self-check:** Which would you report for API latency SLOs and why?

### Q4. Explain Bayes’ theorem intuitively.
**Level:** Intermediate  
**Tags:** bayes

**Terms to know:**
- **Prior:** Belief before seeing new evidence.
- **Likelihood:** How well a hypothesis predicts the observed evidence.
- **Posterior:** Updated belief after combining prior and evidence.

**Answer:**
Bayes’ theorem is a formal way to update beliefs. Start with how common something is (prior). Then weigh how well each explanation predicts what you observed (likelihood). The result is the posterior. Classic medical example: a rare disease + imperfect test → many positive tests can still be false positives because the disease is rare.

**Example:**
Disease rate 0.1%, test 99% accurate → most positives in screening may still be healthy people.

**Self-check:** Walk through the rare-disease false-positive intuition without formulas first.

### Q5. Type I vs Type II error?
**Level:** Intermediate  
**Tags:** errors

**Terms to know:**
- **Type I error:** False positive — rejecting H0 when H0 is true.
- **Type II error:** False negative — failing to reject H0 when H1 is true.
- **Power:** Probability of detecting a real effect (1 − Type II rate).

**Answer:**
Type I: crying wolf (say there's an effect when there isn't). Type II: missing a real effect. Business costs differ: false fraud alerts annoy customers (Type I-ish); missing fraud loses money (Type II-ish). You tune thresholds and sample size accordingly.

**Example:**
Spam filter: flagging good email as spam vs missing real spam.

**Self-check:** In cancer screening, which error is usually costlier medically?

