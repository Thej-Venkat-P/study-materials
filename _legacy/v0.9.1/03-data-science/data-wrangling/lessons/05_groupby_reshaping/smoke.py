import pandas as pd
def main():
    df=pd.DataFrame({"g":["a","a"],"v":[1,2]}); assert df.groupby("g")["v"].sum().iloc[0]==3; print("ok")
if __name__=="__main__": main()
