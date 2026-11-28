# 05 · Machine learning

> **Status: complete (2026-11-28).** All 29 lessons and the interview bank (60 questions) are written, executed and checked; every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one. All data is generated in the notebooks or ships with scikit-learn — nothing is downloaded. Libraries that are not installed (XGBoost, LightGBM, CatBoost, UMAP, Optuna, SHAP, imbalanced-learn, MLflow) are described in clearly labelled code that is not run.

How models learn — implemented from scratch where it builds intuition, then with scikit-learn — plus unsupervised methods, evaluation and tuning done right, and practice: pipelines, time series, recommenders, MLOps, ML system design and a capstone project.

**Prerequisites:** [Math](../03-math/README.md) and [data science](../04-data-science/README.md).
**Format:** Jupyter notebooks.

## Curriculum

### 01-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [What is machine learning](01-foundations/01_what_is_machine_learning.ipynb) | Core | notebook | supervised/unsupervised/self-supervised/RL; ML vs rules; data, model, loss, optimiser; vocabulary | ready |
| 02 | [ML workflow and generalization](01-foundations/02_ml_workflow_and_generalization.ipynb) | Core | notebook | train/val/test; overfitting vs underfitting (polynomial-fit visual); baselines; the sklearn estimator API | ready |
| 03 | [Bias variance tradeoff](01-foundations/03_bias_variance_tradeoff.ipynb) | Core | notebook | decomposition intuition; complexity curves; learning curves (plots) | ready |
| 04 | [KNN from scratch](01-foundations/04_knn_from_scratch.ipynb) | Core | notebook | distance metrics; kNN from scratch vs sklearn; decision boundaries for different k; why scaling matters; the curse of dimensionality | ready |

### 02-supervised

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Linear regression](02-supervised/01_linear_regression.ipynb) | Core | notebook | MSE; normal equation vs gradient descent from scratch; coefficients; residual plots; polynomial features | ready |
| 02 | [Regularization](02-supervised/02_regularization.ipynb) | Core | notebook | ridge/lasso/elastic net; coefficient-path plot; choosing α with CV; L1 vs L2 geometry | ready |
| 03 | [Logistic regression](02-supervised/03_logistic_regression.ipynb) | Core | notebook | sigmoid; log-loss; decision boundary; probabilities and thresholds; softmax multiclass | ready |
| 04 | [Decision trees](02-supervised/04_decision_trees.ipynb) | Core | notebook | gini/entropy (visual); depth and pruning; plotted trees; regression trees; importance caveats | ready |
| 05 | [Ensembles bagging random forests](02-supervised/05_ensembles_bagging_random_forests.ipynb) | Core | notebook | bagging; OOB score; random forests; impurity vs permutation importance | ready |
| 06 | [Gradient boosting](02-supervised/06_gradient_boosting.ipynb) | Core | notebook | residual fitting step by step (plots); AdaBoost; GBM; XGBoost/LightGBM/CatBoost differences; tuning recipe; early stopping | ready |
| 07 | [Support vector machines](02-supervised/07_support_vector_machines.ipynb) | Core | notebook | margins; C; RBF/polynomial kernels (boundary visuals); scaling | ready |
| 08 | [Naive Bayes and probabilistic classifiers](02-supervised/08_naive_bayes_and_probabilistic_classifiers.ipynb) | Stretch | notebook | Gaussian/Multinomial NB; a text example; calibration | ready |

### 03-unsupervised

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [K-means clustering](03-unsupervised/01_kmeans_clustering.ipynb) | Core | notebook | iterations visualised; k-means++; elbow and silhouette; failure cases | ready |
| 02 | [Hierarchical and density clustering](03-unsupervised/02_hierarchical_and_density_clustering.ipynb) | Core | notebook | dendrograms; linkage; DBSCAN/HDBSCAN on the moons dataset | ready |
| 03 | [Gaussian mixture models](03-unsupervised/03_gaussian_mixture_models.ipynb) | Stretch | notebook | soft clustering; EM iterations; BIC | ready |
| 04 | [Dimensionality reduction](03-unsupervised/04_dimensionality_reduction.ipynb) | Core | notebook | PCA in practice; t-SNE vs UMAP on digits; interpretation pitfalls | ready |
| 05 | [Anomaly detection](03-unsupervised/05_anomaly_detection.ipynb) | Core | notebook | statistical methods; isolation forest; LOF; one-class SVM; evaluation challenges | ready |

### 04-evaluation-and-tuning

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Regression metrics](04-evaluation-and-tuning/01_regression_metrics.ipynb) | Core | notebook | MAE/MSE/RMSE/R²/MAPE/Huber; when to use each | ready |
| 02 | [Classification metrics](04-evaluation-and-tuning/02_classification_metrics.ipynb) | Core | notebook | confusion matrix; precision/recall/F1; ROC-AUC vs PR-AUC (plots); thresholds; calibration curves; log-loss; averaging | ready |
| 03 | [Cross validation](04-evaluation-and-tuning/03_cross_validation.ipynb) | Core | notebook | k-fold, stratified, group, time-series folds (diagram); nested CV; leakage pitfalls | ready |
| 04 | [Hyperparameter tuning](04-evaluation-and-tuning/04_hyperparameter_tuning.ipynb) | Core | notebook | grid vs random (visual); successive halving; Bayesian optimisation (optional Optuna) | ready |
| 05 | [Imbalanced data](04-evaluation-and-tuning/05_imbalanced_data.ipynb) | Core | notebook | metric choice; resampling (SMOTE idea); class weights; threshold moving; cost-sensitive learning | ready |
| 06 | [Model interpretability](04-evaluation-and-tuning/06_model_interpretability.ipynb) | Core | notebook | permutation importance; PDP/ICE plots; SHAP intuition (optional shap); pitfalls | ready |

### 05-practice

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Pipelines and column transformers](05-practice/01_pipelines_and_column_transformers.ipynb) | Core | notebook | Pipeline; ColumnTransformer; custom transformers; joblib persistence | ready |
| 02 | [Time series forecasting](05-practice/02_time_series_forecasting.ipynb) | Core | notebook | trend/seasonality; stationarity; lag features; naive baselines; ARIMA intuition; walk-forward backtesting (visual) | ready |
| 03 | [Recommender systems basics](05-practice/03_recommender_systems_basics.ipynb) | Core | notebook | content-based vs collaborative filtering; matrix factorisation from scratch; precision@k/NDCG; cold start | ready |
| 04 | [MLOps essentials](05-practice/04_mlops_essentials.ipynb) | Core | notebook | experiment tracking; model registry; batch vs online serving; monitoring and drift (plots); retraining; feature stores; CI/CD for ML | ready |
| 05 | [ML system design](05-practice/05_ml_system_design.ipynb) | Core | notebook | framework (problem → data → features → model → evaluation → serving → monitoring); fraud-detection and ranking cases; offline vs online metrics → `10-system-design` | ready |
| 06 | [ML project end to end](05-practice/06_ml_project_end_to_end.ipynb) | Core | notebook | tabular capstone: EDA → baseline → pipeline → tuning → evaluation → interpretation → model card | ready |

## Track files

- [`interview.md`](interview.md) — 60 interview questions in 8 groups (foundations → linear models → trees and ensembles → SVM and naive Bayes → unsupervised → evaluation and tuning → pipelines, time series and recommenders → MLOps, system design and projects), with collapsible answers, each linked to the lesson that teaches it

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
