# 04 · Data science

> **Status: complete (2026-11-22).** All 16 lessons and the interview bank (51 questions) are written, executed and checked; every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one. All data is generated in the notebooks or ships with an installed package — nothing is downloaded.

The practical data workflow: NumPy and pandas, collecting data, cleaning, exploratory analysis, visualization principles, feature engineering and leakage-safe splitting, ending with an end-to-end case study.

**Prerequisites:** [Python](../01-python/README.md) basics and intermediate; [math foundations](../03-math/README.md) helpful.
**Format:** Jupyter notebooks; datasets live in [`datasets/`](../datasets/README.md).

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Data science workflow](01_data_science_workflow.ipynb) | Core | notebook | roles (DS/DA/MLE); CRISP-DM recap; framing questions and metrics; reproducibility (envs, seeds) | ready |
| 02 | [NumPy essentials](02_numpy_essentials.ipynb) | Core | notebook | ndarrays; dtypes; shapes; indexing and boolean masks; broadcasting (visual); vectorisation speed-up (plot); random generators | ready |
| 03 | [Pandas basics](03_pandas_basics.ipynb) | Core | notebook | Series/DataFrame; reading CSV/Parquet; info/describe; loc/iloc; filtering; sorting; new columns; method chaining | ready |
| 04 | [Pandas groupby and aggregation](04_pandas_groupby_and_aggregation.ipynb) | Core | notebook | split-apply-combine (visual); agg/transform/apply; multiple aggregations; pivot_table; crosstab | ready |
| 05 | [Pandas combining and reshaping](05_pandas_combining_and_reshaping.ipynb) | Core | notebook | merge (join types, `validate=`); concat; melt/pivot; stack/unstack; tidy data (wide vs long visual) | ready |
| 06 | [Pandas time series](06_pandas_time_series.ipynb) | Core | notebook | parsing; DatetimeIndex; resample; rolling/expanding windows; time zones; lags (plots) | ready |
| 07 | [Data collection](07_data_collection.ipynb) | Core | notebook | CSV/JSON/Parquet/Excel; APIs with requests (pagination, rate limits, auth, retries — demoed against a local stub server); scraping basics and ethics/robots.txt (parsing offline HTML with BeautifulSoup); SQL from Python | ready |
| 08 | [Data cleaning](08_data_cleaning.ipynb) | Core | notebook | quality checks; missing data (MCAR/MAR/MNAR, missingness heatmap); imputation; duplicates; types; strings; outliers (IQR, z-score, robust); validation idea | ready |
| 09 | [EDA univariate and bivariate](09_eda_univariate_and_bivariate.ipynb) | Core | notebook | hist/KDE/box/violin; categorical counts; scatter/hexbin; Pearson vs Spearman (heatmap); pair plots; target relationships | ready |
| 10 | [EDA case study](10_eda_case_study.ipynb) | Core | notebook | full narrative EDA on a real dataset: questions → checks → insights → next steps | ready |
| 11 | [Data visualization principles](11_data_visualization_principles.ipynb) | Core | notebook | chart-choice decision chart; matplotlib anatomy; seaborn; plotly (optional); colour and accessibility; misleading charts (bad vs fixed); storytelling | ready |
| 12 | [Feature engineering basics](12_feature_engineering_basics.ipynb) | Core | notebook | one-hot/ordinal/frequency/target encoding (and its leakage); standard/min-max/robust scaling (visual); log and Box-Cox; binning; missing indicators | ready |
| 13 | [Feature engineering advanced and selection](13_feature_engineering_advanced_and_selection.ipynb) | Core | notebook | datetime and cyclical features (sin/cos visual); interactions; group aggregates; bag-of-words/TF-IDF; filter/wrapper/embedded selection; mutual information | ready |
| 14 | [Data leakage and splitting](14_data_leakage_and_splitting.ipynb) | Core | notebook | target leakage; train/test contamination; random vs stratified vs group vs time splits (visual); pipelines as the defence | ready |
| 15 | [Working with larger data](15_working_with_larger_data.ipynb) | Stretch | notebook | dtype/categorical memory savings; chunking; Parquet and columnar formats; Polars and DuckDB (speed comparison); when Spark | ready |
| 16 | [DS case study end to end](16_ds_case_study_end_to_end.ipynb) | Core | notebook | business question → data → cleaning → EDA → baseline model → executive summary | ready |

## Track files

- [`interview.md`](interview.md) — 51 interview questions in 9 groups across lessons 01 to 16, with collapsible answers and a link to the lesson that teaches each

## Track map and suggested route

1. **Tools (01-06):** the workflow, NumPy, then pandas: basics, groupby, combining and reshaping, time series. Do these in order.
2. **Data in, data clean (07-08):** collection from files, APIs and the web, then cleaning.
3. **Look before you model (09-11):** univariate and bivariate EDA, a full EDA case study, and visualization principles.
4. **Features and honest evaluation (12-14):** encoding and scaling, advanced features and selection, then leakage and splitting. Lesson 14 is the one interviewers probe most; do not skip it.
5. **Scale and synthesis (15-16):** larger data (Stretch, skip on a first pass) and the end-to-end case study, which uses everything above.

Then continue with the [machine-learning track](../05-machine-learning/README.md). Finish with [`interview.md`](interview.md) to test yourself.

## Sources and further study

Links are checked online before the track is marked complete.

- [Python for Data Analysis 3e (free)](https://wesmckinney.com/book/)
- [pandas user guide](https://pandas.pydata.org/docs/user_guide/)
- [Kaggle Learn](https://www.kaggle.com/learn)
- [Fundamentals of Data Visualization (Wilke)](https://clauswilke.com/dataviz/)
- [Feature Engineering and Selection (Kuhn & Johnson)](https://www.feat.engineering/)
- [seaborn tutorial](https://seaborn.pydata.org/tutorial.html)
- [Tidy Data (Wickham)](https://www.jstatsoft.org/article/view/v059i10)
- [Polars user guide](https://docs.pola.rs/)
- [DuckDB docs](https://duckdb.org/docs/)
