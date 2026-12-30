# Data science — interview question bank

**04 · Data science › Interview bank** · 51 questions · Level: Core · updated: 2026-11-22

**How to use this bank.** 51 questions in 9 groups that follow the track in order: the workflow and NumPy, pandas, data collection, cleaning, exploratory analysis and visualization, feature engineering, leakage and splitting, larger data, and the end-to-end case study. Cover the answer, say yours out loud as if to an interviewer (60 to 90 seconds, with one concrete example from your own work or from the lessons), then open the answer and compare. Every question ends with the lesson that teaches it; go back there when your answer was thin. Questions on leakage, splitting and feature engineering come up in almost every applied interview, so spend extra time on groups 6 and 7.

---

## 1. The workflow and NumPy (lessons 01-02)

**Q1. What is the difference between a data scientist, a data analyst and a machine-learning engineer?**

<details><summary>Answer</summary>

The roles overlap, and titles vary by company, but the centre of gravity differs. A **data analyst** answers business questions with SQL, dashboards and descriptive statistics. A **data scientist** frames questions as statistical or predictive problems, designs experiments and builds models, and communicates the result. A **machine-learning engineer** turns models into reliable production services: pipelines, serving, monitoring, latency and cost. In an interview, say which of the three you are closest to and give one example of work from each end of the chain.

Lesson: [01 · Data science workflow](01_data_science_workflow.ipynb)
</details>

**Q2. Name the phases of CRISP-DM and say where projects usually go wrong.**

<details><summary>Answer</summary>

Business understanding, data understanding, data preparation, modelling, evaluation, deployment, and the loop back to the start. Projects go wrong early and late: a vague business question (no metric, no decision), or no plan for deployment and monitoring. The middle phases take the technical effort, but a model that answers the wrong question, or is never used, is a failure however accurate it is.

Lesson: [01 · Data science workflow](01_data_science_workflow.ipynb)
</details>

**Q3. How would you turn a vague request such as "reduce customer churn" into a data-science task?**

<details><summary>Answer</summary>

Ask what **decision** the answer supports (who will be contacted, with what offer, at what cost?). Define churn precisely (no purchase in 90 days?), the prediction time and horizon, the unit of prediction (customer-month), the metric tied to the decision (precision at the top 10 % of risk, expected saving) and the baseline (current rule of thumb). Check which features exist at prediction time. Only then choose a model.

Lesson: [01 · Data science workflow](01_data_science_workflow.ipynb)
</details>

**Q4. What makes a data-science analysis reproducible?**

<details><summary>Answer</summary>

The same code and data give the same results on another machine: pinned package versions (a lock file or environment file), seeded random generators, raw data kept immutable with every transformation done in code, notebooks that run top to bottom, version control, and a record of data sources and extraction dates. Bonus: a small test or assertion layer that checks the data (row counts, ranges) after each step.

Lesson: [01 · Data science workflow](01_data_science_workflow.ipynb)
</details>

**Q5. Explain NumPy broadcasting with an example.**

<details><summary>Answer</summary>

Broadcasting lets arrays of different shapes work together without copying. Shapes are compared from the **last** dimension backwards; two dimensions are compatible when they are equal or one of them is 1 (the size-1 axis is stretched), and missing leading dimensions count as 1. A `(3, 1)` column plus a `(4,)` row gives a `(3, 4)` table. Subtracting a per-column mean `(n_features,)` from a `(n_rows, n_features)` matrix is the everyday case. Incompatible shapes such as `(3,)` and `(4,)` raise an error.

Lesson: [02 · NumPy essentials](02_numpy_essentials.ipynb)
</details>

**Q6. Why is a NumPy array operation much faster than a Python loop?**

<details><summary>Answer</summary>

