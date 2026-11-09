import numpy as np
def main():
    a, b = np.array([1.,0.]), np.array([1.,0.])
    assert abs(float(a@b/(np.linalg.norm(a)*np.linalg.norm(b))) - 1) < 1e-9
    print("ok")
if __name__ == "__main__":
    main()
