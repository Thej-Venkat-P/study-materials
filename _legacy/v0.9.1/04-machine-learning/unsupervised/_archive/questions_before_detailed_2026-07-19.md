<!-- kb_id: ml-unsup-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Unsupervised ML

**Count:** 25

### Q1. k-means steps?
**Level:** Basic  
**Tags:** kmeans  
**Answer:** Init centroids; assign; update means; repeat.

**Self-check:** Local minima?

### Q2. Choose k?
**Level:** Intermediate  
**Tags:** k  
**Answer:** Elbow, silhouette, domain.

**Self-check:** Fail cases?

### Q3. Scale before k-means?
**Level:** Intermediate  
**Tags:** scale  
**Answer:** Yes — distance based.

**Self-check:** Categorical?

### Q4. DBSCAN params?
**Level:** Advanced  
**Tags:** dbscan  
**Answer:** eps, minPts; density; noise points.

**Self-check:** Varying density?

### Q5. Hierarchical clustering?
**Level:** Intermediate  
**Tags:** hier  
**Answer:** Agglomerative merges; dendrogram; no k upfront.

**Self-check:** Linkage types?

### Q6. PCA goal?
**Level:** Advanced  
**Tags:** pca  
**Answer:** Orthogonal directions of max variance; reduce dim.

**Self-check:** Scale first?

### Q7. PCA vs clustering?
**Level:** Advanced  
**Tags:** pca2  
**Answer:** PCA continuous compression; clustering discrete groups — complementary.

**Self-check:** Viz?

### Q8. Anomaly detection ideas?
**Level:** Intermediate  
**Tags:** anom  
**Answer:** Isolation forest, reconstruction error, density — label scarcity.

**Self-check:** Eval hard?

### Q9. Topic models awareness?
**Level:** Stretch  
**Tags:** topic  
**Answer:** LDA classical; embeddings+cluster modern.

**Self-check:** Use case?

### Q10. When unsupervised?
**Level:** Basic  
**Tags:** unsup  
**Answer:** No labels; exploration; segmentation; compression.

**Self-check:** Pseudo-labels?

### Q11. GMM vs k-means?
**Level:** Advanced  
**Tags:** gmm  
**Answer:** Soft clusters + covariance; EM.

**Self-check:** More flexible?

### Q12. Silhouette score?
**Level:** Intermediate  
**Tags:** sil  
**Answer:** Cohesion vs separation measure — use carefully.

**Self-check:** Limitations?

### Q13. Cluster embeddings?
**Level:** Stretch  
**Tags:** embclus  
**Answer:** Embed text/users then k-means/HDBSCAN.

**Self-check:** Curse dims?

### Q14. t-SNE/UMAP role?
**Level:** Advanced  
**Tags:** dr  
**Answer:** Viz only — not general features for models casually.

**Self-check:** Misuse?

### Q15. k-means++?
**Level:** Intermediate  
**Tags:** init  
**Answer:** Smarter centroid init reduces bad local minima.

**Self-check:** Why help?

### Q16. Centroid vs medoid?
**Level:** Basic  
**Tags:** cent  
**Answer:** Mean vs actual point minimizing dissimilarities.

**Self-check:** k-medoids?

### Q17. High-dimensional clustering issues?
**Level:** Advanced  
**Tags:** high  
**Answer:** Distances concentrate; reduce dim / careful metrics.

**Self-check:** Cosine?

### Q18. Online clustering?
**Level:** Stretch  
**Tags:** online  
**Answer:** Update clusters as data streams — approx methods.

**Self-check:** When?

### Q19. Feature choice for clustering?
**Level:** Intermediate  
**Tags:** feat  
**Answer:** Domain + scale + avoid leakage targets.

**Self-check:** Dummy vars?

### Q20. Internal vs external validation?
**Level:** Advanced  
**Tags:** valid  
**Answer:** Silhouette internal; ARI/NMI if labels exist.

**Self-check:** Ground truth?

### Q21. Elbow method?
**Level:** Basic  
**Tags:** elbow  
**Answer:** Plot inertia vs k; look for diminishing returns.

**Self-check:** Ambiguous?

### Q22. Handle noise?
**Level:** Intermediate  
**Tags:** noise  
**Answer:** DBSCAN noise label; trim outliers before k-means.

**Self-check:** Business outliers?

### Q23. Clustering ≠ causal segments?
**Level:** Stretch  
**Tags:** causal  
**Answer:** Clusters descriptive; interventions need experiments.

**Self-check:** Marketing misuse?

### Q24. BIRCH/scalable clustering awareness?
**Level:** Advanced  
**Tags:** bin  
**Answer:** For huge n — hierarchical CF trees etc.

**Self-check:** vs sample?

### Q25. Interpret clusters?
**Level:** Intermediate  
**Tags:** interpret  
**Answer:** Summarize feature means, exemplars, human labels.

**Self-check:** Actionability?