The data live in one contiguous block of a single fixed type, and the loop runs in compiled C (often with SIMD instructions) rather than in the interpreter, which would check types and create a Python object for every element. Vectorised code also avoids per-iteration overhead. The speed-up is typically tens of times for element-wise arithmetic. It does not help when the work cannot be expressed as array operations, or on tiny arrays where call overhead dominates.

Lesson: [02 · NumPy essentials](02_numpy_essentials.ipynb)
</details>

**Q7. What is the difference between a view and a copy in NumPy?**

<details><summary>Answer</summary>

Basic slicing (`a[1:4]`) returns a **view**: a new array object that shares memory with the original, so writing to it changes the original. Fancy indexing (a list of indices) and boolean masks return **copies**. `np.shares_memory` or `.base` tells which one you have; `.copy()` forces a copy. Mixing the two up causes bugs where data change silently or where an assignment appears to have no effect.

Lesson: [02 · NumPy essentials](02_numpy_essentials.ipynb)
</details>

## 2. pandas: selection, groups, joins and time (lessons 03-06)

**Q8. What is the difference between `loc` and `iloc`?**

<details><summary>Answer</summary>

`loc` selects by **label** (index values and column names; slices include the end label) and also accepts boolean masks; `iloc` selects by **integer position** (slices exclude the end, as in Python). With the default range index they look similar and give different answers as soon as the index is shuffled or filtered, which is why mixing them up is a classic bug.

Lesson: [03 · Pandas basics](03_pandas_basics.ipynb)
</details>

**Q9. What is chained assignment, and what changed in pandas 3?**

<details><summary>Answer</summary>

Chained assignment is `df[df["a"] > 1]["b"] = 0`: the first indexing creates an intermediate object, so the assignment may modify a temporary copy instead of `df`. Older pandas sometimes worked and sometimes warned. With copy-on-write (the behaviour of pandas 3) the intermediate is always a copy, so the assignment never reaches `df`. The correct form is a single `.loc` call: `df.loc[df["a"] > 1, "b"] = 0`.

Lesson: [03 · Pandas basics](03_pandas_basics.ipynb)
</details>

**Q10. How do you write readable pandas code for a multi-step transformation?**

<details><summary>Answer</summary>

Use method chaining: each step returns a new DataFrame, with `.assign` for new columns, `.query` or boolean masks for filtering, `.sort_values`, and `.pipe` for custom functions, wrapped in parentheses so that each step sits on its own line. It avoids leftover intermediate variables, makes the sequence obvious and avoids in-place mutation. Break the chain when you need to inspect an intermediate result.

Lesson: [03 · Pandas basics](03_pandas_basics.ipynb)
</details>

**Q11. Explain the difference between `agg`, `transform`, `filter` and `apply` in a groupby.**

<details><summary>Answer</summary>

`agg` reduces each group to one row (shape: one row per group); `transform` returns a result with the **same length** as the input, aligned to the original rows (group means or z-scores attached to every row); `filter` keeps or drops whole groups according to a condition on the group; `apply` is the general fallback that can return anything, at the price of speed and ambiguity. Prefer the specific tools over `apply`.

Lesson: [04 · Pandas groupby and aggregation](04_pandas_groupby_and_aggregation.ipynb)
</details>

**Q12. What is the difference between `count` and `size` in a groupby?**

<details><summary>Answer</summary>

`size` counts rows per group, including missing values; `count` counts the **non-missing** values of each column. They differ whenever there are NaNs. Related traps: rows whose group key is missing are dropped unless `dropna=False`, and grouping by a categorical column shows unused categories unless `observed=True`.

Lesson: [04 · Pandas groupby and aggregation](04_pandas_groupby_and_aggregation.ipynb)
</details>

**Q13. Why is the average of group averages usually wrong?**

<details><summary>Answer</summary>

Because groups have different sizes. The overall mean is the total sum divided by the total count, so combine **sums and counts** and divide once. Averaging group means gives each group equal weight regardless of size. The same logic matters for ratios (conversion rate per segment) and for combining partial results from chunks; Simpson's paradox is the extreme version of the mistake.

