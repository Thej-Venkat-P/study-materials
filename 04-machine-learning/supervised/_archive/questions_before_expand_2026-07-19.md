<!-- kb_id: ml-sup-v3 | version: 3.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Supervised ML

**Style:** beginner-detailed · **Count:** 5

Core ML concepts with plain-language answers.

### Q1. What is supervised learning?
**Level:** Basic  
**Tags:** ml

**Terms to know:**
- **Label / target:** The answer you want to predict (y).
- **Features:** Input measurements (X) used to predict the label.
- **Model:** A function with parameters learned from data.

**Answer:**
Supervised learning means you have historical examples that include the correct answer (labels). The algorithm learns patterns from features→label so it can predict labels for new examples. Classification predicts categories; regression predicts numbers. Unsupervised learning, by contrast, has no labels and looks for structure (clusters).

**Example:**
Email spam: features from text; label spam/ham.

**Self-check:** Is customer segmentation with no purchase-outcome labels supervised or unsupervised?

### Q2. Explain overfitting and underfitting.
**Level:** Basic  
**Tags:** generalization

**Terms to know:**
- **Overfitting:** Model memorizes training quirks and fails on new data.
- **Underfitting:** Model is too simple to capture real patterns.
- **Generalization:** Performance on unseen data.

**Answer:**
We care about predictions on new data, not memorizing the training set. Overfit models look amazing in training and worse in validation. Underfit models are weak everywhere. Fixes for overfit: more data, simpler models, regularization, dropout, early stopping. Fixes for underfit: richer features, more flexible models, longer training.

**Example:**
A deep tree that predicts every training row perfectly but fails on next month's customers.

**Self-check:** How do learning curves help diagnose over vs underfit?

### Q3. Precision vs recall in plain English.
**Level:** Basic  
**Tags:** metrics

**Terms to know:**
- **Precision:** Of the items we predicted positive, what fraction were actually positive?
- **Recall:** Of all actual positives, what fraction did we catch?
- **False positive / false negative:** Wrong yes / missed yes.

**Answer:**
Precision answers: 'When the alarm rings, how often is it real?' Recall answers: 'Of all real fires, how many alarms rang?' Improving one often hurts the other by moving the decision threshold. Choose based on costs: missing cancer (low recall) may be worse than extra follow-ups (lower precision).

**Example:**
Fraud: high recall catches more fraud; may increase false freezes (precision drops).

**Self-check:** For content moderation of severe harm, would you lean recall or precision first?

### Q4. What is a Random Forest vs Gradient Boosting?
**Level:** Intermediate  
**Tags:** ensembles

**Terms to know:**
- **Ensemble:** Combine many models to get a stronger predictor.
- **Bagging:** Train models independently on random data subsets; average them.
- **Boosting:** Train models sequentially, each focusing on previous errors.

**Answer:**
A Random Forest builds many decision trees on bootstrap samples with random feature choices, then averages votes—great at reducing variance, robust default. Gradient boosting adds trees one after another to correct residuals—usually higher accuracy on tabular data but more sensitive to tuning and can overfit if unchecked. In interviews, say: forest = parallel averaging; boosting = sequential error-correcting.

**Example:**
XGBoost/LightGBM are popular gradient boosting implementations for business tabular problems.

**Self-check:** When might logistic regression beat a big boosted tree?

### Q5. What is data leakage?
**Level:** Intermediate  
**Tags:** leakage

**Terms to know:**
- **Data leakage:** Training with information that would not be available at real prediction time, causing overly optimistic metrics.
- **Train/test split:** Holding out data to estimate real-world performance.

**Answer:**
Leakage is accidentally letting the future or the answer sneak into training. Examples: using a feature filled after the outcome happens; fitting scalers on all data including test; random splits on time series; target encoding without out-of-fold discipline. The model looks brilliant offline and fails in production.

**Example:**
'Days_until_churn' as a feature when predicting churn — that's basically the label.

**Self-check:** List three leakage examples in a credit-risk model.

### Q6. What is regularization (L1/L2) for a beginner?
**Level:** Intermediate  
**Tags:** regularization

**Terms to know:**
- **Overfitting:** Memorizing noise; poor generalization.
- **Regularization:** Extra penalty discouraging overly complex weights.

**Answer:**
When minimizing loss, the model might use huge weights to fit quirks. Regularization adds a penalty for large weights. L2 (Ridge) shrinks weights smoothly. L1 (Lasso) can push some weights to exactly zero, performing feature selection. Elastic Net mixes both. Regularization is a knob trading train fit vs generalization.

**Example:**
Logistic regression with `C` (inverse regularization strength) in sklearn — smaller C ⇒ stronger regularization.

**Self-check:** Why might L1 help when you have thousands of sparse features?

### Q7. Train/validation/test — why three sets?
**Level:** Basic  
**Tags:** validation

**Terms to know:**
- **Training set:** Used to fit parameters.
- **Validation set:** Used to choose models/hyperparameters.
- **Test set:** Final unbiased estimate; touch rarely.

**Answer:**
If you tune on the same data you evaluate, you overfit the evaluation itself. Training fits. Validation guides choices. Test estimates real performance after choices are locked. In modern workflows, cross-validation often replaces a single validation split, but the principle remains: selection data ≠ final report data.

**Example:**
Try 10 hyperparameter combos on validation; report the winner once on test.

**Self-check:** What’s wrong with repeatedly peeking at test scores while iterating?
