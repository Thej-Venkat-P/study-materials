from sklearn.dummy import DummyClassifier
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=50,random_state=0)
    DummyClassifier().fit(X,y); print("ok")
if __name__=="__main__": main()
