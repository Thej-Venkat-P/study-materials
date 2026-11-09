def out_dim(n,k,p=0,s=1): return (n+2*p-k)//s+1
def main():
    assert out_dim(28,3,1,1)==28; print("ok")
if __name__=="__main__": main()
