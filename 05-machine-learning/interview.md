# Machine learning — interview question bank

**05 · Machine learning › Interview bank** · 60 questions · Level: Core · updated: 2026-11-28

**How to use this bank.** 60 questions in 8 groups that follow the track in order: foundations, linear models, trees and ensembles, other classifiers, unsupervised learning, evaluation and tuning, practice topics (pipelines, time series, recommenders), and production (MLOps, system design, projects). Cover the answer, say yours out loud as if to an interviewer (60 to 90 seconds, with one concrete example), then open the answer and compare. Every answer ends with the lesson that teaches it; go back there when your answer was thin. Groups 6 and 8 come up in almost every applied ML interview, and the system design questions (Q55 to Q58) are often a whole interview round of their own.

---

## 1. Foundations (foundations lessons 01-04)

**Q1. What is the difference between supervised, unsupervised, self-supervised and reinforcement learning?**

<details><summary>Answer</summary>

Supervised learning fits a mapping from inputs to known labels (price, spam or not). Unsupervised learning finds structure without labels (clusters, low-dimensional structure, anomalies). Self-supervised learning creates labels from the data itself, for example predicting a masked word or the next token, and is how large language models are pre-trained. Reinforcement learning learns a policy from rewards obtained by acting in an environment. Most business problems are supervised; the hard part is usually getting good labels.

Lesson: [Foundations 01 · What is machine learning](01-foundations/01_what_is_machine_learning.ipynb)
</details>

**Q2. When should you not use machine learning?**

<details><summary>Answer</summary>

When a simple rule solves the problem reliably, when there is too little data or no stable pattern, when mistakes are unacceptable and cannot be checked, when the decision must be fully explainable by law and a transparent rule suffices, or when nobody will act on the prediction. Ask what decision the model supports and compare against the current rule; ML earns its maintenance cost only if it beats that rule clearly. And when ML is justified on tabular data, start with linear models or gradient boosting before deep learning.

Lesson: [Foundations 01 · What is machine learning](01-foundations/01_what_is_machine_learning.ipynb)
</details>

**Q3. What are the training, validation and test sets for?**

<details><summary>Answer</summary>

The training set fits the model's parameters. The validation set (or cross-validation on the training data) chooses between models and hyperparameters. The test set is used once, at the end, to estimate performance on new data; if you choose anything based on it, it becomes another validation set and its score is optimistic. The split must mimic deployment: by time for forecasting-like problems, by user or group when the same entity appears many times.

Lesson: [Foundations 02 · ML workflow and generalization](01-foundations/02_ml_workflow_and_generalization.ipynb)
</details>

**Q4. What is the difference between a parameter and a hyperparameter?**

<details><summary>Answer</summary>

Parameters are learned from the data during fitting: the coefficients of a linear model, the split points of a tree, the weights of a network. Hyperparameters are chosen before fitting and control how the learning happens: the regularisation strength, tree depth, number of neighbours, learning rate. Hyperparameters are tuned with validation data or cross-validation, never with the test set.

Lesson: [Foundations 02 · ML workflow and generalization](01-foundations/02_ml_workflow_and_generalization.ipynb)
</details>

**Q5. Why should you build a baseline first?**

<details><summary>Answer</summary>

A baseline (predict the mean or the majority class, a simple rule, a small linear model) tells you what "no real model" achieves, catches bugs (a fancy model that cannot beat it is broken or the features carry no signal), and gives the business a reference in its own units. In interviews and projects alike, state the baseline before the model; the improvement over it is the result.

Lesson: [Foundations 02 · ML workflow and generalization](01-foundations/02_ml_workflow_and_generalization.ipynb)
</details>

**Q6. Explain the bias–variance trade-off.**

<details><summary>Answer</summary>

For squared error, the expected test error splits into bias squared (error from a model too simple to capture the pattern), variance (error from sensitivity to the particular training sample) and irreducible noise. Simple models have high bias and low variance (underfitting); flexible models the opposite (overfitting). Regularisation, more data, bagging and early stopping reduce variance; richer features and more flexible models reduce bias. Learning curves (error versus training size) show which one dominates.

Lesson: [Foundations 03 · Bias variance tradeoff](01-foundations/03_bias_variance_tradeoff.ipynb)
</details>

**Q7. Why does k-nearest neighbours need feature scaling, and what is the curse of dimensionality?**

<details><summary>Answer</summary>

kNN uses distances, so a feature measured in large units (income in dollars) dominates one in small units (age in decades) unless features are standardised. The curse of dimensionality: as the number of dimensions grows, points become sparse and distances concentrate (the nearest and farthest neighbours are almost equally far), so "nearest" stops meaning "similar" and the data needed grows exponentially. Feature selection, dimensionality reduction or models that learn relevant directions help.

