import itertools
from functools import reduce
def main():
    assert list(itertools.islice(range(10),3))==[0,1,2]
    assert reduce(lambda a,b:a+b,[1,2,3])==6
    print("ok")
if __name__ == "__main__": main()
