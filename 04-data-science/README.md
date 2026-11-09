# 04 · Data science

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

The practical data workflow: NumPy and pandas, collecting data, cleaning, exploratory analysis, visualization principles, feature engineering and leakage-safe splitting, ending with an end-to-end case study.

**Prerequisites:** [Python](../01-python/README.md) basics and intermediate; [math foundations](../03-math/README.md) helpful.
**Format:** Jupyter notebooks; datasets live in [`datasets/`](../datasets/README.md).

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Data science workflow | Core | notebook | roles (DS/DA/MLE); CRISP-DM recap; framing questions and metrics; reproducibility (envs, seeds) | planned |
| 02 | NumPy essentials | Core | notebook | ndarrays; dtypes; shapes; indexing and boolean masks; broadcasting (visual); vectorisation speed-up (plot); random generators | planned |
| 03 | Pandas basics | Core | notebook | Series/DataFrame; reading CSV/Parquet; info/describe; loc/iloc; filtering; sorting; new columns; method chaining | planned |
| 04 | Pandas groupby and aggregation | Core | notebook | split-apply-combine (visual); agg/transform/apply; multiple aggregations; pivot_table; crosstab | planned |
| 05 | Pandas combining and reshaping | Core | notebook | merge (join types, `validate=`); concat; melt/pivot; stack/unstack; tidy data (wide vs long visual) | planned |
| 06 | Pandas time series | Core | notebook | parsing; DatetimeIndex; resample; rolling/expanding windows; time zones; lags (plots) | planned |
| 07 | Data collection | Core | notebook | CSV/JSON/Parquet/Excel; APIs with requests (pagination, rate limits, auth, retries — demoed against a local stub server); scraping basics and ethics/robots.txt (parsing offline HTML with BeautifulSoup); SQL from Python | planned |
| 08 | Data cleaning | Core | notebook | quality checks; missing data (MCAR/MAR/MNAR, missingness heatmap); imputation; duplicates; types; strings; outliers (IQR, z-score, robust); validation idea | planned |
| 09 | EDA univariate and bivariate | Core | notebook | hist/KDE/box/violin; categorical counts; scatter/hexbin; Pearson vs Spearman (heatmap); pair plots; target relationships | planned |
| 10 | EDA case study | Core | notebook | full narrative EDA on a real dataset: questions → checks → insights → next steps | planned |
| 11 | Data visualization principles | Core | notebook | chart-choice decision chart; matplotlib anatomy; seaborn; plotly (optional); colour and accessibility; misleading charts (bad vs fixed); storytelling | planned |
| 12 | Feature engineering basics | Core | notebook | one-hot/ordinal/frequency/target encoding (and its leakage); standard/min-max/robust scaling (visual); log and Box-Cox; binning; missing indicators | planned |
| 13 | Feature engineering advanced and selection | Core | notebook | datetime and cyclical features (sin/cos visual); interactions; group aggregates; bag-of-words/TF-IDF; filter/wrapper/embedded selection; mutual information | planned |
| 14 | Data leakage and splitting | Core | notebook | target leakage; train/test contamination; random vs stratified vs group vs time splits (visual); pipelines as the defence | planned |
| 15 | Working with larger data | Stretch | notebook | dtype/categorical memory savings; chunking; Parquet and columnar formats; Polars and DuckDB (speed comparison); when Spark | planned |
| 16 | DS case study end to end | Core | notebook | business question → data → cleaning → EDA → baseline model → executive summary | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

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
