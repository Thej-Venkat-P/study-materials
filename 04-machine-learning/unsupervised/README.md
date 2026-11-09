<!-- kb_id: ml-unsup-readme | version: 5.0 -->
# Unsupervised Learning — Curriculum

**Audience:** after supervised baselines  
**Main medium:** `lessons/<module>/lesson.ipynb`

## How this curriculum was designed

Common applied order (clustering first for intuition, then density methods, then PCA for compression/viz), informed by:

- [scikit-learn unsupervised tutorial](https://scikit-learn.org/stable/tutorial/statistical_inference/unsupervised_learning.html) (k-means; PCA)
- [Harvard CS109B clustering lab](https://harvard-iacs.github.io/2021-CS109B/lectures/lecture08/notebook2/) (PCA refresher → k-means → DBSCAN)
- [Programming Historian clustering lesson](https://programminghistorian.org/en/lessons/clustering-with-scikit-learn-in-python)

**Note:** Some courses teach PCA *before* clustering (for viz / curse of dimensionality). We cluster first so “groups without labels” is concrete, then PCA.

## Curriculum map

| # | Module | Focus | Est. |
|---|--------|-------|------|
| 01 | [`01_unsupervised_map`](lessons/01_unsupervised_map/) | Segmentation vs compression | 30–45m |
| 02 | [`02_kmeans`](lessons/02_kmeans/) | Centroid clustering; scale; elbow | 45–60m |
| 03 | [`03_dbscan`](lessons/03_dbscan/) | Density clusters + noise | 45–60m |
| 04 | [`04_pca`](lessons/04_pca/) | Variance axes; viz/compression | 45–60m |
| 05 | [`05_interpret_segments`](lessons/05_interpret_segments/) | Personas from cluster profiles | 30–45m |

Interview: [`interview/questions.md`](interview/questions.md)