Lesson: [04 · Pandas groupby and aggregation](04_pandas_groupby_and_aggregation.ipynb)
</details>

**Q14. Describe the join types in `merge` and how you guard against accidental row multiplication.**

<details><summary>Answer</summary>

Inner keeps keys present in both tables; left keeps all rows of the left table; right is the mirror; outer keeps everything; cross pairs every row. If the key is not unique on the side that should be unique, rows multiply silently. Guard with `validate="one_to_one"`, `"many_to_one"` and so on (an error if the assumption fails), `indicator=True` to see which side each row came from, and compare row counts before and after.

Lesson: [05 · Pandas combining and reshaping](05_pandas_combining_and_reshaping.ipynb)
</details>

**Q15. What is tidy data and why does it matter for analysis?**

<details><summary>Answer</summary>

Tidy data has one variable per column, one observation per row and one table per kind of observational unit (Wickham). Wide tables (one column per month) are convenient for reading but awkward for grouping, plotting and modelling; `melt` turns them into long form, and `pivot` goes back. Most pandas and plotting libraries assume the long, tidy shape.

Lesson: [05 · Pandas combining and reshaping](05_pandas_combining_and_reshaping.ipynb)
</details>

**Q16. What is the difference between `resample` and `rolling`?**

<details><summary>Answer</summary>

`resample` **changes the frequency**: it groups a DatetimeIndex into new bins (weeks, months) and aggregates each bin, so the result has fewer rows. `rolling` slides a window over the rows (or a time span) and returns a value per original row, such as a 7-day moving average. Use resample for reporting at a coarser granularity, rolling for smoothing or trailing features.

Lesson: [06 · Pandas time series](06_pandas_time_series.ipynb)
</details>

**Q17. What goes wrong with time zones and daylight saving time?**

<details><summary>Answer</summary>

Naive timestamps hide the zone; adding local timestamps from different zones gives wrong orderings and wrong durations, and daylight-saving changes create a missing hour in spring and an ambiguous (repeated) hour in autumn. Store and process data in UTC (`tz_localize` on naive data, `tz_convert` to display), convert to local time only for daily or business-hour grouping, and be explicit about the zone in any "per day" aggregation.

Lesson: [06 · Pandas time series](06_pandas_time_series.ipynb)
</details>

**Q18. How do you build lag and rolling features for a forecasting model without leaking the future?**

<details><summary>Answer</summary>

Use `shift(k)` for lags and trailing windows (`rolling(7)` at time t uses days t-6..t); a centred window (`center=True`) or a statistic over the whole series uses the future. Compute features **per entity** (`groupby(...).shift`), and shift rolling means by one step if the current value is the target. Then split by time, not randomly (lesson 14).

Lesson: [06 · Pandas time series](06_pandas_time_series.ipynb)
</details>

## 3. Collecting data (lesson 07)

**Q19. How do you consume a paginated, rate-limited API robustly?**

<details><summary>Answer</summary>

Follow the pagination scheme (page numbers, cursors or next links) until the end; respect rate limits by throttling and by honouring `Retry-After` and 429 responses; retry transient failures (timeouts, 5xx) with exponential backoff and jitter but not client errors (4xx); set timeouts on every request; keep the token out of the code (environment variable); save raw responses so the extraction can be re-run without calling the API again; and log how many pages and rows were fetched.

Lesson: [07 · Data collection](07_data_collection.ipynb)
</details>

**Q20. What are the legal and ethical considerations of web scraping?**

<details><summary>Answer</summary>

Check the site's terms of service and `robots.txt` (a convention for crawlers, not a legal shield), prefer an official API or dataset, identify your client, rate-limit politely, do not collect personal data you have no basis to hold (privacy law such as GDPR), and keep copyright and database rights in mind. Scraping behind a login or around technical protection is much riskier. When in doubt, ask for permission or use licensed data.

