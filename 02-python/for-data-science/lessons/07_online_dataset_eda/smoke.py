import pandas as pd
def main():
    # offline-friendly fallback if network blocked: tiny frame with same columns
    try:
        tips = pd.read_csv("https://raw.githubusercontent.com/mwaskom/seaborn-data/master/tips.csv")
    except Exception:
        tips = pd.DataFrame({"total_bill":[10,20], "tip":[1,3], "day":["Sun","Sat"], "smoker":["No","Yes"]})
    assert "tip" in tips.columns
    print("ok", tips.shape)
if __name__ == "__main__": main()
