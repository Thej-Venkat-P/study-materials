from sklearn.linear_model import LogisticRegression
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=100,weights=[0.8,0.2],random_state=0)
    LogisticRegression(max_iter=1000,class_weight="balanced").fit(X,y); print("ok")
if __name__=="__main__": main()
