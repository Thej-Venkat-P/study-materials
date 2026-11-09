from collections import deque

def main():
    q=deque([1]); assert q.popleft()==1
    print("ok")
if __name__=="__main__": main()
