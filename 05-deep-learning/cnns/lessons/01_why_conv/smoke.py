import numpy as np
def main():
    assert len(np.convolve([1,2,3],[1,-1],"valid"))==2; print("ok")
if __name__=="__main__": main()
