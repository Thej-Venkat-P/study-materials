import pandas as pd
def main():
    tips=pd.DataFrame({"total_bill":[10.],"tip":[2.],"size":[2]})
    tips["tip_rate"]=tips["tip"]/tips["total_bill"]; assert abs(tips.tip_rate.iloc[0]-0.2)<1e-9; print("ok")
if __name__=="__main__": main()
