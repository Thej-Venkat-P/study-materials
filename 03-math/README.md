# 03 · Math for data science

> **Status: complete (2026-11-21).** All 29 lessons and the interview bank (57 questions) are written, executed and checked; every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one. Every formula a lesson states is also checked numerically in a cell.

Math for data science assuming only basic calculus: functions and derivatives → gradients and gradient descent → linear algebra → probability → statistics and A/B testing → information theory. Each lesson gives the basic idea with visuals and small NumPy experiments, and links to deeper sources.

**Prerequisites:** basic calculus; [Python basics](../01-python/README.md) to run the notebooks.
**Format:** Jupyter notebooks with plots.

## What you need for ML (fast path)

Short on time? This route (about 16 lessons) covers what the machine-learning and deep-learning tracks lean on; come back for the rest when a later lesson points here.

1. **Calculus for training:** [02 derivatives](01-foundations/02_derivatives_refresher.ipynb) → [03 gradients](01-foundations/03_partial_derivatives_and_gradients.ipynb) → [04 gradient descent](01-foundations/04_gradient_descent.ipynb).
2. **Linear algebra for data and models:** [01 vectors](02-linear-algebra/01_vectors.ipynb) → [02 matrices](02-linear-algebra/02_matrices_and_operations.ipynb) → [04 least squares](02-linear-algebra/04_linear_systems_and_least_squares.ipynb) → [06 SVD and PCA](02-linear-algebra/06_svd_and_pca.ipynb) → [07 matrix calculus](02-linear-algebra/07_matrix_calculus_for_ml.ipynb).
3. **Probability for models and losses:** [02 Bayes](03-probability/02_conditional_probability_and_bayes.ipynb) → [04 common distributions](03-probability/04_common_distributions.ipynb) → [07 MLE and MAP](03-probability/07_mle_and_map.ipynb) → [entropy, cross-entropy and KL](05-information-and-numerics/01_entropy_cross_entropy_kl.ipynb).
4. **Statistics for evaluation and experiments:** [03 confidence intervals](04-statistics/03_confidence_intervals.ipynb) → [04 hypothesis testing](04-statistics/04_hypothesis_testing.ipynb) → [06 A/B testing](04-statistics/06_ab_testing.ipynb).

For data-science interviews add probability [01](03-probability/01_probability_basics_and_counting.ipynb), [05](03-probability/05_joint_distributions_covariance_correlation.ipynb) and [06](03-probability/06_lln_and_clt.ipynb), statistics [05](04-statistics/05_common_statistical_tests.ipynb) and [07](04-statistics/07_regression_and_correlation_statistics.ipynb), and the [interview bank](interview.md).

## Curriculum

### 01-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Functions and notation](01-foundations/01_functions_and_notation.ipynb) | Core | notebook | functions and graphs; linear/polynomial/exponential/log curves; Σ and Π; log rules (why log-likelihood) | ready |
| 02 | [Derivatives refresher](01-foundations/02_derivatives_refresher.ipynb) | Core | notebook | secant → tangent; rules; chain rule as a computational graph; derivatives of exp/log/sigmoid | ready |
| 03 | [Partial derivatives and gradients](01-foundations/03_partial_derivatives_and_gradients.ipynb) | Core | notebook | 3-D surfaces and contours; partial derivatives; the gradient as an arrow field; directional derivative | ready |
| 04 | [Gradient descent](01-foundations/04_gradient_descent.ipynb) | Core | notebook | slope → update rule; gradient descent from scratch; learning-rate effects; 2-D trajectories; local minima; fitting a line by gradient descent | ready |
| 05 | [Integrals and area](01-foundations/05_integrals_and_area.ipynb) | Core | notebook | integral as accumulation; numeric integration; link to densities and expectations | ready |

### 02-linear-algebra

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Vectors](02-linear-algebra/01_vectors.ipynb) | Core | notebook | geometric vs numeric; norms (L1/L2 unit balls); dot product and cosine similarity (→ embeddings); projections | ready |
| 02 | [Matrices and operations](02-linear-algebra/02_matrices_and_operations.ipynb) | Core | notebook | shapes; matrix–vector and matrix–matrix products (visual); transpose; identity; inverse; NumPy broadcasting | ready |
| 03 | [Linear transformations and determinants](02-linear-algebra/03_linear_transformations_and_determinants.ipynb) | Core | notebook | matrices warping a grid (plots); composition; determinant as area scaling; singular matrices | ready |
| 04 | [Linear systems and least squares](02-linear-algebra/04_linear_systems_and_least_squares.ipynb) | Core | notebook | Ax=b; rank; column space; projections; normal equations → linear regression (fit plot) | ready |
| 05 | [Eigenvalues and eigenvectors](02-linear-algebra/05_eigenvalues_and_eigenvectors.ipynb) | Core | notebook | invariant directions (visual); diagonalisation; covariance matrix; PageRank teaser | ready |
| 06 | [SVD and PCA](02-linear-algebra/06_svd_and_pca.ipynb) | Core | notebook | SVD intuition; low-rank image compression demo; PCA via SVD (principal axes on a scatter plot); explained variance | ready |
| 07 | [Matrix calculus for ML](02-linear-algebra/07_matrix_calculus_for_ml.ipynb) | Core | notebook | gradients of vector functions; Jacobians; gradient of MSE; shape cheat sheet; link to backprop | ready |

