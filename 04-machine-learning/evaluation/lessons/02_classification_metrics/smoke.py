from sklearn.metrics import f1_score
import numpy as np
def main():
    y=np.array([0,1,1]); p=np.array([0,1,0]); print(f1_score(y,p)); print("ok")
if __name__=="__main__": main()
