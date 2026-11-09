import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from pathlib import Path
def main():
    fig,ax=plt.subplots(); ax.plot([1,2],[1,2]); p=Path("_t.png"); fig.savefig(p); plt.close(); p.unlink(); print("ok")
if __name__=="__main__": main()
