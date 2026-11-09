import pandas as pd
from sklearn.preprocessing import StandardScaler
def main():
    df=pd.DataFrame({"total_bill":[10.,20.,30.]}); StandardScaler().fit(df); print("ok")
if __name__=="__main__": main()
