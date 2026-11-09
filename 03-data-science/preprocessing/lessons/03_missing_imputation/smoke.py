from sklearn.impute import SimpleImputer
import numpy as np
def main():
    X=np.array([[1.],[np.nan]]); print(SimpleImputer().fit_transform(X)); print("ok")
if __name__=="__main__": main()
