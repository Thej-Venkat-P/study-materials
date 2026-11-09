import numpy as np
def main():
    z = np.array([1.,1.])
    e = np.exp(z - z.max()); p = e/e.sum()
    assert abs(p.sum()-1)<1e-9
    print("ok")
if __name__ == "__main__":
    main()
