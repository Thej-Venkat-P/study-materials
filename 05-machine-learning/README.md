# 05 · Machine learning

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

How models learn — implemented from scratch where it builds intuition, then with scikit-learn — plus unsupervised methods, evaluation and tuning done right, and practice: pipelines, time series, recommenders, MLOps, ML system design and a capstone project.

**Prerequisites:** [Math](../03-math/README.md) and [data science](../04-data-science/README.md).
**Format:** Jupyter notebooks.

## Curriculum

### 01-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | What is machine learning | Core | notebook | supervised/unsupervised/self-supervised/RL; ML vs rules; data, model, loss, optimiser; vocabulary | planned |
| 02 | ML workflow and generalization | Core | notebook | train/val/test; overfitting vs underfitting (polynomial-fit visual); baselines; the sklearn estimator API | planned |
| 03 | Bias variance tradeoff | Core | notebook | decomposition intuition; complexity curves; learning curves (plots) | planned |
| 04 | KNN from scratch | Core | notebook | distance metrics; kNN from scratch vs sklearn; decision boundaries for different k; why scaling matters; the curse of dimensionality | planned |

### 02-supervised

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Linear regression | Core | notebook | MSE; normal equation vs gradient descent from scratch; coefficients; residual plots; polynomial features | planned |
| 02 | Regularization | Core | notebook | ridge/lasso/elastic net; coefficient-path plot; choosing α with CV; L1 vs L2 geometry | planned |
| 03 | Logistic regression | Core | notebook | sigmoid; log-loss; decision boundary; probabilities and thresholds; softmax multiclass | planned |
| 04 | Decision trees | Core | notebook | gini/entropy (visual); depth and pruning; plotted trees; regression trees; importance caveats | planned |
| 05 | Ensembles bagging random forests | Core | notebook | bagging; OOB score; random forests; impurity vs permutation importance | planned |
| 06 | Gradient boosting | Core | notebook | residual fitting step by step (plots); AdaBoost; GBM; XGBoost/LightGBM/CatBoost differences; tuning recipe; early stopping | planned |
| 07 | Support vector machines | Core | notebook | margins; C; RBF/polynomial kernels (boundary visuals); scaling | planned |
| 08 | Naive Bayes and probabilistic classifiers | Stretch | notebook | Gaussian/Multinomial NB; a text example; calibration | planned |

### 03-unsupervised

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | K-means clustering | Core | notebook | iterations visualised; k-means++; elbow and silhouette; failure cases | planned |
| 02 | Hierarchical and density clustering | Core | notebook | dendrograms; linkage; DBSCAN/HDBSCAN on the moons dataset | planned |
| 03 | Gaussian mixture models | Stretch | notebook | soft clustering; EM iterations; BIC | planned |
| 04 | Dimensionality reduction | Core | notebook | PCA in practice; t-SNE vs UMAP on digits; interpretation pitfalls | planned |
| 05 | Anomaly detection | Core | notebook | statistical methods; isolation forest; LOF; one-class SVM; evaluation challenges | planned |

### 04-evaluation-and-tuning

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Regression metrics | Core | notebook | MAE/MSE/RMSE/R²/MAPE/Huber; when to use each | planned |
| 02 | Classification metrics | Core | notebook | confusion matrix; precision/recall/F1; ROC-AUC vs PR-AUC (plots); thresholds; calibration curves; log-loss; averaging | planned |
| 03 | Cross validation | Core | notebook | k-fold, stratified, group, time-series folds (diagram); nested CV; leakage pitfalls | planned |
| 04 | Hyperparameter tuning | Core | notebook | grid vs random (visual); successive halving; Bayesian optimisation (optional Optuna) | planned |
| 05 | Imbalanced data | Core | notebook | metric choice; resampling (SMOTE idea); class weights; threshold moving; cost-sensitive learning | planned |
| 06 | Model interpretability | Core | notebook | permutation importance; PDP/ICE plots; SHAP intuition (optional shap); pitfalls | planned |

### 05-practice

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Pipelines and column transformers | Core | notebook | Pipeline; ColumnTransformer; custom transformers; joblib persistence | planned |
| 02 | Time series forecasting | Core | notebook | trend/seasonality; stationarity; lag features; naive baselines; ARIMA intuition; walk-forward backtesting (visual) | planned |
| 03 | Recommender systems basics | Core | notebook | content-based vs collaborative filtering; matrix factorisation from scratch; precision@k/NDCG; cold start | planned |
| 04 | MLOps essentials | Core | notebook | experiment tracking; model registry; batch vs online serving; monitoring and drift (plots); retraining; feature stores; CI/CD for ML | planned |
| 05 | ML system design | Core | notebook | framework (problem → data → features → model → evaluation → serving → monitoring); fraud-detection and ranking cases; offline vs online metrics → `10-system-design` | planned |
| 06 | ML project end to end | Core | notebook | tabular capstone: EDA → baseline → pipeline → tuning → evaluation → interpretation → model card | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [scikit-learn user guide](https://scikit-learn.org/stable/user_guide.html)
- [scikit-learn MOOC (INRIA)](https://inria.github.io/scikit-learn-mooc/)
- [ISLP (free)](https://www.statlearning.com/)
- [Google ML Crash Course](https://developers.google.com/machine-learning/crash-course)
- [Stanford CS229](https://cs229.stanford.edu/)
- [Interpretable ML (Molnar)](https://christophm.github.io/interpretable-ml-book/)
- [XGBoost docs](https://xgboost.readthedocs.io/)
- [LightGBM docs](https://lightgbm.readthedocs.io/)
- [Made With ML](https://madewithml.com/)
- [StatQuest (YouTube)](https://www.youtube.com/@statquest)
