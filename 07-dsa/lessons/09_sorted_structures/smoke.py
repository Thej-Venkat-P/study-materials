import bisect, heapq

def main():
    a=[1,3,5]; bisect.insort(a,4); assert a==[1,3,4,5]
    print("ok")
if __name__=="__main__": main()