Lesson: [07 · Data collection](07_data_collection.ipynb)
</details>

**Q21. CSV, JSON and Parquet: when do you use each?**

<details><summary>Answer</summary>

CSV is universal and human-readable for small flat tables but has no types, awkward quoting and is slow for large data. JSON suits nested, irregular data and API payloads, and needs flattening (`json_normalize`) for analysis. Parquet is a typed, compressed, columnar binary format: the default for analytics storage because it is small and fast to read by column (lesson 15).

Lesson: [07 · Data collection](07_data_collection.ipynb)
</details>

## 4. Data cleaning (lesson 08)

**Q22. Explain MCAR, MAR and MNAR and why they matter.**

<details><summary>Answer</summary>

Missing completely at random: missingness is unrelated to any data. Missing at random: it depends on observed variables (older customers skip a question). Missing not at random: it depends on the missing value itself (high earners hide their income). They decide what is safe: with MCAR, dropping rows only loses data; with MAR, imputation using the other columns can work; with MNAR, no simple fix removes the bias, and the missingness itself should be modelled or flagged.

Lesson: [08 · Data cleaning](08_data_cleaning.ipynb)
</details>

**Q23. What imputation strategies do you know and what are their risks?**

<details><summary>Answer</summary>

Drop rows (loses data, biases if not MCAR), constant or mean/median/mode (simple, shrinks variance and weakens correlations), group-wise medians, model-based imputation such as KNN or iterative regression, and a missing indicator column. Always fit the imputer on training data only, add an indicator when missingness may be informative, and never impute the target of the evaluation set with information from it.

Lesson: [08 · Data cleaning](08_data_cleaning.ipynb)
</details>

**Q24. How do you detect and treat outliers?**

<details><summary>Answer</summary>

Detect with domain rules, the IQR fence (1.5 or 3 times IQR beyond the quartiles), z-scores (weak when outliers distort the mean and standard deviation, so prefer robust versions with the median and MAD) and plots. Then **investigate**: errors are corrected or set to missing, genuine extremes are kept, and heavy tails may need a log transform or a robust model. Removing points just because they are far away throws away the cases that matter most (fraud, rare events).

Lesson: [08 · Data cleaning](08_data_cleaning.ipynb)
</details>

**Q25. How do you make data cleaning auditable?**

<details><summary>Answer</summary>

Do it in code, never by hand in the file; keep the raw data untouched; log every rule and how many rows it affects (a decision log); write validation checks (ranges, uniqueness, allowed categories, referential integrity) that fail loudly; and apply the same function to training and new data. Tools such as pandera or Great Expectations formalise the checks.

Lesson: [08 · Data cleaning](08_data_cleaning.ipynb)
</details>

## 5. Exploratory analysis and visualization (lessons 09-11)

**Q26. What is the difference between Pearson and Spearman correlation?**

<details><summary>Answer</summary>

Pearson measures **linear** association and is sensitive to outliers; Spearman is Pearson applied to the **ranks**, so it measures any monotonic relationship and is robust to outliers and skew. A curved but monotonic relationship has a high Spearman and a lower Pearson; a U-shape has both near zero, so always plot as well.

Lesson: [09 · EDA: univariate and bivariate](09_eda_univariate_and_bivariate.ipynb)
</details>

**Q27. Why does correlation not imply causation? Give an example and mention Simpson's paradox.**

<details><summary>Answer</summary>

A third variable may drive both (hot weather raises ice-cream sales and drownings), the direction may be reversed, or the pattern may be chance. Simpson's paradox shows how aggregating hides structure: a treatment can look better in each subgroup and worse overall because the subgroups have different sizes and baseline risks. Causal claims need experiments or explicit causal assumptions.

Lesson: [09 · EDA: univariate and bivariate](09_eda_univariate_and_bivariate.ipynb)
</details>

