import numpy as np
def main():
    x=np.ones((2,2)); e=np.exp(x-x.max(1,keepdims=True)); w=e/e.sum(1,keepdims=True)
    assert np.allclose(w.sum(1),1); print("ok")
if __name__=="__main__": main()
