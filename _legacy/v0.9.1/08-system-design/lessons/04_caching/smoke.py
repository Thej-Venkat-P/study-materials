def main():
    cache={}; db={"a":1}
    def get(k):
        if k in cache: return cache[k],"hit"
        cache[k]=db[k]; return cache[k],"miss"
    assert get("a")[1]=="miss" and get("a")[1]=="hit"
    print("ok")
if __name__=="__main__": main()
