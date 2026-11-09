class CircuitBreaker:
    def __init__(self, threshold=2, cooldown=5):
        self.threshold=threshold; self.cooldown=cooldown
        self.failures=0; self.state="closed"; self.opened_at=None
    def call(self, fn, now):
        if self.state=="open":
            if now-self.opened_at>=self.cooldown: self.state="half_open"
            else: raise RuntimeError("circuit open")
        try:
            r=fn(); self.failures=0; self.state="closed"; return r
        except Exception:
            self.failures+=1
            if self.failures>=self.threshold:
                self.state="open"; self.opened_at=now
            raise

def main():
    cb=CircuitBreaker()
    def boom(): raise ValueError()
    for t in (0,1):
        try: cb.call(boom,t)
        except ValueError: pass
    assert cb.state=="open"
    print("ok")
if __name__=="__main__": main()
