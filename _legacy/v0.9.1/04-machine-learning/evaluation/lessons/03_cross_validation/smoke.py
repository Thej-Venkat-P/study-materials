from sklearn.model_selection import cross_val_score
from sklearn.linear_model import LogisticRegression
from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=80,n_features=4,random_state=0)
    print(cross_val_score(LogisticRegression(max_iter=1000),X,y,cv=3).mean()); print("ok")
if __name__=="__main__": main()
