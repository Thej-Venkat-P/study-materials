from sklearn.ensemble import RandomForestClassifier
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=100,n_features=5,random_state=0)
    RandomForestClassifier(n_estimators=20,random_state=0).fit(X,y); print("ok")
if __name__=="__main__": main()
