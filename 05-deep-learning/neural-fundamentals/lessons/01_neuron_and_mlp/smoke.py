import numpy as np
def main():
    x=np.ones((2,3)); W=np.ones((3,2)); assert (x@W).shape==(2,2); print("ok")
if __name__=="__main__": main()
