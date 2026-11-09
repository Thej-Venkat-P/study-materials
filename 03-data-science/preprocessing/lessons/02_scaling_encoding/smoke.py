from sklearn.preprocessing import StandardScaler
import numpy as np
def main():
    X=np.array([[0.],[10.]]); s=StandardScaler().fit(X); assert abs(s.transform(X).mean())<1e-9; print("ok")
if __name__=="__main__": main()
