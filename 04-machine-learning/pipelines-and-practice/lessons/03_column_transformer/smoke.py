import pandas as pd
from sklearn.compose import ColumnTransformer
from sklearn.preprocessing import OneHotEncoder, StandardScaler
def main():
    df=pd.DataFrame({"c":["a","b"],"x":[1.,2.]})
    ColumnTransformer([("n",StandardScaler(),["x"]),("c",OneHotEncoder(),["c"])]).fit(df); print("ok")
if __name__=="__main__": main()
