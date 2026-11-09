import numpy as np
def main():
    assert np.tril(np.ones((3,3))).sum() == 6
    print("ok")
if __name__ == "__main__":
    main()