Lesson: [Foundations 04 · KNN from scratch](01-foundations/04_knn_from_scratch.ipynb)
</details>

## 2. Linear models and regularisation (supervised lessons 01-03)

**Q8. How is a linear regression fitted, and what do its coefficients mean?**

<details><summary>Answer</summary>

Ordinary least squares minimises the mean squared error; the solution is the normal equation $\hat\beta = (X^\top X)^{-1} X^\top y$, or gradient descent for very large data. A coefficient is the expected change in the target for a one-unit increase in that feature, holding the others fixed. That interpretation breaks down with strongly correlated features (coefficients become unstable) and says nothing about causation. Check residual plots for curvature and unequal variance.

Lesson: [Supervised 01 · Linear regression](02-supervised/01_linear_regression.ipynb)
</details>

**Q9. What is the difference between L1 (lasso) and L2 (ridge) regularisation?**

<details><summary>Answer</summary>

Both add a penalty on coefficient size to the loss. L2 adds the sum of squares and shrinks all coefficients smoothly towards zero, which stabilises correlated features. L1 adds the sum of absolute values and sets some coefficients exactly to zero, which performs feature selection; geometrically, the diamond-shaped L1 constraint has corners on the axes. Elastic net mixes both. Features must be scaled first, and the strength (alpha) is chosen by cross-validation.

Lesson: [Supervised 02 · Regularization](02-supervised/02_regularization.ipynb)
</details>

**Q10. Why does regularisation help generalisation?**

<details><summary>Answer</summary>

It restricts how extreme the model can be, trading a little bias for a large reduction in variance: the fitted function cannot chase noise in the training sample. In linear models it shrinks coefficients; in trees it limits depth or leaf size; in boosting it is the learning rate, subsampling and L2 on leaf values. The right amount is found by validation: too little overfits, too much underfits.

Lesson: [Supervised 02 · Regularization](02-supervised/02_regularization.ipynb)
</details>

**Q11. How does logistic regression work, and why is it not trained with squared error?**

<details><summary>Answer</summary>

It models the log-odds of the positive class as a linear function of the features and maps it to a probability with the sigmoid. It is trained by minimising log-loss (cross-entropy), the negative log-likelihood of the labels, which is convex in the coefficients and heavily penalises confident wrong predictions; squared error on sigmoid outputs is non-convex and gives weak gradients. Coefficients are changes in log-odds, so $e^{\beta}$ is an odds ratio. The decision boundary is linear in the features.

Lesson: [Supervised 03 · Logistic regression](02-supervised/03_logistic_regression.ipynb)
</details>

**Q12. How does a multiclass logistic regression (softmax) differ from the binary one?**

<details><summary>Answer</summary>

It has one linear score per class and turns the scores into probabilities that sum to 1 with the softmax, $p_k = e^{z_k} / \sum_j e^{z_j}$; training minimises the cross-entropy over all classes. The binary model is the special case with two classes (one score can be fixed at 0). The alternative is one-versus-rest, one binary model per class, whose probabilities do not automatically sum to 1.

Lesson: [Supervised 03 · Logistic regression](02-supervised/03_logistic_regression.ipynb)
</details>

## 3. Trees, ensembles and boosting (supervised lessons 04-06)

**Q13. How does a decision tree choose its splits?**

<details><summary>Answer</summary>

Greedily: at each node it tries every feature and threshold and picks the split that most reduces impurity (Gini or entropy for classification, squared error for regression), weighted by the size of the children. It repeats recursively until a stopping rule (maximum depth, minimum samples per leaf) or until leaves are pure. Trees need no feature scaling, handle interactions naturally, but overfit easily and are unstable: a small change in the data can change the whole tree.

Lesson: [Supervised 04 · Decision trees](02-supervised/04_decision_trees.ipynb)
</details>

**Q14. How do you stop a decision tree from overfitting?**

<details><summary>Answer</summary>

Limit its growth (`max_depth`, `min_samples_leaf`, `max_leaf_nodes`) or grow it fully and prune it back with cost-complexity pruning (`ccp_alpha`), choosing the strength by cross-validation. Or use ensembles: a random forest averages many deep trees to cut variance, and boosting adds many shallow trees with a learning rate.

Lesson: [Supervised 04 · Decision trees](02-supervised/04_decision_trees.ipynb)
</details>

**Q15. What makes a random forest better than a single tree?**

<details><summary>Answer</summary>

