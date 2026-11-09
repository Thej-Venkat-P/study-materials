<!-- kb_id: ds-math-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Math & Stats

**Count:** 25

### Q1. Mean vs median vs mode?
**Level:** Basic  
**Tags:** desc  
**Answer:** Mean average; median middle; mode most frequent. Median robust to outliers.

**Self-check:** Skewed income which?

### Q2. Variance vs std dev?
**Level:** Basic  
**Tags:** var  
**Answer:** Variance mean squared deviation; stddev sqrt in original units.

**Self-check:** Why ddof?

### Q3. Independence definition?
**Level:** Basic  
**Tags:** prob  
**Answer:** P(A∩B)=P(A)P(B). Uncorrelated ≠ independent generally.

**Self-check:** Example dependent?

### Q4. State Bayes theorem & spam example.
**Level:** Intermediate  
**Tags:** bayes  
**Answer:** P(H|D)∝P(D|H)P(H). Update spam prior with word likelihoods.

**Self-check:** Prior sensitivity?

### Q5. What is a p-value?
**Level:** Intermediate  
**Tags:** pval  
**Answer:** P(data as extreme | H0). Not P(H0|data), not effect size.

**Self-check:** Misinterpretations?

### Q6. Interpret 95% CI?
**Level:** Intermediate  
**Tags:** ci  
**Answer:** Procedure yields intervals covering true param ~95% of repeated samples — single CI either covers or not.

**Self-check:** Relate to testing?

### Q7. Type I vs Type II?
**Level:** Intermediate  
**Tags:** errors  
**Answer:** I false positive; II false negative. α vs β; power=1-β.

**Self-check:** Which costly in fraud?

### Q8. What affects statistical power?
**Level:** Advanced  
**Tags:** power  
**Answer:** Effect size, n, α, variance, design. Underpowered tests miss real effects.

**Self-check:** How size an A/B?

### Q9. Peeking problem?
**Level:** Advanced  
**Tags:** ab  
**Answer:** Repeatedly checking p-values inflates false positives — use fixed horizon or sequential methods.

**Self-check:** Optional stopping?

### Q10. SRM?
**Level:** Advanced  
**Tags:** ab  
**Answer:** Sample ratio mismatch — assignment broken; stop and debug instrumentation.

**Self-check:** Causes?

### Q11. Multiple comparisons issue?
**Level:** Advanced  
**Tags:** multi  
**Answer:** Many tests → false discoveries; Bonferroni/FDR/control via pre-registered primary metric.

**Self-check:** Family-wise error?

### Q12. Normal distribution properties?
**Level:** Intermediate  
**Tags:** dist  
**Answer:** Bell, defined by μ,σ; CLT makes means approx normal.

**Self-check:** When not assume normal?

### Q13. Central Limit Theorem?
**Level:** Intermediate  
**Tags:** clt  
**Answer:** Mean of iid samples → normal as n grows (mild conditions).

**Self-check:** Foundation for CI?

### Q14. Bias of an estimator?
**Level:** Advanced  
**Tags:** bias-est  
**Answer:** E[θ̂]-θ. Unbiased ≠ low error (variance matters).

**Self-check:** MSE decomposition?

### Q15. Correlation ≠ causation — tools toward causal?
**Level:** Stretch  
**Tags:** causal  
**Answer:** RCT gold; else DAGs, controls, DID, IV, RDD — state assumptions.

**Self-check:** Confounder example?

### Q16. Ratio metrics in A/B pitfalls?
**Level:** Intermediate  
**Tags:** metric  
**Answer:** User-weighted vs event-weighted; delta method / linearization.

**Self-check:** Example CTR?

### Q17. Variance reduction idea?
**Level:** Advanced  
**Tags:** cuped  
**Answer:** Use pre-experiment covariates to reduce metric variance (CUPED family).

**Self-check:** Why helps power?

### Q18. Conditional probability?
**Level:** Basic  
**Tags:** prob  
**Answer:** P(A|B)=P(A∩B)/P(B).

**Self-check:** Disease false positive intuition.

### Q19. OLS assumptions (classical)?
**Level:** Intermediate  
**Tags:** reg  
**Answer:** Linearity, iid/exogeneity, homoscedasticity, no perfect collinearity — for inference. Prediction more forgiving.

**Self-check:** Heteroscedasticity impact?

### Q20. Bootstrap idea?
**Level:** Advanced  
**Tags:** boot  
**Answer:** Resample with replacement to approximate sampling distribution.

**Self-check:** When fails?

### Q21. Bayesian vs frequentist (practical)?
**Level:** Stretch  
**Tags:** bayesian  
**Answer:** Bayesian posterior + priors; frequentist long-run procedures. Interviews: speak both calmly.

**Self-check:** Credible vs confidence?

### Q22. Handle outliers?
**Level:** Intermediate  
**Tags:** outlier  
**Answer:** Investigate data errors first; robust stats; transforms; winsorize carefully; model separately.

**Self-check:** When keep?

### Q23. Pearson vs Spearman?
**Level:** Basic  
**Tags:** corr  
**Answer:** Pearson linear; Spearman rank monotonic.

**Self-check:** Outlier sensitivity?

### Q24. Network A/B interference?
**Level:** Advanced  
**Tags:** network  
**Answer:** User treatments spill via social graph — need cluster randomization / ego networks.

**Self-check:** Marketplace interference?

### Q25. Guardrail metrics?
**Level:** Intermediate  
**Tags:** guardrail  
**Answer:** Secondary metrics that must not degrade (latency, complaints) while optimizing primary.

**Self-check:** Example?

