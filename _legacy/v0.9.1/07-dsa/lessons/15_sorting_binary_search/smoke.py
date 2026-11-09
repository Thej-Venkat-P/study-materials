import math

def min_eating_speed(piles, h):
    def ok(k):
        return sum(math.ceil(p/k) for p in piles) <= h
    lo,hi=1,max(piles)
    while lo<hi:
        mid=(lo+hi)//2
        if ok(mid): hi=mid
        else: lo=mid+1
    return lo

def main():
    assert min_eating_speed([3,6,7,11],8)==4
    print("ok")
if __name__=="__main__": main()
