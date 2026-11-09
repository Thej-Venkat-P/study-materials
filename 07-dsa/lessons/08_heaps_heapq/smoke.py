import heapq

def find_kth_largest(nums, k):
    h=[]
    for x in nums:
        heapq.heappush(h,x)
        if len(h)>k: heapq.heappop(h)
    return h[0]

def main():
    assert find_kth_largest([3,2,1,5,6,4],2)==5
    print("ok")
if __name__=="__main__": main()
