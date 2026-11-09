import hashlib
from bisect import bisect_right

class ConsistentHash:
    def __init__(self, nodes, vnodes=20):
        self.ring=[]; self.nodes={}
        for node in nodes:
            for i in range(vnodes):
                h=int(hashlib.md5(f"{node}#{i}".encode()).hexdigest(),16)
                self.ring.append(h); self.nodes[h]=node
        self.ring.sort()
    def get(self, key):
        h=int(hashlib.md5(key.encode()).hexdigest(),16)
        idx=bisect_right(self.ring,h)%len(self.ring)
        return self.nodes[self.ring[idx]]

def main():
    ch=ConsistentHash(["A","B","C"])
    assert ch.get("x") in {"A","B","C"}
    print("ok")
if __name__=="__main__": main()
