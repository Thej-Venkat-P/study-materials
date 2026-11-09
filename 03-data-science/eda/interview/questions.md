<!-- kb_id: ds-eda-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — EDA

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for EDA.

### Q1. What is EDA?
**Level:** Basic  
**Tags:** eda

**Terms to know:**
- **EDA:** Exploratory Data Analysis — investigating data before modeling.

**Answer:**
EDA finds quality issues and patterns so modeling isn't guesswork.

**Example:**
histograms of age; null report

**Self-check:** List 5 first-hour EDA checks.

### Q2. Why check base rates?
**Level:** Basic  
**Tags:** imbalance

**Terms to know:**
- **Base rate:** Frequency of the positive class.

**Answer:**
If positives are rare, naive accuracy looks high. Metrics and thresholds depend on base rate.

**Example:**
1% fraud

**Self-check:** What baseline always predicts majority?

### Q3. Leakage smells in EDA?
**Level:** Intermediate  
**Tags:** leakage

**Terms to know:**
- **Leakage:** Using info not available at prediction time.

**Answer:**
Spot features that are consequences of the label or future timestamps.

**Example:**
closed_account_date when predicting churn

**Self-check:** Name two smells.

### Q4. Univariate vs bivariate?
**Level:** Basic  
**Tags:** plots

**Terms to know:**
- **Univariate:** One variable.
- **Bivariate:** Relationship between two.

**Answer:**
Start with each column alone, then vs target.

**Example:**
box plot of income by churn

**Self-check:** Which chart for two numeric vars?

### Q5. Correlation caveats?
**Level:** Intermediate  
**Tags:** corr

**Terms to know:**
- **Correlation:** Linear association measure (Pearson).

**Answer:**
Correlation ≠ causation; nonlinear relations may be missed; outliers dominate.

**Example:**
spurious correlation memes

**Self-check:** When use Spearman?

### Q6. Time-aware EDA?
**Level:** Intermediate  
**Tags:** time

**Terms to know:**
- **Temporal split:** Train past, test future.

**Answer:**
Plot metrics over time; check concept drift; don't shuffle randomly if time matters.

**Example:**
weekly signup rate plot

**Self-check:** Why random split fails for forecasting?

### Q7. Missingness patterns?
**Level:** Intermediate  
**Tags:** missing

**Terms to know:**
- **MCAR/MAR/MNAR:** Missingness mechanisms.

**Answer:**
Random vs depending on observed vs depending on missing value itself — changes strategy.

**Example:**
income missing more for high earners

**Self-check:** Why MNAR is hard?

### Q8. Outliers: keep or drop?
**Level:** Intermediate  
**Tags:** outliers

**Terms to know:**
- **Outlier:** Extreme value.

**Answer:**
Investigate errors first; sometimes outliers ARE the signal (fraud).

**Example:**
refund spikes

**Self-check:** When winsorize?

### Q9. Documenting EDA?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Data dictionary:** Descriptions of fields.

**Answer:**
Share plots + bullets + open questions so teammates don't redo work.

**Example:**
README in analysis folder

**Self-check:** What belongs in a data dictionary?

### Q10. When stop EDA and model?
**Level:** Advanced  
**Tags:** judgment

**Terms to know:**
- **Baseline:** Simple model/reference.

**Answer:**
After quality checks + a baseline metric—you can iterate. Endless EDA is avoidance.

**Example:**
majority-class F1 baseline

**Self-check:** What's a good stop rule?

