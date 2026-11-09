import pandas as pd
def main():
    df=pd.DataFrame({"a":[1,2,3],"b":[1,2,3]}); assert abs(df.corr().iloc[0,1]-1)<1e-9; print("ok")
if __name__=="__main__": main()
