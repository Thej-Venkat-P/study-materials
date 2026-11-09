from sklearn.decomposition import PCA
from sklearn.datasets import load_breast_cancer
from sklearn.preprocessing import StandardScaler
def main():
    X,y=load_breast_cancer(return_X_y=True)
    PCA(2).fit(StandardScaler().fit_transform(X)); print("ok")
if __name__=="__main__": main()