Each tree is trained on a bootstrap sample (bagging) and considers only a random subset of features at each split, so the trees make different, partly independent errors; averaging them reduces variance while keeping the low bias of deep trees. Adding more trees never hurts accuracy, only cost. The out-of-bag rows (not in a tree's bootstrap sample) give a free validation estimate.

Lesson: [Supervised 05 · Ensembles bagging random forests](02-supervised/05_ensembles_bagging_random_forests.ipynb)
</details>

**Q16. Why can impurity-based feature importance mislead, and what is the alternative?**

<details><summary>Answer</summary>

Impurity importance is computed on the training data and favours features with many possible split points (continuous or high-cardinality features), even pure noise, and it splits credit arbitrarily between correlated features. Permutation importance measures the drop in a validation metric when one feature is shuffled, so it reflects real predictive value; it still understates correlated features (the partner carries the information). Neither says anything about causation.

Lesson: [Supervised 05 · Ensembles bagging random forests](02-supervised/05_ensembles_bagging_random_forests.ipynb)
</details>

**Q17. What is the difference between bagging and boosting?**

<details><summary>Answer</summary>

Bagging trains independent models (usually deep trees) on bootstrap samples in parallel and averages them; it mainly reduces variance, and more models never hurt. Boosting trains small models sequentially, each fitted to what the current ensemble still gets wrong, and adds them with a learning rate; it mainly reduces bias, and too many rounds overfit, so it needs early stopping or tuning of the number of rounds.

Lesson: [Supervised 06 · Gradient boosting](02-supervised/06_gradient_boosting.ipynb)
</details>

**Q18. Why is it called gradient boosting?**

<details><summary>Answer</summary>

Each round fits a tree to the negative gradient of the loss with respect to the current predictions (the pseudo-residuals) and adds a small multiple of it: gradient descent in function space. For squared error the negative gradient is the ordinary residual; for log-loss it is $y - p$. Any differentiable loss can be plugged in, which is why the same algorithm does regression, classification and ranking.

Lesson: [Supervised 06 · Gradient boosting](02-supervised/06_gradient_boosting.ipynb)
</details>

**Q19. How would you tune a gradient-boosting model?**

<details><summary>Answer</summary>

Fix the validation scheme and turn on early stopping with a generous maximum number of trees. Start with a learning rate around 0.1; tune tree size (depth or number of leaves) and minimum leaf size; then regularisation (L2 on leaf values) and row and feature subsampling; finally lower the learning rate and let early stopping find the larger number of trees. Use random search or successive halving rather than a full grid.

Lesson: [Supervised 06 · Gradient boosting](02-supervised/06_gradient_boosting.ipynb)
</details>

**Q20. XGBoost, LightGBM, CatBoost and scikit-learn's HistGradientBoosting: what differs?**

<details><summary>Answer</summary>

All are gradient-boosted trees with histogram-based splits, second-order (gradient and hessian) leaf values with L2 regularisation, and native missing-value handling. XGBoost grows trees level-wise by default and is very configurable; LightGBM grows leaf-wise (largest gain first) and adds speed tricks such as GOSS; CatBoost uses symmetric trees and ordered target statistics for categorical features. After fair tuning they usually perform within a small margin; data and features matter more than the library.

Lesson: [Supervised 06 · Gradient boosting](02-supervised/06_gradient_boosting.ipynb)
</details>

## 4. Support vector machines and naive Bayes (supervised lessons 07-08)

**Q21. What does a support vector machine optimise, and what does C control?**

<details><summary>Answer</summary>

A linear SVM finds the separating hyperplane with the largest margin to the nearest points (the support vectors), allowing some violations with the hinge loss. C sets the price of violations: a large C fits the training data tightly with a narrow margin (low bias, high variance), a small C allows more violations for a wider, smoother margin. Features must be scaled, because the margin is measured in distances.

Lesson: [Supervised 07 · Support vector machines](02-supervised/07_support_vector_machines.ipynb)
</details>

**Q22. What is the kernel trick?**

<details><summary>Answer</summary>

The SVM's solution depends on the data only through dot products between points. Replacing the dot product with a kernel function, such as the RBF kernel $e^{-\gamma \lVert x - x' \rVert^2}$, computes a dot product in a high- or infinite-dimensional feature space without constructing it, so a linear separator there is a curved boundary in the original space. With the RBF kernel, `gamma` sets how local the influence of each point is. Kernel SVMs scale poorly beyond tens of thousands of rows.

Lesson: [Supervised 07 · Support vector machines](02-supervised/07_support_vector_machines.ipynb)
</details>

**Q23. Why is naive Bayes "naive", and why does it still work?**

<details><summary>Answer</summary>

