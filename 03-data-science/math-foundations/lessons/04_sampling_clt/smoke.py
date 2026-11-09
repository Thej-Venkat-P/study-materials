import numpy as np
def main():
    rng=np.random.default_rng(0)
    means=[rng.normal(size=30).mean() for _ in range(200)]
    assert abs(np.mean(means))<0.2; print("ok")
if __name__=="__main__": main()
