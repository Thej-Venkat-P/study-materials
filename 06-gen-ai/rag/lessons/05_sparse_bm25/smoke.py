import math
from collections import Counter

def tokenize(s): return s.lower().split()

class ToyBM25:
    def __init__(self, docs, k1=1.5, b=0.75):
        self.docs=[tokenize(d) for d in docs]
        self.k1,self.b=k1,b
        self.N=len(docs)
        self.avgdl=sum(len(d) for d in self.docs)/max(self.N,1)
        df=Counter()
        for d in self.docs:
            for t in set(d): df[t]+=1
        self.idf={t: math.log(1+(self.N-f+0.5)/(f+0.5)) for t,f in df.items()}
    def score(self, query, idx):
        q=tokenize(query); d=self.docs[idx]; tf=Counter(d); dl=len(d); s=0.0
        for t in q:
            if t not in tf: continue
            freq=tf[t]
            s+=self.idf.get(t,0.0)*(freq*(self.k1+1))/(freq+self.k1*(1-self.b+self.b*dl/self.avgdl))
        return s
    def search(self, query, k=3):
        scores=[(i,self.score(query,i)) for i in range(self.N)]
        scores.sort(key=lambda x:-x[1]); return scores[:k]

def main():
    bm=ToyBM25(["alpha beta","gamma"])
    assert bm.search("alpha")[0][0]==0
    print("ok")
if __name__=="__main__": main()
