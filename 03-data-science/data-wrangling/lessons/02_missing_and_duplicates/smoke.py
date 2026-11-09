import pandas as pd, numpy as np
def main():
    s=pd.Series([1,np.nan]); assert s.isna().sum()==1; print("ok")
if __name__=="__main__": main()
