# Math for data science — interview question bank

**03 · Math › Interview bank** · 57 questions · Level: Core · updated: 2026-11-21

**How to use this bank.** Fifty-seven questions in thirteen groups that follow the track in order: calculus and optimisation, linear algebra, probability, statistics, A/B testing, regression, Bayesian thinking, and information theory. Most of the weight is on probability, statistics and experimentation, because that is where data-science interviews dig deepest. Cover the answer, say yours out loud as if to an interviewer (aim for 60 to 90 seconds, with one number or one concrete example), then open the answer and compare. Every question ends with the lesson that teaches it; go back there when your answer was thin. Questions with numbers are worth practising on paper first.

---

## 1. Calculus and optimisation

**Q1. Why do we maximise the log-likelihood rather than the likelihood itself?**

<details><summary>Answer</summary>

The likelihood of independent observations is a product of many probabilities, which underflows to 0 in floating point and is awkward to differentiate. The logarithm turns the product into a sum, which is numerically stable and gives simple gradients. Because log is strictly increasing, the parameter that maximises the log-likelihood also maximises the likelihood, so nothing is lost. Minimising the *negative* log-likelihood is exactly what "training with cross-entropy loss" means.

Lesson: [01 · Functions and notation](01-foundations/01_functions_and_notation.ipynb)
</details>

**Q2. State the chain rule. Why is it central to training neural networks?**

<details><summary>Answer</summary>

For a composition $y = f(g(x))$, $\frac{dy}{dx} = f'(g(x))\,g'(x)$: the rates of change multiply along the chain. A neural network is a long composition of simple functions, and backpropagation is the chain rule applied systematically from the loss back to every weight, reusing intermediate products so that all gradients cost about as much as one forward pass.

Lesson: [02 · Derivatives refresher](01-foundations/02_derivatives_refresher.ipynb)
</details>

**Q3. What is the gradient, and why does it point in the direction of steepest ascent?**

<details><summary>Answer</summary>

The gradient $\nabla f$ is the vector of partial derivatives. The rate of change of $f$ in a unit direction $\mathbf{u}$ is the directional derivative $\nabla f \cdot \mathbf{u} = \lVert\nabla f\rVert \cos\theta$, which is largest when $\mathbf{u}$ points along $\nabla f$ ($\theta = 0$). So the gradient points uphill fastest, its length is that steepest slope, and $-\nabla f$ is the steepest way down, the direction gradient descent follows.

Lesson: [03 · Partial derivatives and gradients](01-foundations/03_partial_derivatives_and_gradients.ipynb)
</details>

**Q4. How do you choose a learning rate, and what happens if it is wrong?**

<details><summary>Answer</summary>

Too small and training crawls; too large and the updates overshoot the minimum, oscillate or diverge (the loss grows or becomes NaN). In practice: try values on a log scale (1e-4, 1e-3, 1e-2, …), watch the loss curve, use a learning-rate finder or a schedule (warm-up then decay), and prefer adaptive optimisers such as Adam. Feature scaling helps because it makes one learning rate suit every direction.

Lesson: [04 · Gradient descent](01-foundations/04_gradient_descent.ipynb)
</details>

## 2. Linear algebra

**Q5. Cosine similarity or Euclidean distance for comparing embeddings: how do you choose?**

<details><summary>Answer</summary>

Cosine similarity, $\frac{\mathbf{a}\cdot\mathbf{b}}{\lVert\mathbf{a}\rVert\lVert\mathbf{b}\rVert}$, compares directions and ignores length, which suits embeddings where the norm carries little meaning (text length, frequency). Euclidean distance also counts length differences. For unit-normalised vectors the two are equivalent: $\lVert\mathbf{a} - \mathbf{b}\rVert^2 = 2 - 2\cos\theta$, which is why vector databases normalise once and then use a fast dot product.

Lesson: [01 · Vectors](02-linear-algebra/01_vectors.ipynb)
</details>

**Q6. Derive the closed-form solution of linear regression. Why not compute the inverse in practice?**

<details><summary>Answer</summary>

