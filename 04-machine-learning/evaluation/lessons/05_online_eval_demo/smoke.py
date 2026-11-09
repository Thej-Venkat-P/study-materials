from sklearn.datasets import load_breast_cancer
from sklearn.linear_model import LogisticRegression
from sklearn.model_selection import train_test_split
def main():
    X,y=load_breast_cancer(return_X_y=True)
    Xtr,Xte,ytr,yte=train_test_split(X,y,random_state=0)
    LogisticRegression(max_iter=2000).fit(Xtr,ytr); print("ok")
if __name__=="__main__": main()
