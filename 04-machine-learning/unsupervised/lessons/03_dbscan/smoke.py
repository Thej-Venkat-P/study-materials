from sklearn.cluster import DBSCAN
from sklearn.datasets import make_moons
def main():
    X,_=make_moons(n_samples=80,noise=0.1,random_state=0)
    DBSCAN(eps=0.3,min_samples=5).fit(X); print("ok")
if __name__=="__main__": main()
