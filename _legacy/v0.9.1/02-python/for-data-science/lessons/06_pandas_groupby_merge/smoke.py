import pandas as pd
def main():
    df=pd.DataFrame({"g":["a","a","b"],"v":[1,2,3]})
    assert float(df.groupby("g")["v"].mean()["a"])==1.5
    print("ok")
if __name__ == "__main__": main()
