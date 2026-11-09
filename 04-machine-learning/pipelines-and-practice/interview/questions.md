<!-- kb_id: ml-pipe-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Pipelines & Practice

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Pipelines & Practice.

### Q1. Why Pipeline objects?
**Level:** Basic  
**Tags:** sklearn

**Terms to know:**
- **Pipeline:** Object chaining transforms and a final estimator.

**Answer:**
Prevents leakage and keeps deploy consistent—one fit/transform API.

**Example:**
Pipeline([('scale', StandardScaler()), ('clf', LogisticRegression())])

**Self-check:** What goes wrong without?

### Q2. ColumnTransformer?
**Level:** Intermediate  
**Tags:** preprocess

**Terms to know:**
- **ColumnTransformer:** Apply different transforms to column subsets.

**Answer:**
Numeric impute+scale; categorical impute+one-hot in one step.

**Example:**
num vs cat branches

**Self-check:** handle_unknown for one-hot?

### Q3. Grid vs random search?
**Level:** Intermediate  
**Tags:** tuning

**Terms to know:**
- **Hyperparameter:** Config not learned by gradient/closed form—set by you.

**Answer:**
Grid exhaustive on discrete grid; random often finds good settings faster in high dimensions.

**Example:**
max_depth in {{3,5,7}}

**Self-check:** What is nested CV?

### Q4. Leakage via preprocessing?
**Level:** Intermediate  
**Tags:** leakage

**Terms to know:**
- **Fit on train only:** Golden rule.

**Answer:**
Scaler/imputer/PCA must fit inside CV folds / Pipeline—not on full dataset first.

**Example:**
StandardScaler.fit(X_all) BAD

**Self-check:** Correct pattern?

### Q5. Productionize a notebook model?
**Level:** Advanced  
**Tags:** prod

**Terms to know:**
- **Serialization:** Save model bytes—joblib/onnx.

**Answer:**
Extract pipeline, pin versions, tests, monitoring, API/batch job—not 'run notebook on server'.

**Example:**
joblib.dump(pipe,'model.joblib')

**Self-check:** Why notebooks are risky in prod?

### Q6. Metric before model?
**Level:** Basic  
**Tags:** process

**Terms to know:**
- **Success metric:** Number that defines better.

**Answer:**
Agree business metric and constraints first or you'll optimize the wrong thing.

**Example:**
precision@90% recall

**Self-check:** Give a bad metric choice story.

### Q7. Baseline models?
**Level:** Basic  
**Tags:** baseline

**Terms to know:**
- **Dummy classifier:** Predicts by simple rules.

**Answer:**
Always beat a naive baseline before claiming ML value.

**Example:**
most_frequent strategy

**Self-check:** Why baselines catch bugs?

### Q8. Feature stores in pipelines?
**Level:** Advanced  
**Tags:** features

**Terms to know:**
- **Feature store:** System for consistent offline/online features.

**Answer:**
Helps point-in-time joins and parity; still need good definitions.

**Example:**
Feast-like systems

**Self-check:** What problem do they solve?

### Q9. Hyperparameter vs parameter?
**Level:** Basic  
**Tags:** vocab

**Terms to know:**
- **Parameter:** Learned weight.
- **Hyperparameter:** Chosen config.

**Answer:**
Weights learned from data; depth/C/learning rate chosen by search/validation.

**Example:**
tree depth vs split thresholds

**Self-check:** Is learning rate a parameter?

### Q10. End-to-end ML design interview structure?
**Level:** Advanced  
**Tags:** design

**Terms to know:**
- **NFR:** Non-functional requirements.

**Answer:**
Clarify metric/latency → data → features → model → training → serving → monitoring → risks.

**Example:**
fraud scoring design

**Self-check:** What NFR for fraud API?

