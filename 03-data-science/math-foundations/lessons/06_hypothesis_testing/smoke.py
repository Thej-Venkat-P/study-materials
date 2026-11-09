from math import erf, sqrt
def main():
    z=1.96; p=2*(1-0.5*(1+erf(abs(z)/sqrt(2)))); assert abs(p-0.05)<0.005; print("ok", round(p,3))
if __name__=="__main__": main()
