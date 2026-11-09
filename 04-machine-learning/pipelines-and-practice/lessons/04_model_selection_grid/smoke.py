from sklearn.model_selection import GridSearchCV
from sklearn.linear_model import LogisticRegression
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=60,n_features=4,random_state=0)
    GridSearchCV(LogisticRegression(max_iter=1000),{"C":[0.1,1]},cv=2).fit(X,y); print("ok")
if __name__=="__main__": main()
