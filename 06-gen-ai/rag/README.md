<!-- kb_id: genai-rag-readme | version: 6.0 -->
# RAG — Curriculum

**Audience:** build and debug retrieval-augmented generation  
**Main medium:** `lessons/<module>/lesson.ipynb`

## How this curriculum was designed

Production hybrid RAG pattern and fusion theory:

- Dense (embeddings / k-NN) + sparse (**BM25**) → fusion (**RRF**, **DBSF**) → cross-encoder rerank → generate  
- Vector DB landscape & indexes (HNSW/IVF/PQ)  
- Sources: hybrid RAG guides (BM25+RRF), Qdrant DBSF docs, Weaviate hybrid fusion concepts, CMU/DL.AI RAG courses

## Curriculum map

| # | Module | Focus | Est. |
|---|--------|-------|------|
| 01 | [why RAG](lessons/01_why_rag/) | When to retrieve | 45–60m |
| 02 | [chunking / cosine](lessons/02_chunking_embeddings_cosine/) | Embeddings + cosine | 75–90m |
| 03 | [vector databases](lessons/03_vector_databases/) | Indexes & landscape | 75–90m |
| 04 | [dense KNN](lessons/04_dense_knn/) | Exact/ANN top-k | 75–90m |
| 05 | [BM25](lessons/05_sparse_bm25/) | Lexical retrieval | 75–90m |
| 06 | [RRF & DBSF](lessons/06_hybrid_rrf_dbsf/) | Hybrid fusion | 90–120m |
| 07 | [rerank & generate](lessons/07_rerank_generate/) | Cross-encoder + cite | 60–75m |
| 08 | [failures & eval](lessons/08_failure_modes_eval/) | Recall@k, ACL | 60–75m |

Interview: [`interview/questions.md`](interview/questions.md)

**Next:** [`../agents/`](../agents/)