**Q28. How do you explore a dataset you have never seen?**

<details><summary>Answer</summary>

Start with provenance (who collected it, when, how, for what), then structure (shape, types, memory), quality (missing values, duplicates, impossible values), single-variable distributions, relationships with the target, relationships between features (redundancy), and finish with a written summary: insights, risks, and next steps. Ask questions first; do not just generate plots.

Lesson: [10 · EDA case study](10_eda_case_study.ipynb)
</details>

**Q29. What do you check about the target variable during EDA?**

<details><summary>Answer</summary>

Its type and distribution (skew, outliers), for classification the **class balance** (which affects the choice of metric: accuracy is misleading at 1 % positives; use precision, recall, PR-AUC), missing labels, how it was defined and recorded, and whether it changes over time. Also check that no feature is a stand-in for it (leakage).

Lesson: [10 · EDA case study](10_eda_case_study.ipynb)
</details>

**Q30. How do you choose a chart for a question?**

<details><summary>Answer</summary>

Start from the question: comparison between categories (bars, sorted), trend over time (line), distribution (histogram, box, violin), relationship (scatter, with a smoother or hexbin for many points), composition (stacked bar, with few parts), correlation matrix (heatmap). Avoid pies with many slices and 3-D effects. A good chart has a title that states the message, labelled axes with units, and nothing that does not carry information.

Lesson: [11 · Data visualization principles](11_data_visualization_principles.ipynb)
</details>

**Q31. Name three ways charts mislead and how to fix them.**

<details><summary>Answer</summary>

Truncated bar-chart axes that exaggerate differences (start bars at zero); dual axes that suggest a relation (use two panels or index both to 100); cherry-picked time windows or area/size encodings that distort proportions; rainbow colour maps that invent boundaries (use perceptually uniform maps). Also consider colour-blind readers: do not rely on red versus green alone.

Lesson: [11 · Data visualization principles](11_data_visualization_principles.ipynb)
</details>

## 6. Feature engineering (lessons 12-13)

**Q32. One-hot, ordinal and target encoding: how do you choose?**

<details><summary>Answer</summary>

One-hot for unordered categories with a modest number of levels; ordinal (with an explicit order) for genuinely ordered categories; frequency or target encoding for very high cardinality. Target encoding replaces a category by a statistic of the target and leaks the label unless it is smoothed and cross-fitted; scikit-learn's `TargetEncoder` does this. Always fit encoders on training data, and decide how unseen categories are handled.

Lesson: [12 · Feature engineering basics](12_feature_engineering_basics.ipynb)
</details>

**Q33. Which models need feature scaling, and which scaler would you use?**

<details><summary>Answer</summary>

Distance-based models (KNN, k-means, SVM), models trained by gradient descent or penalties (linear and logistic regression with regularisation, neural networks) and PCA need it; tree-based models do not. Standardisation is the default, robust scaling (median and IQR) when outliers are present, min-max when a bounded range is required. Fit on training data only.

Lesson: [12 · Feature engineering basics](12_feature_engineering_basics.ipynb)
</details>

**Q34. When and why do you apply a log transform?**

<details><summary>Answer</summary>

To tame right-skewed positive variables (income, prices, counts): it compresses the tail, turns multiplicative effects into additive ones and makes relationships more linear and residuals more even. Use `log1p` when zeros occur; use Yeo-Johnson for negatives. Trees are invariant to monotone transforms. If the target is transformed, predictions must be transformed back and the error metric means something different.

Lesson: [12 · Feature engineering basics](12_feature_engineering_basics.ipynb)
</details>

**Q35. How do you encode a cyclical feature such as the hour of the day?**

<details><summary>Answer</summary>

As a point on a circle with `sin(2πh/24)` and `cos(2πh/24)`, so that 23:00 and 00:00 are neighbours, which a raw integer cannot express. Both coordinates are needed for a unique position. One-hot also works (24 columns) but ignores the neighbourhood, and trees can use the raw integer with ranges.

