import pandas as pd
def main():
    a=pd.DataFrame({"k":[1],"x":[1]}); b=pd.DataFrame({"k":[1],"y":[2]})
    assert len(a.merge(b,on="k"))==1; print("ok")
if __name__=="__main__": main()
