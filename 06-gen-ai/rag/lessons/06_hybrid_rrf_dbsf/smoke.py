from collections import defaultdict
import numpy as np

def rrf_fuse(rank_lists, k=60):
    scores=defaultdict(float)
    for ranking in rank_lists:
        for rank, doc_id in enumerate(ranking, start=1):
            scores[doc_id]+=1.0/(k+rank)
    return sorted(scores.items(), key=lambda x:-x[1])

def dbsf_fuse(score_dicts, n_sigma=3.0):
    fused=defaultdict(float)
    for sd in score_dicts:
        vals=np.array(list(sd.values()), float)
        mu,sigma=float(vals.mean()), float(vals.std()+1e-12)
        lo,hi=mu-n_sigma*sigma, mu+n_sigma*sigma
        span=hi-lo if hi>lo else 1.0
        for doc,s in sd.items():
            norm=max(0.0, min(1.0, (s-lo)/span))
            fused[doc]+=norm
    return sorted(fused.items(), key=lambda x:-x[1])

def main():
    r=rrf_fuse([["a","b"],["b","a"]])
    assert r[0][0] in {"a","b"}
    d=dbsf_fuse([{"a":1.0,"b":0.1},{"a":5.0,"b":4.0}])
    assert d[0][0]=="a"
    print("ok")
if __name__=="__main__": main()
