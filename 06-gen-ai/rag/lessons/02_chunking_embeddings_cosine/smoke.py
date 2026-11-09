import numpy as np

def cosine(a,b):
    a,b=np.asarray(a,float),np.asarray(b,float)
    return float(a@b/(np.linalg.norm(a)*np.linalg.norm(b)+1e-12))

def main():
    assert abs(cosine([1,0],[1,0])-1)<1e-9
    print("ok")
if __name__=="__main__": main()
