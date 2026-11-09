from sklearn.datasets import make_classification
from sklearn.linear_model import LogisticRegression
def main():
    X,y=make_classification(n_samples=80,n_features=4,random_state=0)
    LogisticRegression(max_iter=1000).fit(X,y); print("ok")
if __name__=="__main__": main()
