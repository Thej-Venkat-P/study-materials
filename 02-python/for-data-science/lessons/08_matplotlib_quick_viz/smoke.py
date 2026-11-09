import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from pathlib import Path
def main():
    fig,ax=plt.subplots(); ax.hist([1,2,2,3]); p=Path("_hist.png"); fig.savefig(p); plt.close(fig); p.unlink(); print("ok")
if __name__ == "__main__": main()
