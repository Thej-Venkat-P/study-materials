from collections import Counter, defaultdict, deque, namedtuple
def main():
    assert Counter("ab")["a"]==1
    d=defaultdict(int); d["x"]+=1; assert d["x"]==1
    Point=namedtuple("Point","x y"); assert Point(1,2).x==1
    print("ok")
if __name__ == "__main__": main()
