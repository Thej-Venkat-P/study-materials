import pandas as pd
def main():
    df=pd.DataFrame({"x":[1,None]}); assert df["x"].isna().sum()==1; print("ok")
if __name__ == "__main__": main()
