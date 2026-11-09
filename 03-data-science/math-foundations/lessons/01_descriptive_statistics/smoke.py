import numpy as np
def main():
    x=np.array([1.,2,3]); assert x.mean()==2 and np.median(x)==2; print("ok")
if __name__=="__main__": main()
