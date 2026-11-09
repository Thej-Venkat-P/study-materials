import numpy as np
def main():
    x=np.random.default_rng(0).normal(size=1000); assert abs(x.mean())<0.1; print("ok")
if __name__=="__main__": main()
