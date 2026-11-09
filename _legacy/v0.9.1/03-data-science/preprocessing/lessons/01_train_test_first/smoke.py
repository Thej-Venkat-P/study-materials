from sklearn.model_selection import train_test_split
import numpy as np
def main():
    X=np.arange(40).reshape(20,2); y=np.arange(20)
    a,b,_,_=train_test_split(X,y,test_size=0.25,random_state=0); assert len(a)==15; print("ok")
if __name__=="__main__": main()