Lesson: [13 · Feature engineering advanced and selection](13_feature_engineering_advanced_and_selection.ipynb)
</details>

**Q36. Explain TF-IDF and when it beats raw word counts.**

<details><summary>Answer</summary>

Term frequency (how often a word occurs in a document) multiplied by inverse document frequency (log of the number of documents divided by the number containing the word). It down-weights words common to every document, so distinctive words dominate. It is a strong, cheap baseline for text classification and search; it ignores word order and meaning, which embeddings capture.

Lesson: [13 · Feature engineering advanced and selection](13_feature_engineering_advanced_and_selection.ipynb)
</details>

**Q37. Compare filter, wrapper and embedded feature selection.**

<details><summary>Answer</summary>

Filter methods score features independently of a model (correlation, ANOVA F, mutual information): fast but blind to interactions and redundancy. Wrappers search subsets by training models repeatedly (recursive feature elimination): they handle interplay but are expensive and prone to overfit the selection. Embedded methods select while training (lasso zeroes coefficients, tree importances): a good compromise but tied to one model. In all cases, selection must happen inside the cross-validation loop.

Lesson: [13 · Feature engineering advanced and selection](13_feature_engineering_advanced_and_selection.ipynb)
</details>

**Q38. Why can a feature have zero correlation with the target and still be useful?**

<details><summary>Answer</summary>

Pearson correlation only captures linear association. A U-shaped relation, a threshold effect or an interaction with another feature can have near-zero linear correlation and strong predictive value. Mutual information or tree-based importance can reveal such features; check a plot and a cross-validated score with and without it.

Lesson: [13 · Feature engineering advanced and selection](13_feature_engineering_advanced_and_selection.ipynb)
</details>

## 7. Leakage and splitting (lesson 14)

**Q39. What is data leakage? Give examples of target leakage and of train/test contamination.**

<details><summary>Answer</summary>

Leakage is information at training or evaluation time that will not be available when the model is used, making the measured performance optimistic. Target leakage: a feature that is a consequence of the label or is recorded after the event (collections calls in a default model). Contamination: fitting a scaler, imputer, encoder or selector on all data before splitting, oversampling before splitting, the same entity in both train and test, a random split of a time series.

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

**Q40. Your model scores 99 % AUC. What do you do?**

<details><summary>Answer</summary>

Be suspicious. Look for a feature that is a proxy for the label (single-feature AUCs, importances), duplicates or near-duplicates across train and test, the same entities on both sides, preprocessing done before the split, and a time-ordering problem. Rebuild the evaluation with a split that mimics deployment and compare. If the score survives a clean evaluation, it may be real, but check it before celebrating.

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

**Q41. When do you use random, stratified, group and time-based splits?**

<details><summary>Answer</summary>

Random: independent rows. Stratified: rare classes, to keep the class ratio in every fold. Group: several rows per entity (customer, patient), so that all rows of an entity stay on one side and the score reflects new entities. Time-based (forward chaining): ordered data where the model predicts the future. The evaluation split should always imitate how the model meets new data in production.

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

**Q42. How does a scikit-learn Pipeline help prevent leakage?**

<details><summary>Answer</summary>

In cross-validation the whole pipeline is cloned and fitted on each fold's training part only, and the validation part only goes through `transform` and `predict`; so imputers, scalers, encoders and selectors never learn from validation rows. Doing the preprocessing on the full table before `cross_val_score` is the mistake it prevents. Resampling needs a pipeline that applies it to the training part only (such as imbalanced-learn's).

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

**Q43. How do you validate a model that forecasts future values?**

<details><summary>Answer</summary>

Forward chaining: train on an early window, validate on the next, then roll the window forward (`TimeSeriesSplit`), with a gap if the target spans several steps. Features use only past information. Keep the most recent period as an untouched final test. Never shuffle: neighbouring points are almost duplicates, and a shuffled split rewards interpolation.

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

