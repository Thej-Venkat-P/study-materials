import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from pathlib import Path
def main():
    fig,ax=plt.subplots(); ax.bar(["a","b"],[1,2]); p=Path("_b.png"); fig.savefig(p); plt.close(); p.unlink(); print("ok")
if __name__=="__main__": main()
