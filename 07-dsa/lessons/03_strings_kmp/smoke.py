def prefix_function(s):
    n=len(s); pi=[0]*n; j=0
    for i in range(1,n):
        while j>0 and s[i]!=s[j]: j=pi[j-1]
        if s[i]==s[j]: j+=1
        pi[i]=j
    return pi

def kmp_search(text, pattern):
    if not pattern: return 0
    pi=prefix_function(pattern); j=0
    for i,ch in enumerate(text):
        while j>0 and ch!=pattern[j]: j=pi[j-1]
        if ch==pattern[j]: j+=1
        if j==len(pattern): return i-j+1
    return -1

def main():
    assert kmp_search("sadbutsad","sad")==0
    assert prefix_function("AAAA")[-1]==3
    print("ok")
if __name__=="__main__": main()
