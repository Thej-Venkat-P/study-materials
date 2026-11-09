from sklearn.linear_model import LinearRegression
from sklearn.datasets import make_regression
def main():
    X,y=make_regression(n_samples=50,n_features=2,random_state=0)
    LinearRegression().fit(X,y); print("ok")
if __name__=="__main__": main()
