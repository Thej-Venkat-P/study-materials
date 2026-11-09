import pandas as pd
def main():
    df=pd.DataFrame({"g":["a","a","b"],"y":[1,2,3]}); print(df.groupby("g")["y"].mean()); print("ok")
if __name__=="__main__": main()