**Q44. What is adversarial validation?**

<details><summary>Answer</summary>

Train a classifier to distinguish training rows from test (or production) rows. If it cannot (AUC near 0.5) the sets are similar; if it can, the distributions differ (time effects, a different source, a leaking column) and its most important features show how. It is a cheap diagnostic of whether your validation scheme represents the data you will meet.

Lesson: [14 · Data leakage and splitting](14_data_leakage_and_splitting.ipynb)
</details>

## 8. Larger data (lesson 15)

**Q45. A CSV file is too large to load into pandas. What do you do?**

<details><summary>Answer</summary>

Select only the needed columns and give compact dtypes (`usecols`, `dtype`), read in chunks and combine partial sums and counts, convert the data to Parquet, use an out-of-core engine such as DuckDB or Polars on the files, and only if the data truly exceed one machine move to Spark or Dask. Measure memory with `memory_usage(deep=True)` at each step.

Lesson: [15 · Working with larger data](15_working_with_larger_data.ipynb)
</details>

**Q46. Why is Parquet better than CSV for analytics?**

<details><summary>Answer</summary>

It is columnar, typed and compressed: queries read only the needed columns, a column's repeated values compress well, types survive a round trip, and per-block statistics allow filters to skip data. Files are smaller and reads faster; CSV is row-oriented text that must be parsed completely and loses types.

Lesson: [15 · Working with larger data](15_working_with_larger_data.ipynb)
</details>

**Q47. How would you reduce the memory use of a DataFrame?**

<details><summary>Answer</summary>

Downcast integers and floats to the smallest safe type (check ranges first, because overflow wraps silently), convert low-cardinality text to `category`, drop unused columns, avoid Python-object columns and load data with explicit dtypes. Typical savings are several times. For near-unique columns, categoricals do not help.

Lesson: [15 · Working with larger data](15_working_with_larger_data.ipynb)
</details>

**Q48. When is Spark the right tool?**

<details><summary>Answer</summary>

When data or computation exceed what one machine can handle even with columnar files and an out-of-core engine, or when the organisation already runs a cluster or cloud warehouse and needs scheduled, fault-tolerant pipelines at that scale. For anything that fits on one big machine, a single-node tool is simpler, cheaper and often faster.

Lesson: [15 · Working with larger data](15_working_with_larger_data.ipynb)
</details>

## 9. Putting it together (lesson 16)

**Q49. Walk me through an end-to-end project. Which decisions came from the data?**

<details><summary>Answer</summary>

Frame the decision, metric and baseline; split before looking; audit and clean with logged rules and validation checks; EDA on the training data; compare a ladder of models by cross-validation; evaluate once on the test set and slice the errors; communicate with a recommendation, evidence and caveats. Name concrete data-driven decisions, such as dropping a noisy ID column after checking it carried no signal, using a log target for a skewed, multiplicative target, or adding a missing indicator.

Lesson: [16 · DS case study end to end](16_ds_case_study_end_to_end.ipynb)
</details>

**Q50. Your complex model is no better than a linear baseline. What do you do?**

<details><summary>Answer</summary>

Ship the simpler model if it clears the business bar: it is cheaper, easier to explain and to maintain, and less likely to overfit. Check that the features capture the structure (a log target turned a multiplicative relation into an additive one). Revisit complexity only if new data or features appear.

Lesson: [16 · DS case study end to end](16_ds_case_study_end_to_end.ipynb)
</details>

**Q51. How do you present results to a non-technical executive?**

<details><summary>Answer</summary>

Lead with the recommendation, give two or three numbers in business units, show one clear chart, state caveats honestly, end with next steps and what you need. Leave model names, hyperparameters and R² for an appendix.

Lesson: [16 · DS case study end to end](16_ds_case_study_end_to_end.ipynb)
</details>
