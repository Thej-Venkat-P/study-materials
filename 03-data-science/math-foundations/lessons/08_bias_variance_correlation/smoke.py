import numpy as np
def main():
    assert abs(np.corrcoef([1,2,3],[1,2,3])[0,1]-1)<1e-9; print("ok")
if __name__=="__main__": main()
