import pandas as pd
def main():
    print(pd.DataFrame({"a":[1,2],"b":[1,2]}).corr()); print("ok")
if __name__=="__main__": main()