It assumes the features are conditionally independent given the class, so the class likelihood is a product of one-feature likelihoods; this is rarely true. It still classifies well (especially text with word counts) because classification needs only the right ranking of classes, not exact probabilities, and the model has few parameters, so it trains fast and needs little data. Its probabilities are usually over-confident, so calibrate them if you use them as probabilities.

Lesson: [Supervised 08 · Naive Bayes and probabilistic classifiers](02-supervised/08_naive_bayes_and_probabilistic_classifiers.ipynb)
</details>

**Q24. What does it mean for a classifier to be calibrated, and how do you fix one that is not?**

<details><summary>Answer</summary>

Calibrated means predicted probabilities match observed frequencies: of all cases predicted at 0.3, about 30 % are positive. Check with a reliability diagram or the Brier score. Fix it with Platt scaling (a logistic fit on the scores) or isotonic regression on held-out data, for example with `CalibratedClassifierCV`. Calibration matters whenever probabilities drive decisions: expected costs, thresholds from economics, risk scores.

Lesson: [Supervised 08 · Naive Bayes and probabilistic classifiers](02-supervised/08_naive_bayes_and_probabilistic_classifiers.ipynb)
</details>

## 5. Unsupervised learning (unsupervised lessons 01-05)

**Q25. Describe the k-means algorithm and its weaknesses.**

<details><summary>Answer</summary>

Choose k centres (k-means++ spreads them out), assign each point to its nearest centre, move each centre to the mean of its points, and repeat until assignments stop changing; it minimises the within-cluster sum of squares, but only to a local minimum, so run several initialisations. It assumes roughly spherical clusters of similar size, is sensitive to scaling and outliers, and needs k in advance. It fails on elongated or nested shapes, where density-based methods do better.

Lesson: [Unsupervised 01 · K-means clustering](03-unsupervised/01_kmeans_clustering.ipynb)
</details>

**Q26. How do you choose the number of clusters?**

<details><summary>Answer</summary>

Look at the elbow of the within-cluster sum of squares against k, the silhouette score (how much closer points are to their own cluster than to the next), information criteria such as BIC for mixture models, and, above all, whether the clusters are useful and interpretable for the purpose. Different criteria often disagree; clustering has no ground truth, so domain judgement decides.

Lesson: [Unsupervised 01 · K-means clustering](03-unsupervised/01_kmeans_clustering.ipynb)
</details>

**Q27. How does DBSCAN work, and when would you choose it over k-means?**

<details><summary>Answer</summary>

A point with at least `min_samples` neighbours within radius `eps` is a core point; clusters are chains of core points plus their neighbours, and points in no cluster are labelled noise. It finds clusters of any shape, needs no k and marks outliers, but one `eps` cannot fit clusters of very different densities (HDBSCAN handles varying density) and it struggles in high dimensions. Choose it for non-convex shapes and noisy data.

Lesson: [Unsupervised 02 · Hierarchical and density clustering](03-unsupervised/02_hierarchical_and_density_clustering.ipynb)
</details>

**Q28. What is hierarchical clustering, and what does the linkage choice change?**

<details><summary>Answer</summary>

Agglomerative clustering starts with every point as its own cluster and repeatedly merges the two closest clusters, producing a tree (dendrogram) that can be cut at any height to get any number of clusters. Linkage defines cluster distance: single (closest pair, finds chains but suffers from chaining), complete (farthest pair, compact clusters), average, and Ward (smallest increase in variance, similar to k-means). It costs at least quadratic time and memory in the number of points.

Lesson: [Unsupervised 02 · Hierarchical and density clustering](03-unsupervised/02_hierarchical_and_density_clustering.ipynb)
</details>

**Q29. How do Gaussian mixture models differ from k-means?**

<details><summary>Answer</summary>

A GMM models the data as a mix of Gaussians, each with its own mean, covariance and weight, fitted by expectation–maximisation: the E-step computes soft responsibilities (the probability that each point belongs to each component), the M-step re-estimates the parameters. It gives soft assignments and elliptical clusters of different sizes; k-means is the limit with hard assignments and equal spherical clusters. The number of components can be chosen with BIC.

Lesson: [Unsupervised 03 · Gaussian mixture models](03-unsupervised/03_gaussian_mixture_models.ipynb)
</details>

**Q30. Explain PCA and how you choose the number of components.**

<details><summary>Answer</summary>

PCA finds orthogonal directions of maximum variance (the eigenvectors of the covariance matrix, or the right singular vectors of the centred data) and projects the data onto the first few. Standardise features first unless they share units. Choose the number of components from the cumulative explained variance (for example 90 to 95 %), from the elbow of the scree plot, or from downstream performance. Components are linear mixtures of features and can be hard to interpret.

