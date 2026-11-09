import bisect

def coin_change(coins, amount):
    INF=amount+1; dp=[INF]*(amount+1); dp[0]=0
    for a in range(1,amount+1):
        for c in coins:
            if c<=a: dp[a]=min(dp[a], dp[a-c]+1)
    return dp[amount] if dp[amount]!=INF else -1

def length_of_lis(nums):
    tails=[]
    for x in nums:
        i=bisect.bisect_left(tails,x)
        if i==len(tails): tails.append(x)
        else: tails[i]=x
    return len(tails)

def main():
    assert coin_change([1,2,5],11)==3
    assert length_of_lis([10,9,2,5,3,7,101,18])==4
    print("ok")
if __name__=="__main__": main()
