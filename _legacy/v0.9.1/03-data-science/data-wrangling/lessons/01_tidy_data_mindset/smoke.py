import pandas as pd
def main():
    w=pd.DataFrame({"id":[1],"a":[1],"b":[2]}); assert len(w.melt(id_vars="id"))==2; print("ok")
if __name__=="__main__": main()