Minimising $\lVert X\boldsymbol\beta - \mathbf{y}\rVert^2$ means making the residual orthogonal to the column space of $X$: $X^\top(\mathbf{y} - X\boldsymbol\beta) = 0$, the normal equations, so $\hat{\boldsymbol\beta} = (X^\top X)^{-1}X^\top\mathbf{y}$ when $X$ has full column rank. Explicit inverses are slower and less accurate; solvers use factorisations (`np.linalg.solve`, QR or `lstsq`), and with near-collinear features ridge regression adds $\lambda I$ to make the system well conditioned.

Lesson: [04 · Linear systems and least squares](02-linear-algebra/04_linear_systems_and_least_squares.ipynb)
</details>

**Q7. What are eigenvectors and eigenvalues, and where do they show up in machine learning?**

<details><summary>Answer</summary>

An eigenvector of $A$ is a direction that $A$ only stretches: $A\mathbf{v} = \lambda\mathbf{v}$, with the eigenvalue $\lambda$ as the stretch factor. They appear in PCA (eigenvectors of the covariance matrix are the principal axes), in optimisation (the Hessian's eigenvalues set curvature and the stable learning rate), in PageRank and Markov chains (the stationary distribution is an eigenvector with eigenvalue 1), and in spectral clustering.

Lesson: [05 · Eigenvalues and eigenvectors](02-linear-algebra/05_eigenvalues_and_eigenvectors.ipynb)
</details>

**Q8. Walk me through PCA. Why centre the data, and how many components do you keep?**

<details><summary>Answer</summary>

Centre each feature (and usually scale it), compute the SVD $X = U\Sigma V^\top$; the rows of $V^\top$ are the principal directions, and $\sigma_i^2/(n - 1)$ are the variances along them. Centring matters because otherwise the first component points at the mean instead of along the spread. Keep enough components to explain a target share of the variance (say 90–95 %), look for an elbow in the scree plot, or choose by downstream performance. Limits: PCA is linear, sensitive to scaling and outliers, and maximises variance, not class separation.

Lesson: [06 · SVD and PCA](02-linear-algebra/06_svd_and_pca.ipynb)
</details>

**Q9. Derive the gradient of the mean squared error for linear regression.**

<details><summary>Answer</summary>

With $L(\mathbf{w}) = \frac{1}{n}\lVert X\mathbf{w} - \mathbf{y}\rVert^2$, expand and differentiate (or use the chain rule with the residual $\mathbf{r} = X\mathbf{w} - \mathbf{y}$): $\nabla L = \frac{2}{n}X^\top(X\mathbf{w} - \mathbf{y})$. Shapes check: $X^\top$ is $d \times n$ and the residual $n \times 1$, so the gradient is $d \times 1$ like $\mathbf{w}$. Setting it to zero gives the normal equations of Q6. Check it numerically with finite differences.

Lesson: [07 · Matrix calculus for ML](02-linear-algebra/07_matrix_calculus_for_ml.ipynb)
</details>

## 3. Probability and Bayes' rule

**Q10. A disease affects 1 in 1 000 people. A test has 99 % sensitivity and 99 % specificity. You test positive. What is the probability that you have the disease?**

<details><summary>Answer</summary>

About 9 %. Bayes: $P(D \mid +) = \frac{0.99 \times 0.001}{0.99 \times 0.001 + 0.01 \times 0.999} \approx 0.09$. In natural frequencies: of 100 000 people, 100 are sick and 99 test positive; of the 99 900 healthy, 999 test positive. Only 99 of the 1 098 positives are sick. The low base rate dominates; the same logic explains why fraud and anomaly alerts are mostly false alarms.

Lesson: [02 · Conditional probability and Bayes](03-probability/02_conditional_probability_and_bayes.ipynb)
</details>

**Q11. What is the difference between independent and mutually exclusive events?**

<details><summary>Answer</summary>

Mutually exclusive events cannot happen together: $P(A \cap B) = 0$. Independent events don't inform each other: $P(A \cap B) = P(A)P(B)$. Two events with positive probability can't be both, because if they exclude each other, learning that $A$ happened tells you $B$ did not, which is strong dependence.

Lesson: [02 · Conditional probability and Bayes](03-probability/02_conditional_probability_and_bayes.ipynb)
</details>

**Q12. Monty Hall: should you switch doors?**

<details><summary>Answer</summary>

Yes: switching wins with probability 2/3. Your first pick is right 1/3 of the time; the host, who knows where the car is and always opens a goat door and always offers the switch, then concentrates the remaining 2/3 on the other closed door. The answer depends on those assumptions: if the host opened a door at random and happened to reveal a goat, switching would win only 1/2 of the time. A quick simulation settles arguments.

Lesson: [02 · Conditional probability and Bayes](03-probability/02_conditional_probability_and_bayes.ipynb)
</details>

**Q13. How many people do you need for a better-than-even chance that two share a birthday?**

<details><summary>Answer</summary>

23. Compute the complement: the probability that $k$ people all have different birthdays is $\frac{365}{365}\cdot\frac{364}{365}\cdots\frac{365 - k + 1}{365}$, which drops below 0.5 at $k = 23$. It is so few because the number of *pairs* grows like $k^2/2$ (253 pairs for 23 people). The same arithmetic sizes hash tables and explains collisions of short IDs.

Lesson: [01 · Probability basics and counting](03-probability/01_probability_basics_and_counting.ipynb)
</details>

**Q14. $n$ people throw their hats in a pile and each takes one at random. What is the expected number of people who get their own hat?**

<details><summary>Answer</summary>

Exactly 1, for any $n$. Let $I_j$ indicate that person $j$ gets their own hat; $P(I_j = 1) = 1/n$. By **linearity of expectation**, $E[\sum I_j] = n \cdot 1/n = 1$, even though the indicators are dependent. Linearity solves many "expected number of …" puzzles without computing any distribution.

Lesson: [03 · Random variables](03-probability/03_random_variables.ipynb)
</details>

## 4. Distributions and dependence

**Q15. What are the mean and variance of a Binomial($n$, $p$)? How precise is an accuracy measured on 500 test examples?**

<details><summary>Answer</summary>

$np$ and $np(1 - p)$: a binomial count is a sum of $n$ independent Bernoulli indicators. The measured accuracy $K/n$ has SD $\sqrt{p(1 - p)/n}$; at 90 % accuracy and 500 examples that is about 0.013, so two models 1 point apart on that test set are not reliably different.

Lesson: [04 · Common distributions](03-probability/04_common_distributions.ipynb)
</details>

**Q16. How are the Poisson and exponential distributions related? What does "memoryless" mean?**

<details><summary>Answer</summary>

If events arrive independently at a constant rate $\lambda$, the count in a window of length $t$ is Poisson($\lambda t$) and the gaps between events are exponential with mean $1/\lambda$: two views of one process. Memoryless: $P(T > s + t \mid T > s) = P(T > t)$; having waited does not shorten the remaining wait. The exponential is the only continuous memoryless distribution (the geometric is the discrete one).

Lesson: [04 · Common distributions](03-probability/04_common_distributions.ipynb)
</details>

**Q17. $X$ and $Y$ have variances 4 and 9 and correlation 0.5. What is $\operatorname{Var}(X - Y)$?**

<details><summary>Answer</summary>

$\operatorname{Var}(X - Y) = \operatorname{Var}X + \operatorname{Var}Y - 2\operatorname{Cov}(X, Y)$, and $\operatorname{Cov} = \rho\,\sigma_X\sigma_Y = 0.5 \cdot 2 \cdot 3 = 3$. So $4 + 9 - 6 = 7$. Positive correlation makes differences *less* variable, which is why paired designs and CUPED gain power.

Lesson: [05 · Joint distributions, covariance and correlation](03-probability/05_joint_distributions_covariance_correlation.ipynb)
</details>

**Q18. If two variables have zero correlation, are they independent?**

<details><summary>Answer</summary>

Not necessarily. Correlation measures only *linear* association: with $X$ symmetric around 0 and $Y = X^2$, the correlation is 0 although $Y$ is a function of $X$. Independence implies zero correlation, not the reverse (jointly normal variables are the exception). Plot the data, and use rank correlation or mutual information for non-linear dependence.

Lesson: [05 · Joint distributions, covariance and correlation](03-probability/05_joint_distributions_covariance_correlation.ipynb)
</details>

**Q19. Would you model API latency with a normal distribution?**

<details><summary>Answer</summary>

Usually not: latency is positive and right-skewed with a long tail, so a fitted normal predicts negative values and underestimates the p99. Report percentiles directly, or model the log (log-normal) or use a Gamma. The *mean* latency over many requests is approximately normal by the CLT, which is what makes A/B comparisons of averages work.

Lesson: [04 · Common distributions](03-probability/04_common_distributions.ipynb)
</details>

## 5. Limit theorems and likelihood

**Q20. State the law of large numbers and the central limit theorem. How do they differ?**

<details><summary>Answer</summary>

The LLN says the sample mean converges to the true mean as $n$ grows. The CLT says *how* it fluctuates around it on the way: for independent observations with finite variance, $\bar X$ is approximately normal with SD $\sigma/\sqrt{n}$, whatever the shape of the individual data. LLN: where it ends up; CLT: the shape and size of the error, which is what confidence intervals and tests need.

Lesson: [06 · LLN and CLT](03-probability/06_lln_and_clt.ipynb)
</details>

**Q21. Why does the CLT matter for A/B testing, and when can it fail you?**

<details><summary>Answer</summary>

A/B tests compare means (conversion rates, revenue per user) of thousands of users; the CLT makes each mean, and their difference, approximately normal, so z and t tests and intervals are valid even when individual values are skewed or binary. It can fail with heavy tails (a few whales dominate revenue, so convergence is slow), with small samples of skewed data, with dependent observations (many events per user analysed as independent), and for statistics other than means (extreme percentiles).

Lesson: [06 · LLN and CLT](03-probability/06_lln_and_clt.ipynb)
</details>

**Q22. What is the difference between MLE and MAP? How is L2 regularisation related to a prior?**

<details><summary>Answer</summary>

MLE picks the parameter that maximises the likelihood of the data. MAP maximises likelihood × prior, i.e. the posterior's peak; with a flat prior they coincide, and with lots of data the prior's influence fades. Adding $\lambda\lVert\mathbf{w}\rVert^2$ to the loss is MAP with a zero-mean Gaussian prior on the weights (L1 corresponds to a Laplace prior, which favours exact zeros).

Lesson: [07 · MLE and MAP](03-probability/07_mle_and_map.ipynb)
</details>

**Q23. Why is MSE the standard loss for regression and cross-entropy for classification?**

<details><summary>Answer</summary>

Both are negative log-likelihoods. If $y = f(x) + \varepsilon$ with Gaussian noise, maximising the likelihood is minimising squared error. If the label is Bernoulli (or categorical) with predicted probability $p$, the negative log-likelihood is the (binary) cross-entropy. Each loss is the MLE under a natural noise model for its kind of target, and cross-entropy also gives well-behaved gradients for sigmoid/softmax outputs.

Lesson: [07 · MLE and MAP](03-probability/07_mle_and_map.ipynb)
</details>

## 6. Descriptive statistics and estimation

**Q24. When would you report the median instead of the mean? Why do teams track p95 and p99 latency?**

<details><summary>Answer</summary>

For skewed data or data with outliers (income, latency, order values), the median describes the typical case and is robust, while the mean can be pulled far by a few extremes. Percentiles describe the tail: an average latency of 200 ms can hide 1 % of requests taking 5 seconds, and those slow requests are what users notice and what SLOs are written for. Report the mean when totals matter (revenue).

Lesson: [01 · Descriptive statistics](04-statistics/01_descriptive_statistics.ipynb)
</details>

**Q25. Why does the sample variance divide by $n - 1$?**

<details><summary>Answer</summary>

Deviations are measured from the sample mean, which is fitted to the same data and sits closer to the points than the true mean does, so the sum of squared deviations is too small on average. Dividing by $n - 1$ (Bessel's correction) makes the variance estimate unbiased; one degree of freedom was used up estimating the mean. The difference matters only for small samples.

Lesson: [01 · Descriptive statistics](04-statistics/01_descriptive_statistics.ipynb)
</details>

**Q26. What is the difference between the standard deviation and the standard error?**

<details><summary>Answer</summary>

The SD describes the spread of individual observations; it doesn't shrink with more data. The standard error is the SD of an *estimate* (such as the sample mean) across repeated samples, $\sigma/\sqrt{n}$ for a mean; it shrinks as $n$ grows. Error bars on a mean or a conversion rate should show the SE (or a CI built from it), not the SD.

Lesson: [02 · Sampling and estimation](04-statistics/02_sampling_and_estimation.ipynb)
</details>

**Q27. Explain the bootstrap. When does it fail?**

<details><summary>Answer</summary>

Treat the sample as a stand-in for the population: resample $n$ values with replacement thousands of times, recompute the statistic each time, and use the spread of those values as its standard error (or their percentiles as an interval). It works for medians, percentiles and ratios that have no simple formula. It fails or misleads for very small samples, for extremes (the maximum, p99 from few points), for dependent data unless you resample the independent unit (users, blocks of time), and when the sample itself is biased.

Lesson: [02 · Sampling and estimation](04-statistics/02_sampling_and_estimation.ipynb)
</details>

## 7. Confidence intervals

**Q28. What does a 95 % confidence interval mean?**

<details><summary>Answer</summary>

It comes from a procedure that, over many repeated samples, produces intervals containing the true parameter 95 % of the time. For one computed interval the parameter is either inside or not; the 95 % describes the method. It is not "95 % of the data lie inside", and (in frequentist terms) not "a 95 % probability that this interval contains the parameter"; that statement needs a Bayesian credible interval.

Lesson: [03 · Confidence intervals](04-statistics/03_confidence_intervals.ipynb)
</details>

**Q29. When do you use a t-interval instead of a z-interval?**

<details><summary>Answer</summary>

Whenever the standard deviation is estimated from the same data, which is almost always. Plugging in $s$ for $\sigma$ adds uncertainty; $(\bar x - \mu)/(s/\sqrt{n})$ follows a t distribution with $n - 1$ degrees of freedom, whose critical value is larger (2.78 for $n = 5$, 2.05 for $n = 30$). With $n = 5$, using 1.96 gives only about 88 % coverage. For large $n$ the two coincide.

Lesson: [03 · Confidence intervals](04-statistics/03_confidence_intervals.ipynb)
</details>

**Q30. A new feature had 0 errors in 300 sessions. What can you say about its error rate?**

<details><summary>Answer</summary>

Not that it is zero. The rule of three gives an approximate 95 % upper bound of $3/n = 1\%$ (from solving $(1 - p)^n = 0.05$). Wilson or Clopper–Pearson intervals give the same order of magnitude; the textbook Wald interval would wrongly collapse to $[0, 0]$.

Lesson: [03 · Confidence intervals](04-statistics/03_confidence_intervals.ipynb)
</details>

**Q31. How many users do you need to estimate a conversion rate to within ±1 percentage point at 95 % confidence?**

<details><summary>Answer</summary>

$n = z^2 p(1 - p)/E^2$. Without prior knowledge use $p = 0.5$: $1.96^2 \times 0.25 / 0.01^2 \approx 9\,604$. If the rate is known to be around 5 %, about 1 825 suffice. Halving the margin needs four times the users.

Lesson: [03 · Confidence intervals](04-statistics/03_confidence_intervals.ipynb)
</details>

## 8. Hypothesis testing

**Q32. Explain a p-value to a product manager. What is it not?**

<details><summary>Answer</summary>

"If the change did nothing, the p-value is how often we would still see a difference at least this large just from random variation between users." It is not the probability that the change does nothing, not the probability that the result is a fluke, and not a measure of effect size: a tiny effect with a huge sample has a tiny p-value.

Lesson: [04 · Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb)
</details>

**Q33. What are Type I and Type II errors and power? What increases power?**

<details><summary>Answer</summary>

Type I: rejecting a true null (false positive), rate $\alpha$. Type II: missing a real effect (false negative), rate $\beta$. Power $= 1 - \beta$, the probability of detecting a given real effect. Power grows with the effect size, the sample size, $\alpha$, and lower metric variance (better metrics, paired designs, CUPED). Experiments are usually sized for 80 % power at the minimum detectable effect.

Lesson: [04 · Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb)
</details>

**Q34. You checked 20 metrics and one has $p = 0.04$. What do you conclude?**

<details><summary>Answer</summary>

Very little: with 20 independent null metrics, the chance that at least one has $p < 0.05$ is $1 - 0.95^{20} \approx 64\%$. Unless it was the pre-registered primary metric, treat it as a hypothesis for a new test. Formally, Bonferroni requires $p < 0.05/20 = 0.0025$ (controls any false positive); Benjamini–Hochberg controls the false discovery rate and is less strict.

Lesson: [04 · Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb)
</details>

**Q35. Your test with 4 million users shows +0.1 % conversion with $p = 0.001$. Ship it?**

<details><summary>Answer</summary>

Not on the p-value alone. With that many users, tiny effects become significant. Compare the effect and its confidence interval with the minimum effect that pays for the change (engineering cost, complexity, risk), check guardrails, and consider novelty. Statistical significance answers "is it non-zero?"; the decision needs "is it big enough?".

Lesson: [04 · Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb)
</details>

**Q36. When is a one-sided test appropriate?**

<details><summary>Answer</summary>

Only when an effect in the other direction would lead to the same decision as no effect, and you decided that before seeing the data (for example a non-inferiority check on a guardrail). Otherwise use two-sided: choosing the side after looking halves the p-value and doubles the real false-positive rate.

Lesson: [04 · Hypothesis testing](04-statistics/04_hypothesis_testing.ipynb)
</details>

## 9. Choosing a test

**Q37. Student's or Welch's t test for two groups?**

<details><summary>Answer</summary>

Welch's, by default. Student's test pools the variances and assumes they are equal; when they differ, especially with unequal group sizes, its false-positive rate can be far from $\alpha$ (29 % instead of 5 % in a simple simulation). Welch uses each group's own variance and adjusted degrees of freedom, and loses almost nothing when variances are equal. SciPy's default is Student's: pass `equal_var=False`.

Lesson: [05 · Common statistical tests](04-statistics/05_common_statistical_tests.ipynb)
</details>

**Q38. When do you use a paired test, and what happens if you ignore the pairing?**

<details><summary>Answer</summary>

When each observation in one condition is matched to one in the other: the same user before and after, the same items scored by two models. The paired test analyses the differences, removing the between-unit variation. Ignoring the pairing leaves that variation in the standard error and can turn a decisive result ($p = 0.0007$) into "no effect" ($p = 0.6$).

Lesson: [05 · Common statistical tests](04-statistics/05_common_statistical_tests.ipynb)
</details>

**Q39. How do you test whether two variants have different conversion rates?**

<details><summary>Answer</summary>

A two-proportion z test: $z = (\hat p_B - \hat p_A)/\sqrt{\hat p(1 - \hat p)(1/n_A + 1/n_B)}$ with the pooled rate $\hat p$ under $H_0$, plus a confidence interval for the difference using the unpooled SE. It is the same test as a chi-square test on the 2×2 table ($\chi^2 = z^2$). With small counts use Fisher's exact test; always analyse at the randomisation unit.

Lesson: [05 · Common statistical tests](04-statistics/05_common_statistical_tests.ipynb)
</details>

**Q40. When would you use Mann–Whitney instead of a t test, and what does it test?**

<details><summary>Answer</summary>

For ordinal data, small non-normal samples, or heavy-tailed data with outliers where typical values matter. It ranks all values and tests whether one group tends to produce larger values, $P(X > Y) \ne 0.5$. It is not a test of means, and it tests medians only if the distributions have the same shape. For metrics that are summed (revenue), the mean is usually the target, so keep the t test with large samples.

Lesson: [05 · Common statistical tests](04-statistics/05_common_statistical_tests.ipynb)
</details>

## 10. A/B testing

**Q41. Walk me through the design of an A/B test for a new checkout flow.**

<details><summary>Answer</summary>

Hypothesis (the flow raises purchase conversion); one primary metric (conversion of users reaching checkout); guardrails with limits (revenue per user, latency, errors, refunds); randomisation by user with a salted hash of the user ID; trigger on users who reach checkout; α = 0.05, 80 % power and an MDE from business value; sample size and a duration in whole weeks. Before analysis: SRM and data-quality checks. Then the effect with its CI, guardrails against their limits, and the decision rule agreed in advance.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q42. How do you compute the sample size for an A/B test, and what drives it?**

<details><summary>Answer</summary>

Per group, $n = (z_{1-\alpha/2} + z_{1-\beta})^2(\sigma_A^2 + \sigma_B^2)/\delta^2$, about $16\sigma^2/\delta^2$ for α = 0.05 and 80 % power; for proportions $\sigma^2 = p(1 - p)$. Example: 5 % → 5.5 % needs about 31 000 users per group. It scales with the variance and with $1/\delta^2$ (halving the MDE quadruples $n$), and rare events need more users for the same relative lift. Verify with a power library or a simulation.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q43. What is peeking, and how do you monitor a test safely?**

<details><summary>Answer</summary>

Checking the p-value repeatedly and stopping at the first $p < 0.05$. Under the null the p-value wanders, so with 20 looks about 25 % of A/A tests would be declared winners. Options: a fixed horizon with one analysis; group-sequential designs with stricter interim boundaries (Pocock, O'Brien–Fleming); always-valid sequential tests (mSPRT). Monitoring for bugs and guardrail disasters is fine.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q44. What is a sample ratio mismatch, and what do you do about it?**

<details><summary>Answer</summary>

The observed split between arms differs from the designed one by more than chance (chi-square goodness-of-fit test, typically flagged at $p < 0.001$). It means users were lost or added differently by arm (crashes before logging, redirects, bot filtering, ID mismatches), so the arms are no longer comparable and the metrics are biased. Don't analyse or "correct" it: find the cause by slicing the SRM by browser, platform and day, fix it, and rerun.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q45. What is a novelty effect, and how would you detect it?**

<details><summary>Answer</summary>

Users react to something new because it is new, so an early lift fades (the opposite, change aversion or primacy, makes an early effect grow). A short test then reports the honeymoon. Detect it by plotting the treatment effect by day or by exposure count, comparing new and existing users, running at least two full weeks, and keeping a long-term holdout for big launches.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q46. How would you test a change in a two-sided marketplace or a social network?**

<details><summary>Answer</summary>

User-level randomisation breaks when users affect each other (shared drivers or stock, content seen across arms): the difference is biased, often overstated. Randomise at a level that contains the interference: cities or regions (geo experiments), time slices of the whole market (switchback experiments), or graph clusters. Fewer, larger units mean less power, so plan longer runs and analyse at the cluster level.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q47. How does CUPED reduce variance without biasing the result?**

<details><summary>Answer</summary>

It adjusts each user's metric with a pre-experiment covariate $X$, usually the same metric before the test: $Y - \theta(X - \bar X)$ with $\theta = \operatorname{Cov}(X, Y)/\operatorname{Var}(X)$. The variance falls by a factor $1 - \rho^2$ (half with $\rho = 0.7$, as good as doubling the sample). Because $X$ was measured before randomisation it is independent of the arm, so the expected difference between arms is unchanged.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

**Q48. You randomise users but your metric is click-through rate per page view. What can go wrong?**

<details><summary>Answer</summary>

The analysis unit (page views) differs from the randomisation unit (users). Page views from the same user are correlated, so treating them as independent makes the standard error too small and inflates false positives. Use a ratio metric with the variance computed at the user level, via the delta method or a bootstrap over users, or aggregate to one value per user first.

Lesson: [06 · A/B testing](04-statistics/06_ab_testing.ipynb)
</details>

## 11. Regression

**Q49. What do a regression coefficient's p-value and the model's $R^2$ tell you, and what don't they?**

<details><summary>Answer</summary>

The p-value tests $\beta_j = 0$ given the other variables in the model; it says nothing about size, importance or causality, and it can change completely when other variables are added. $R^2$ is the share of variance explained in the sample; it never decreases when predictors are added, so compare models with adjusted $R^2$ or out-of-sample error. A low $R^2$ can coexist with a precise, useful coefficient.

Lesson: [07 · Regression and correlation statistics](04-statistics/07_regression_and_correlation_statistics.ipynb)
</details>

**Q50. What is a confounder, and how does omitting one bias a regression coefficient?**

<details><summary>Answer</summary>

A variable that causes both the predictor and the outcome. Leaving it out loads part of its effect onto the predictor: $\beta_{\text{naive}} = \beta_x + \beta_z\delta$, where $\beta_z$ is the confounder's effect on $y$ and $\delta$ the slope of the confounder on $x$. Example: ads are raised in high-demand weeks, so sales regressed on ads alone overstate the ad effect (more than double in the lesson's example). Fixes: include the confounder, or randomise $x$.

Lesson: [07 · Regression and correlation statistics](04-statistics/07_regression_and_correlation_statistics.ipynb)
</details>

**Q51. Explain Simpson's paradox with an example.**

<details><summary>Answer</summary>

A trend that holds in every subgroup reverses in the combined data, because a third variable drives both group membership and the outcome. In the kidney-stone study, treatment A had the higher success rate for small and for large stones, yet the lower rate overall, because A was given mostly to the harder large-stone cases. Which comparison is right depends on the causal story; for a confounder like stone size, compare within groups.

Lesson: [07 · Regression and correlation statistics](04-statistics/07_regression_and_correlation_statistics.ipynb)
</details>

**Q52. What are the assumptions of linear regression, and how do you check them?**

<details><summary>Answer</summary>

A linear mean (residuals vs fitted: no curve), independent errors (study design, residuals over time), constant variance (no funnel; Breusch–Pagan or White test), and roughly normal errors for small samples (Q-Q plot). Also check influential points (Cook's distance) and multicollinearity (VIF). Remedies: transform or add terms for curvature, robust (HC3) or clustered standard errors for unequal variance or grouped data.

Lesson: [07 · Regression and correlation statistics](04-statistics/07_regression_and_correlation_statistics.ipynb)
</details>

## 12. Bayesian thinking

**Q53. What is the difference between a credible interval and a confidence interval?**

<details><summary>Answer</summary>

A 95 % credible interval contains the parameter with posterior probability 0.95, given the data and the prior: a statement about this interval. A 95 % confidence interval comes from a procedure that covers the fixed parameter in 95 % of repeated samples: a statement about the method. With weak priors and moderate data they are often numerically close (the Jeffreys interval is both), but a strong wrong prior can make a credible interval's frequentist coverage poor.

Lesson: [08 · Bayesian thinking](04-statistics/08_bayesian_thinking.ipynb)
</details>

**Q54. How do you run a Bayesian A/B test for conversion rates? Does it make peeking safe?**

<details><summary>Answer</summary>

Give each arm a Beta prior, update to Beta($a + k$, $b + n - k$), draw many samples from both posteriors, and report $P(B > A)$, the lift's credible interval and the expected loss of each choice; ship when the expected loss is below a pre-agreed threshold. It does not make peeking free: a rule like "stop when $P(B > A) > 0.95$" fires in about 20 % of A/A tests when checked daily for 20 days, instead of 5 %.

Lesson: [08 · Bayesian thinking](04-statistics/08_bayesian_thinking.ipynb)
</details>

**Q55. What is Thompson sampling?**

<details><summary>Answer</summary>

A Bayesian strategy for multi-armed bandits. Keep a posterior for each arm's reward rate (Beta for clicks); for each user, draw one sample per arm and show the arm with the largest draw; update that arm with the outcome. Each arm is played with the probability that it is the best, so exploration fades as the posteriors sharpen. It wastes less traffic on bad arms than an A/B test but gives less clean effect estimates.

Lesson: [08 · Bayesian thinking](04-statistics/08_bayesian_thinking.ipynb)
</details>

## 13. Information theory and numerics

**Q56. How are cross-entropy and KL divergence related, and why is cross-entropy the classification loss?**

<details><summary>Answer</summary>

$H(p, q) = H(p) + D_{\mathrm{KL}}(p \,\|\, q)$: cross-entropy is the entropy of the true distribution plus the extra cost of using the model $q$. The entropy of the labels doesn't depend on the model, so minimising cross-entropy minimises the KL divergence. It is also the negative log-likelihood of the labels, it punishes confident wrong predictions heavily, and with softmax its gradient is simply $\hat{\mathbf{p}} - \mathbf{y}$. KL is not symmetric, so it is not a distance.

Lesson: [01 · Entropy, cross-entropy and KL divergence](05-information-and-numerics/01_entropy_cross_entropy_kl.ipynb)
</details>

**Q57. What is the log-sum-exp trick, and why do PyTorch's classification losses take logits?**

<details><summary>Answer</summary>

$\log\sum_i e^{x_i} = m + \log\sum_i e^{x_i - m}$ with $m = \max_i x_i$: subtracting the maximum prevents overflow and keeps the largest term at $e^0 = 1$. Softmax and log-softmax are computed this way. Losses take logits so they can combine log-softmax and the negative log-likelihood in one stable expression, instead of computing probabilities that underflow to 0 and then taking their log.

Lesson: [02 · Numerical computing essentials](05-information-and-numerics/02_numerical_computing_essentials.ipynb)
</details>