Lesson: [Unsupervised 04 · Dimensionality reduction](03-unsupervised/04_dimensionality_reduction.ipynb)
</details>

**Q31. When would you use t-SNE or UMAP instead of PCA, and what are the pitfalls?**

<details><summary>Answer</summary>

For visualising non-linear structure (clusters on a curved manifold) in two or three dimensions. Both preserve local neighbourhoods, not global distances: cluster sizes and distances between clusters in the plot are not meaningful, results depend on hyperparameters (perplexity, number of neighbours) and random seeds, and t-SNE has no transform for new points. Use them to look, not as features or as evidence of clusters on their own.

Lesson: [Unsupervised 04 · Dimensionality reduction](03-unsupervised/04_dimensionality_reduction.ipynb)
</details>

**Q32. How would you detect anomalies without labels, and how do you evaluate the detector?**

<details><summary>Answer</summary>

For one feature: robust z-scores (median and MAD) or IQR fences. For several features: Mahalanobis distance, isolation forests (anomalies are isolated by few random splits), local outlier factor (density relative to neighbours) or one-class SVMs. Evaluation is hard because labels are rare: label a sample of the top-ranked cases and measure precision at k, use a small labelled set for a PR curve, and remember the base-rate trap (a 99 % accurate detector on 0.1 % anomalies mostly flags normal points).

Lesson: [Unsupervised 05 · Anomaly detection](03-unsupervised/05_anomaly_detection.ipynb)
</details>

## 6. Evaluation and tuning (evaluation-and-tuning lessons 01-06)

**Q33. MAE, RMSE, MAPE: when would you use each?**

<details><summary>Answer</summary>

MAE is the average absolute error, in the target's units and robust to outliers; it is minimised by the median. RMSE squares errors first, so it punishes large errors more and is minimised by the mean; use it when big misses are disproportionately costly. MAPE is a percentage, easy to communicate, but explodes near zero and penalises over- and under-prediction asymmetrically. R² compares with predicting the mean. Choose the metric that matches the cost of errors in the application.

Lesson: [Evaluation 01 · Regression metrics](04-evaluation-and-tuning/01_regression_metrics.ipynb)
</details>

**Q34. When is accuracy a bad metric, and what do you use instead?**

<details><summary>Answer</summary>

With imbalanced classes: predicting "no fraud" for every payment is 99.9 % accurate and useless. Use precision (of the flagged cases, how many are positive), recall (of the positives, how many were flagged), F1 or F-beta to weigh them, PR-AUC to summarise the trade-off across thresholds, and above all the expected cost of the decisions. Also when error types have different costs, which is almost always.

Lesson: [Evaluation 02 · Classification metrics](04-evaluation-and-tuning/02_classification_metrics.ipynb)
</details>

**Q35. ROC-AUC or PR-AUC?**

<details><summary>Answer</summary>

ROC-AUC is the probability that a random positive is scored above a random negative; it is insensitive to class balance, which makes it look good even when, at rare positives, most alerts would be false. PR-AUC (average precision) focuses on the positive class and drops sharply when false positives swamp the few positives; its random baseline equals the positive rate. Prefer PR-AUC for rare events and report the base rate next to it.

Lesson: [Evaluation 02 · Classification metrics](04-evaluation-and-tuning/02_classification_metrics.ipynb)
</details>

**Q36. Why use cross-validation, and which variant fits which data?**

<details><summary>Answer</summary>

A single split gives a noisy estimate; k-fold cross-validation averages over k splits and shows the spread. Use stratified k-fold for classification (keeps class proportions), group k-fold when several rows belong to one entity (patients, users) so that an entity never appears in both training and validation, and time-series splits (train on the past, validate on the next block) for temporal data. Use nested cross-validation when you need an unbiased estimate of a whole tuning procedure.

Lesson: [Evaluation 03 · Cross validation](04-evaluation-and-tuning/03_cross_validation.ipynb)
</details>

**Q37. What is nested cross-validation, and when do you need it?**

<details><summary>Answer</summary>

An outer loop splits the data for evaluation; inside each outer training part, an inner cross-validation tunes the hyperparameters. The outer scores then estimate the performance of the whole procedure "tune, then fit", without the optimistic bias of reporting the best inner score. Use it to compare modelling procedures or to report an honest estimate on small data sets where a separate test set is too costly.

Lesson: [Evaluation 03 · Cross validation](04-evaluation-and-tuning/03_cross_validation.ipynb)
</details>

**Q38. Grid search, random search, successive halving, Bayesian optimisation: how do they differ?**

<details><summary>Answer</summary>

