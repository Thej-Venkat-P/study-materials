from sklearn.tree import DecisionTreeClassifier
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=80,n_features=4,random_state=0)
    DecisionTreeClassifier(max_depth=2,random_state=0).fit(X,y); print("ok")
if __name__=="__main__": main()
