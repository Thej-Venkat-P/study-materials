import numpy as np

def knn(query, matrix, k=3, metric="cosine"):
    q=np.asarray(query,float); X=np.asarray(matrix,float)
    qn=q/(np.linalg.norm(q)+1e-12)
    Xn=X/(np.linalg.norm(X,axis=1,keepdims=True)+1e-12)
    scores=Xn@qn
    idx=np.argsort(-scores)[:k]
    return [(int(i), float(scores[i])) for i in idx]

def main():
    X=np.eye(3); hits=knn([1,0,0], X, k=1)
    assert hits[0][0]==0
    print("ok")
if __name__=="__main__": main()
