import pandas as pd
def main():
    x=pd.Series([1,2,3,100]); print(x.quantile([0.25,0.75]).tolist()); print("ok")
if __name__=="__main__": main()
