import numpy as np
def main():
    a=np.random.default_rng(0).binomial(1,0.1,1000); print("ok", a.mean())
if __name__=="__main__": main()
