import numpy as np
def main():
    assert (np.ones((8,3))@np.ones((3,5))).shape==(8,5); print("ok")
if __name__=="__main__": main()
