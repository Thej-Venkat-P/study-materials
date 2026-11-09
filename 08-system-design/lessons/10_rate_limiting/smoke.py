class TokenBucket:
    def __init__(self, rate, capacity):
        self.rate=rate; self.capacity=capacity; self.tokens=capacity; self.ts=0.0
    def allow(self, now, cost=1):
        elapsed=now-self.ts
        self.tokens=min(self.capacity, self.tokens+elapsed*self.rate)
        self.ts=now
        if self.tokens>=cost:
            self.tokens-=cost; return True
        return False

def main():
    b=TokenBucket(1,2)
    assert b.allow(0) and b.allow(0) and not b.allow(0)
    print("ok")
if __name__=="__main__": main()
