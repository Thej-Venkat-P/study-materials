import numpy as np
def main():
    x = np.array([[0.1, 0.9, 0.2]])
    idx = np.argpartition(-x, 2, axis=1)[:, :2]
    assert 1 in idx[0]
    print("ok")
if __name__ == "__main__":
    main()
