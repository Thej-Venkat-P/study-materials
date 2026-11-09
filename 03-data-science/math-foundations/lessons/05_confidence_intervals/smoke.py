import numpy as np
def main():
    x=np.arange(10.); se=x.std(ddof=1)/np.sqrt(len(x)); assert se>0; print("ok")
if __name__=="__main__": main()
