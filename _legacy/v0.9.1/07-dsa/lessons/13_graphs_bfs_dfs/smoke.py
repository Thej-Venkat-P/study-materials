from collections import defaultdict

def can_finish(num_courses, prerequisites):
    g=defaultdict(list)
    for a,b in prerequisites: g[b].append(a)
    WHITE,GRAY,BLACK=0,1,2
    color=[WHITE]*num_courses
    def dfs(u):
        color[u]=GRAY
        for v in g[u]:
            if color[v]==GRAY: return False
            if color[v]==WHITE and not dfs(v): return False
        color[u]=BLACK
        return True
    return all(color[i]!=WHITE or dfs(i) for i in range(num_courses))

def main():
    assert can_finish(2,[[1,0]]) and not can_finish(2,[[1,0],[0,1]])
    print("ok")
if __name__=="__main__": main()