### 03-probability

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Probability basics and counting](03-probability/01_probability_basics_and_counting.ipynb) | Core | notebook | sample spaces, events, axioms; permutations/combinations; simulation vs exact answers | ready |
| 02 | [Conditional probability and Bayes](03-probability/02_conditional_probability_and_bayes.ipynb) | Core | notebook | conditioning; independence; total probability; Bayes (medical test, natural-frequency visual) | ready |
| 03 | [Random variables](03-probability/03_random_variables.ipynb) | Core | notebook | PMF/PDF/CDF (plots); expectation; variance; linearity of expectation | ready |
| 04 | [Common distributions](03-probability/04_common_distributions.ipynb) | Core | notebook | Bernoulli, Binomial, Geometric, Poisson, Uniform, Normal, Exponential (Beta/Gamma light); where each shows up | ready |
| 05 | [Joint distributions covariance correlation](03-probability/05_joint_distributions_covariance_correlation.ipynb) | Core | notebook | joint/marginal/conditional; covariance and correlation (scatter gallery); multivariate normal | ready |
| 06 | [LLN and CLT](03-probability/06_lln_and_clt.ipynb) | Core | notebook | convergence plot; sampling-distribution histograms; why the CLT matters for A/B tests | ready |
| 07 | [MLE and MAP](03-probability/07_mle_and_map.ipynb) | Core | notebook | likelihood curves; MLE for a coin and a Gaussian; MAP and priors; MSE↔Gaussian and cross-entropy↔Bernoulli | ready |

### 04-statistics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Descriptive statistics](04-statistics/01_descriptive_statistics.ipynb) | Core | notebook | centre/spread/shape; percentiles; box plots; robust statistics (median, MAD) | ready |
| 02 | [Sampling and estimation](04-statistics/02_sampling_and_estimation.ipynb) | Core | notebook | sampling bias; sampling distributions; standard error; the bootstrap (visual) | ready |
| 03 | [Confidence intervals](04-statistics/03_confidence_intervals.ipynb) | Core | notebook | 100-intervals simulation plot; z vs t; proportions; bootstrap CIs; misinterpretations | ready |
| 04 | [Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb) | Core | notebook | H0/H1; test statistics; p-values as tail areas (visual); α; Type I/II errors; power curves; multiple testing | ready |
| 05 | [Common statistical tests](04-statistics/05_common_statistical_tests.ipynb) | Core | notebook | z/t tests (one-sample, two-sample, paired); chi-square; ANOVA; Mann–Whitney/Wilcoxon; proportion tests | ready |
| 06 | [A/B testing](04-statistics/06_ab_testing.ipynb) | Core | notebook | design; primary and guardrail metrics; randomisation unit; sample size and power; analysis; peeking, SRM, novelty and network effects; CUPED teaser | ready |
| 07 | [Regression and correlation statistics](04-statistics/07_regression_and_correlation_statistics.ipynb) | Core | notebook | linear regression from a stats view (statsmodels); p-values; R²; residual diagnostics; confounders; Simpson's paradox (visual) | ready |
| 08 | [Bayesian thinking](04-statistics/08_bayesian_thinking.ipynb) | Core | notebook | prior→posterior; beta-binomial updating (plots); Bayesian A/B test; credible vs confidence intervals | ready |

### 05-information-and-numerics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Entropy, cross-entropy and KL divergence](05-information-and-numerics/01_entropy_cross_entropy_kl.ipynb) | Core | notebook | information; entropy of a coin (plot); cross-entropy; KL divergence; why cross-entropy is the classification loss; perplexity | ready |
| 02 | [Numerical computing essentials](05-information-and-numerics/02_numerical_computing_essentials.ipynb) | Stretch | notebook | floating point; overflow/underflow; log-sum-exp; stable softmax; conditioning (light) | ready |

## Track files

- [`interview.md`](interview.md) — 57 interview questions in 13 topic groups (calculus and linear algebra → probability → statistics and A/B testing → Bayesian thinking → information theory) with collapsible answers, each linked to the lesson that teaches it

## Sources and further study

Links are checked online before the track is marked complete.

- [3Blue1Brown](https://www.3blue1brown.com/)
- [Khan Academy math](https://www.khanacademy.org/math)
- [MIT 18.06 Linear Algebra](https://ocw.mit.edu/courses/18-06-linear-algebra-spring-2010/)
- [MIT 18.05 Probability & Statistics](https://ocw.mit.edu/courses/18-05-introduction-to-probability-and-statistics-spring-2022/)
- [Seeing Theory](https://seeing-theory.brown.edu/)
- [StatQuest](https://statquest.org/)
- [Mathematics for Machine Learning (book)](https://mml-book.github.io/)
- [OpenIntro Statistics](https://www.openintro.org/book/os/)
- [Think Stats / Think Bayes](https://greenteapress.com/wp/)
- [The Matrix Calculus You Need for DL](https://explained.ai/matrix-calculus/)
- [Immersive Math](https://immersivemath.com/ila/)
- [D2L math appendix](https://d2l.ai/chapter_appendix-mathematics-for-deep-learning/)
- [Ruder — overview of GD optimisation (arXiv 1609.04747)](https://arxiv.org/abs/1609.04747)
- [Distill — Why Momentum Really Works](https://distill.pub/2017/momentum/)
