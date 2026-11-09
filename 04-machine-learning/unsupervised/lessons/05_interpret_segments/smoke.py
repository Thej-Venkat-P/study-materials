import pandas as pd
from sklearn.cluster import KMeans
def main():
    df=pd.DataFrame({"a":[1,2,10,11],"b":[1,2,10,11]})
    KMeans(2,n_init=5,random_state=0).fit(df); print("ok")
if __name__=="__main__": main()