Grid search tries every combination, which wastes budget on unimportant parameters. Random search samples combinations and, for the same budget, tries many more values of the parameters that matter (Bergstra and Bengio, 2012). Successive halving starts many candidates on a small budget (few rows or iterations) and gives more budget only to the best. Bayesian optimisation (for example Optuna's TPE) models which regions look promising from past trials and samples there. Tune on validation folds, never on the test set.

Lesson: [Evaluation 04 · Hyperparameter tuning](04-evaluation-and-tuning/04_hyperparameter_tuning.ipynb)
</details>

**Q39. How do you handle a heavily imbalanced classification problem?**

<details><summary>Answer</summary>

First choose the right metric (PR-AUC, recall at a fixed precision, expected cost). Then: class weights (`class_weight="balanced"`) that make errors on the rare class costlier; resampling such as random undersampling or SMOTE, applied only to the training folds inside the pipeline; and threshold moving based on costs, which often matters most. Resampling distorts predicted probabilities, so recalibrate if probabilities are used. More positive examples, if obtainable, beat all of these.

Lesson: [Evaluation 05 · Imbalanced data](04-evaluation-and-tuning/05_imbalanced_data.ipynb)
</details>

**Q40. How do you choose a classification threshold?**

<details><summary>Answer</summary>

From costs and constraints, not by default at 0.5. With calibrated probabilities, act when the expected cost of acting is lower: for example flag when $p \cdot \text{cost(miss)} > (1 - p) \cdot \text{cost(false alarm)}$. Alternatively pick the threshold that maximises a business metric, or meets a constraint (precision at least 90 %, at most 100 reviews a day), on validation data. scikit-learn's `TunedThresholdClassifierCV` automates the search.

Lesson: [Evaluation 05 · Imbalanced data](04-evaluation-and-tuning/05_imbalanced_data.ipynb)
</details>

**Q41. How would you explain a black-box model's predictions?**

<details><summary>Answer</summary>

Globally: permutation importance (which features the model relies on), partial dependence plots (average effect of a feature) and ICE curves (the effect for individual rows, revealing interactions). Locally: Shapley values (SHAP), which split one prediction into additive feature contributions. Caveats: correlated features share or hide credit, partial dependence averages over unrealistic combinations, and all of these describe the model, not causal effects in the world.

Lesson: [Evaluation 06 · Model interpretability](04-evaluation-and-tuning/06_model_interpretability.ipynb)
</details>

**Q42. Your offline metric improved, but the business metric did not. What do you check?**

<details><summary>Answer</summary>

Whether the offline metric is a good proxy (a better ROC-AUC can leave the decision at the chosen threshold unchanged), whether evaluation data match production (time period, population, leakage), calibration and the threshold, training/serving skew and latency, and whether the online test had enough power. Translating offline metrics into the business metric (money, conversions) before the launch avoids most surprises.

Lesson: [Practice 05 · ML system design](05-practice/05_ml_system_design.ipynb)
</details>

## 7. Pipelines, time series and recommenders (practice lessons 01-03)

**Q43. Why put preprocessing inside a scikit-learn Pipeline?**

<details><summary>Answer</summary>

Preprocessing steps learn from data (means, medians, vocabularies, selected features). Inside a pipeline they are refitted on each training fold during cross-validation, so nothing is learned from validation rows; selecting features on all rows before CV can make pure noise look predictive. The same object with the same learned values runs at training and prediction time, it can be tuned with `step__param` names, and it is saved and deployed as one file.

Lesson: [Practice 01 · Pipelines and column transformers](05-practice/01_pipelines_and_column_transformers.ipynb)
</details>

**Q44. What does a ColumnTransformer do, and how do you handle categories unseen in training?**

<details><summary>Answer</summary>

It applies different preprocessing to different column groups (impute and scale numbers, impute and one-hot encode categories, TF-IDF for a text column) and concatenates the results; unlisted columns are dropped unless `remainder="passthrough"`. For unseen categories, `OneHotEncoder(handle_unknown="ignore")` encodes them as all zeros, or `min_frequency` with `"infrequent_if_exist"` puts them in an "infrequent" bucket; the default `"error"` crashes the prediction. Count unseen categories as a monitoring signal.

Lesson: [Practice 01 · Pipelines and column transformers](05-practice/01_pipelines_and_column_transformers.ipynb)
</details>

**Q45. How do you save a model, and what are the risks?**

<details><summary>Answer</summary>

Save the whole fitted pipeline with joblib, plus metadata: library versions, input schema, training-data reference and metrics. Load it only with the same library versions (scikit-learn warns on mismatches). Pickle and joblib files execute code when loaded, so never load untrusted files; skops (with a type allow-list) or ONNX are safer exchange formats. A model registry versions these files.

Lesson: [Practice 01 · Pipelines and column transformers](05-practice/01_pipelines_and_column_transformers.ipynb)
</details>

**Q46. How do you validate a forecasting model?**

<details><summary>Answer</summary>

Never shuffle. Use walk-forward (rolling-origin) evaluation: train up to an origin, forecast the next h steps, score, move the origin forward, and average over many origins (`TimeSeriesSplit`). Use the same horizon, feature availability and refit frequency as in production, compare against naive and seasonal-naive baselines with a scaled metric such as MASE, and inspect per-fold errors as well as the average.

Lesson: [Practice 02 · Time series forecasting](05-practice/02_time_series_forecasting.ipynb)
</details>

**Q47. What is stationarity, and how do you make a series stationary?**

<details><summary>Answer</summary>

A stationary series has constant mean, variance and autocorrelation over time; classical models such as ARIMA assume it because they estimate fixed parameters from the past. Trends and seasonality break it. Remove a trend by differencing ($y_t - y_{t-1}$), a season by seasonal differencing ($y_t - y_{t-m}$), and growing variance with a log transform. Check with the ADF test and the autocorrelation function; do not over-difference.

Lesson: [Practice 02 · Time series forecasting](05-practice/02_time_series_forecasting.ipynb)
</details>

**Q48. How do you build lag features for a multi-step forecast without leakage?**

<details><summary>Answer</summary>

Every feature must be known at the forecast origin. For a 7-day horizon, use lags of at least 7 and rolling statistics of the shifted series (`y.shift(7).rolling(28).mean()`), never `y.rolling(28)`, which includes the target day. Calendar features and planned events are fine. Alternatives are a recursive strategy (feed predictions back as lags) or one model per horizon step. Tree models cannot extrapolate a trend, so predict differences or ratios to a recent value.

Lesson: [Practice 02 · Time series forecasting](05-practice/02_time_series_forecasting.ipynb)
</details>

**Q49. Explain ARIMA in plain words.**

<details><summary>Answer</summary>

Difference the series d times to make it stationary (the I), then model today's value as a linear combination of the last p values (AR) and the last q forecast errors (MA). SARIMA adds the same at a seasonal lag. Coefficients are estimated by maximum likelihood, forecasts come with prediction intervals that widen with the horizon, and orders are chosen from ACF/PACF plots, AIC or backtests. It suits single, regular series; gradient boosting on lag features suits many related series with external drivers.

Lesson: [Practice 02 · Time series forecasting](05-practice/02_time_series_forecasting.ipynb)
</details>

**Q50. Content-based versus collaborative filtering?**

<details><summary>Answer</summary>

Content-based filtering represents items by features and users by a profile of the features they liked; it works for new items and is explainable but stays close to known tastes. Collaborative filtering uses only the interaction matrix (users who behaved alike, items consumed by the same users); it finds non-obvious items but cannot handle new users or items. Matrix factorisation is the compact form of collaborative filtering; production systems combine both in a hybrid.

Lesson: [Practice 03 · Recommender systems basics](05-practice/03_recommender_systems_basics.ipynb)
</details>

**Q51. How is matrix factorisation trained for recommendations?**

<details><summary>Answer</summary>

Each user and item gets a vector of k latent factors; a rating is predicted as the global mean plus user and item biases plus the dot product of the vectors. The vectors minimise the squared error on the **observed** entries plus an L2 penalty, with alternating least squares (fix items and solve a ridge regression per user, then the reverse) or stochastic gradient descent. Plain SVD needs a complete matrix and treats missing ratings as zeros, which is wrong.

Lesson: [Practice 03 · Recommender systems basics](05-practice/03_recommender_systems_basics.ipynb)
</details>

**Q52. How do you evaluate a recommender, and what are the pitfalls?**

<details><summary>Answer</summary>

Offline: hold out interactions (ideally the most recent), produce top-k lists excluding seen items, and compute precision@k, recall@k and NDCG@k against a popularity baseline. Pitfalls: unobserved items count as irrelevant, logged data reflect what the old system showed (so offline metrics favour popular items and can rank a model that predicts *what people will watch* above one that predicts *what they will like*), and random splits leak the future. Confirm with an online A/B test.

Lesson: [Practice 03 · Recommender systems basics](05-practice/03_recommender_systems_basics.ipynb)
</details>

## 8. MLOps, system design and projects (practice lessons 04-06)

**Q53. What is MLOps, and why do ML systems need more than DevOps?**

<details><summary>Answer</summary>

MLOps applies DevOps practices (version control, CI/CD, monitoring, automation) to ML, plus what is specific to it: versioning data and models, experiment tracking, data validation, model gates, drift and performance monitoring, and retraining. An ML system's behaviour depends on data, which change without any code change, so a model can degrade silently while every service is healthy.

Lesson: [Practice 04 · MLOps essentials](05-practice/04_mlops_essentials.ipynb)
</details>

**Q54. What is the difference between data drift and concept drift, and how do you monitor each?**

<details><summary>Answer</summary>

Data drift is a change in the input distribution; it can be detected without labels by comparing features with the training reference (PSI, the KS statistic) and watching the prediction distribution. Concept drift is a change in the relationship between inputs and label; inputs can look identical, so only performance metrics computed when labels arrive reveal it. Alert on effect sizes with chosen thresholds, not on p-values, which become significant for trivial shifts in large samples.

Lesson: [Practice 04 · MLOps essentials](05-practice/04_mlops_essentials.ipynb)
</details>

**Q55. How do you release a new model version safely, and roll it back?**

<details><summary>Answer</summary>

Register it as a new version in a model registry, run a gate (fresh-data comparison against the champion with a margin, behavioural tests, latency and size checks), then deploy gradually: shadow mode (scores traffic, answers unused), a canary on a small share of traffic, then full rollout or an A/B test when the business effect must be measured. Serving loads an alias such as `champion`; rolling back means pointing the alias at the previous version, with no retraining.

Lesson: [Practice 04 · MLOps essentials](05-practice/04_mlops_essentials.ipynb)
</details>

**Q56. Batch or online serving: how do you decide?**

<details><summary>Answer</summary>

Batch when predictions can be computed in advance for known entities (nightly churn scores, weekly forecasts): cheaper, simpler, easier to monitor, but stale. Online when the input only exists at request time or the answer must reflect the latest context (fraud checks, search ranking): it needs a latency budget, scaling and fallbacks, and pays per-call overhead. A common hybrid precomputes heavy features in batch and runs a light model online.

Lesson: [Practice 04 · MLOps essentials](05-practice/04_mlops_essentials.ipynb)
</details>

**Q57. What is training/serving skew, and how do you prevent it?**

<details><summary>Answer</summary>

A difference between the features the model saw in training and those it receives in production, caused by separate code paths, different data sources or freshness, or training sets that joined feature values from after the label date. Prevent it with one feature definition shared by training and serving (a feature store with offline and online stores), point-in-time joins for training data, parity tests that compute features through both paths, and logging the served features for later training.

Lesson: [Practice 04 · MLOps essentials](05-practice/04_mlops_essentials.ipynb)
</details>

**Q58. Design a fraud-detection system: what are the key decisions?**

<details><summary>Answer</summary>

Decision: approve, step-up or decline within a latency budget of about 100 ms. Metrics: fraud losses and false declines in money, PR-AUC offline. Data: chargeback labels arrive weeks late and declined payments get none (keep an exploration slice). Features: velocity counts, deviation from the card's usual amount and location, computed only from the past by a stream processor into an online store. Model: gradient boosting plus rules. Decision rule: expected cost with calibrated probabilities, so the threshold depends on the amount. Monitoring: score distributions in real time, precision and recall as labels mature, frequent retraining against adaptive fraudsters.

Lesson: [Practice 05 · ML system design](05-practice/05_ml_system_design.ipynb)
</details>

**Q59. Why do search and feed ranking systems use several stages, and how do they handle position bias?**

<details><summary>Answer</summary>

No accurate model can score millions of items within a few hundred milliseconds, so retrieval (approximate nearest neighbours over embeddings, co-visitation, popularity) narrows the corpus to thousands, a light ranker to hundreds, a heavy ranker orders them, and re-ranking adds diversity and rules; early-stage recall caps final quality. Clicks are biased towards top positions, so training on raw clicks copies the old ranking: estimate examination probabilities (from randomised swaps) and weight clicks by their inverse (unbiased learning to rank), then confirm online.

Lesson: [Practice 05 · ML system design](05-practice/05_ml_system_design.ipynb)
</details>

**Q60. Walk me through an end-to-end ML project you would run on tabular data.**

<details><summary>Answer</summary>

Frame the decision, its costs and the success criterion; set aside a test set that mimics deployment (usually the latest period); explore only the training data; build baselines, including the current business rule; build one leak-free pipeline with engineered features; compare a linear model and gradient boosting with time-ordered cross-validation and tune; derive the threshold from the economics and check calibration; evaluate once on the test set in business terms; explain with permutation importance and partial dependence; audit performance by group; write a model card; plan monitoring and retraining.

Lesson: [Practice 06 · ML project end to end](05-practice/06_ml_project_end_to_end.ipynb)
</details>
