from collections import defaultdict, deque

def main():
    t=defaultdict(deque); t["u"].appendleft(1); assert t["u"][0]==1
    print("ok")
if __name__=="__main__": main()
