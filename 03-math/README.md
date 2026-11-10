# 03 · Math for data science

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

Math for data science assuming only basic calculus: functions and derivatives → gradients and gradient descent → linear algebra → probability → statistics and A/B testing → information theory. Each lesson gives the basic idea with visuals and small NumPy experiments, and links to deeper sources.

**Prerequisites:** basic calculus; [Python basics](../01-python/README.md) to run the notebooks.
**Format:** Jupyter notebooks with plots.

## Curriculum

### 01-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Functions and notation | Core | notebook | functions and graphs; linear/polynomial/exponential/log curves; Σ and Π; log rules (why log-likelihood) | planned |
| 02 | Derivatives refresher | Core | notebook | secant → tangent; rules; chain rule as a computational graph; derivatives of exp/log/sigmoid | planned |
| 03 | Partial derivatives and gradients | Core | notebook | 3-D surfaces and contours; partial derivatives; the gradient as an arrow field; directional derivative | planned |
| 04 | [Gradient descent](01-foundations/04_gradient_descent.ipynb) | Core | notebook | slope → update rule; gradient descent from scratch; learning-rate effects; 2-D trajectories; local minima; fitting a line by gradient descent | ready |
| 05 | Integrals and area | Core | notebook | integral as accumulation; numeric integration; link to densities and expectations | planned |

### 02-linear-algebra

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Vectors | Core | notebook | geometric vs numeric; norms (L1/L2 unit balls); dot product and cosine similarity (→ embeddings); projections | planned |
| 02 | Matrices and operations | Core | notebook | shapes; matrix–vector and matrix–matrix products (visual); transpose; identity; inverse; NumPy broadcasting | planned |
| 03 | Linear transformations and determinants | Core | notebook | matrices warping a grid (plots); composition; determinant as area scaling; singular matrices | planned |
| 04 | Linear systems and least squares | Core | notebook | Ax=b; rank; column space; projections; normal equations → linear regression (fit plot) | planned |
| 05 | Eigenvalues and eigenvectors | Core | notebook | invariant directions (visual); diagonalisation; covariance matrix; PageRank teaser | planned |
| 06 | SVD and PCA | Core | notebook | SVD intuition; low-rank image compression demo; PCA via SVD (principal axes on a scatter plot); explained variance | planned |
| 07 | Matrix calculus for ML | Core | notebook | gradients of vector functions; Jacobians; gradient of MSE; shape cheat sheet; link to backprop | planned |

### 03-probability

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Probability basics and counting | Core | notebook | sample spaces, events, axioms; permutations/combinations; simulation vs exact answers | planned |
| 02 | Conditional probability and Bayes | Core | notebook | conditioning; independence; total probability; Bayes (medical test, natural-frequency visual) | planned |
| 03 | Random variables | Core | notebook | PMF/PDF/CDF (plots); expectation; variance; linearity of expectation | planned |
| 04 | Common distributions | Core | notebook | Bernoulli, Binomial, Geometric, Poisson, Uniform, Normal, Exponential (Beta/Gamma light); where each shows up | planned |
| 05 | Joint distributions covariance correlation | Core | notebook | joint/marginal/conditional; covariance and correlation (scatter gallery); multivariate normal | planned |
| 06 | LLN and CLT | Core | notebook | convergence plot; sampling-distribution histograms; why the CLT matters for A/B tests | planned |
| 07 | MLE and MAP | Core | notebook | likelihood curves; MLE for a coin and a Gaussian; MAP and priors; MSE↔Gaussian and cross-entropy↔Bernoulli | planned |

### 04-statistics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Descriptive statistics | Core | notebook | centre/spread/shape; percentiles; box plots; robust statistics (median, MAD) | planned |
| 02 | Sampling and estimation | Core | notebook | sampling bias; sampling distributions; standard error; the bootstrap (visual) | planned |
| 03 | Confidence intervals | Core | notebook | 100-intervals simulation plot; z vs t; proportions; bootstrap CIs; misinterpretations | planned |
| 04 | Hypothesis testing | Core | notebook | H0/H1; test statistics; p-values as tail areas (visual); α; Type I/II errors; power curves; multiple testing | planned |
| 05 | Common statistical tests | Core | notebook | z/t tests (one-sample, two-sample, paired); chi-square; ANOVA; Mann–Whitney/Wilcoxon; proportion tests | planned |
| 06 | A/B testing | Core | notebook | design; primary and guardrail metrics; randomisation unit; sample size and power; analysis; peeking, SRM, novelty and network effects; CUPED teaser | planned |
| 07 | Regression and correlation statistics | Core | notebook | linear regression from a stats view (statsmodels); p-values; R²; residual diagnostics; confounders; Simpson's paradox (visual) | planned |
| 08 | Bayesian thinking | Core | notebook | prior→posterior; beta-binomial updating (plots); Bayesian A/B test; credible vs confidence intervals | planned |

### 05-information-and-numerics

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Entropy cross entropy KL | Core | notebook | information; entropy of a coin (plot); cross-entropy; KL divergence; why cross-entropy is the classification loss; perplexity | planned |
| 02 | Numerical computing essentials | Stretch | notebook | floating point; overflow/underflow; log-sum-exp; stable softmax; conditioning (light) | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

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
