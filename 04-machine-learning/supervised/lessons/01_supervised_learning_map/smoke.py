from sklearn.datasets import make_classification
def main():
    X,y=make_classification(n_samples=50,n_features=4,random_state=0); assert len(set(y))>=2; print("ok")
if __name__=="__main__": main()
