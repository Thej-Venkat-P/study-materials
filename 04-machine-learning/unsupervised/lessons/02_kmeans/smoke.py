from sklearn.cluster import KMeans
from sklearn.datasets import make_blobs
def main():
    X,_=make_blobs(n_samples=60,centers=2,random_state=0)
    KMeans(n_clusters=2,n_init=5,random_state=0).fit(X); print("ok")
if __name__=="__main__": main()
