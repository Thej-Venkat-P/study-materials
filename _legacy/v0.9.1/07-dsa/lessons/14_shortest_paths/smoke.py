import heapq
from collections import defaultdict

def dijkstra(n, edges, src):
    g=defaultdict(list)
    for u,v,w in edges: g[u].append((v,w))
    dist=[float('inf')]*n; dist[src]=0
    pq=[(0,src)]
    while pq:
        d,u=heapq.heappop(pq)
        if d!=dist[u]: continue
        for v,w in g[u]:
            nd=d+w
            if nd<dist[v]:
                dist[v]=nd; heapq.heappush(pq,(nd,v))
    return dist

def main():
    d=dijkstra(3,[(0,1,1),(1,2,1)],0)
    assert d[2]==2
    print("ok")
if __name__=="__main__": main()
