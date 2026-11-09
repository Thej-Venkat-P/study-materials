<!-- kb_id: ml-unsup-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Unsupervised ML

**Style:** beginner-detailed · **Count:** 10

Clustering & PCA.

### Q1. What is unsupervised learning?
**Level:** Basic  
**Tags:** unsup

**Terms to know:**
- **Unsupervised:** Learning structure without labels.

**Answer:**
Find groups, compressions, anomalies when you lack y.

**Example:**
customer segmentation

**Self-check:** Supervised difference?

### Q2. k-means steps?
**Level:** Basic  
**Tags:** kmeans

**Terms to know:**
- **Centroid:** Cluster center mean.

**Answer:**
Init centers; assign points; update means; repeat until stable.

**Example:**
k=3 blobs

**Self-check:** Why scale features?

### Q3. How choose k?
**Level:** Intermediate  
**Tags:** k

**Terms to know:**
- **Elbow:** Diminishing returns in inertia vs k.
- **Silhouette:** Cohesion/separation score.

**Answer:**
Use elbow/silhouette + domain; no single perfect k.

**Example:**
elbow plot

**Self-check:** Failure modes of k-means?

### Q4. DBSCAN idea?
**Level:** Intermediate  
**Tags:** dbscan

**Terms to know:**
- **Density clustering:** Clusters as dense regions; noise points.

**Answer:**
Needs eps/minPts; finds arbitrary shapes; handles noise.

**Example:**
two moons

**Self-check:** Varying density problem?

### Q5. PCA for beginners?
**Level:** Intermediate  
**Tags:** pca

**Terms to know:**
- **Principal component:** Direction of high variance.

**Answer:**
Rotate into orthogonal high-variance axes; drop low-variance for compression/viz. Scale first.

**Example:**
2D scatter of PC1/PC2

**Self-check:** PCA supervised?

### Q6. PCA vs clustering?
**Level:** Intermediate  
**Tags:** compare

**Terms to know:**
- **Compression:** Fewer dimensions.
- **Segmentation:** Discrete groups.

**Answer:**
PCA continuous compression; clustering assigns groups—often combined (cluster on PCs).

**Example:**
cluster on first 20 PCs

**Self-check:** Interpretability hit?

### Q7. Anomaly detection?
**Level:** Advanced  
**Tags:** anomaly

**Terms to know:**
- **Anomaly:** Rare unusual point.

**Answer:**
Isolation forest/reconstruction error/density methods; evaluation hard without labels.

**Example:**
fraud-like outliers

**Self-check:** Why accuracy fails?

### Q8. Hierarchical clustering?
**Level:** Intermediate  
**Tags:** hier

**Terms to know:**
- **Dendrogram:** Tree diagram of merges.

**Answer:**
Agglomerative merges; no k upfront; slower on huge n.

**Example:**
linkage ward

**Self-check:** When prefer?

### Q9. Curse of dimensionality?
**Level:** Advanced  
**Tags:** dims

**Terms to know:**
- **Distance concentration:** Distances become similar in high-D.

**Answer:**
Clustering/distances degrade; reduce dims / careful features.

**Example:**
tf-idf 50k dims

**Self-check:** Mitigations?

### Q10. Interpret clusters?
**Level:** Basic  
**Tags:** interpret

**Terms to know:**
- **Persona:** Human-readable segment description.

**Answer:**
Summarize feature means, exemplars, name segments for stakeholders.

**Example:**
high-value frequent buyers

**Self-check:** Actionability test?

