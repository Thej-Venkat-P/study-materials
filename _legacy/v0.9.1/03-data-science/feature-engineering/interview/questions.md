<!-- kb_id: ds-feat-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Feature Engineering

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Feature Engineering.

### Q1. What is a feature?
**Level:** Basic  
**Tags:** features

**Terms to know:**
- **Feature:** Input variable used by a model.

**Answer:**
Anything measurable available before prediction that helps estimate the target.

**Example:**
days_since_signup

**Self-check:** Is the label a feature?

### Q2. Train-serve skew?
**Level:** Intermediate  
**Tags:** skew

**Terms to know:**
- **Train-serve skew:** Feature values differ between training and production.

**Answer:**
Different code paths or delayed fields cause models to fail silently.

**Example:**
offline uses tomorrow's total; online can't

**Self-check:** How prevent?

### Q3. Target encoding risk?
**Level:** Advanced  
**Tags:** encoding

**Terms to know:**
- **Target encoding:** Replace category with average target.

**Answer:**
Leaks label info if fit on full data—use out-of-fold encodings + smoothing.

**Example:**
city → mean churn

**Self-check:** Why CV folds matter?

### Q4. Lag features?
**Level:** Intermediate  
**Tags:** time

**Terms to know:**
- **Lag:** Past value of a series used as input.

**Answer:**
For forecasting, use only past info relative to prediction time.

**Example:**
sales_t-1

**Self-check:** What is leakage with lag -1 on shuffled data?

### Q5. Interaction features?
**Level:** Intermediate  
**Tags:** interactions

**Terms to know:**
- **Interaction:** Combined effect of two variables.

**Answer:**
Trees find some interactions automatically; linear models often need explicit products.

**Example:**
age * income

**Self-check:** When engineer manually?

### Q6. Feature selection why?
**Level:** Intermediate  
**Tags:** selection

**Terms to know:**
- **Curse of dimensionality:** Too many features hurt some models.

**Answer:**
Reduce noise, cost, leakage risk; improve interpretability.

**Example:**
L1 to zero out weights

**Self-check:** Filter vs wrapper?

### Q7. High cardinality categories?
**Level:** Advanced  
**Tags:** categorical

**Terms to know:**
- **Cardinality:** Number of unique values.

**Answer:**
One-hot explodes. Use hashing, target encoding (safe), embeddings, or grouping rare levels.

**Example:**
10k zip codes

**Self-check:** Why rare bucket OTHER?

### Q8. Scaling for trees?
**Level:** Basic  
**Tags:** scale

**Terms to know:**
- **Scaling:** Transforming numeric ranges.

**Answer:**
Tree splits don't need scaling; distance/linear/NN usually do.

**Example:**
StandardScaler before kNN

**Self-check:** MinMax vs Standard?

### Q9. Point-in-time correct joins?
**Level:** Advanced  
**Tags:** pit

**Terms to know:**
- **Point-in-time:** As-of join without future info.

**Answer:**
Aggregates must use only data known before the event timestamp.

**Example:**
features as of application_date

**Self-check:** What is a feature store helping?

### Q10. Good feature checklist?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Inference availability:** Known at prediction time.

**Answer:**
Available online? Stable definition? Documented? Leak-free? Correlated with target usefully?

**Example:**
checklist in PR

**Self-check:** Add one domain feature for churn.

