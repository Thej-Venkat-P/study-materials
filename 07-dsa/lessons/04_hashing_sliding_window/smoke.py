def length_of_longest_substring(s):
    last={}; left=best=0
    for right,ch in enumerate(s):
        if ch in last and last[ch]>=left: left=last[ch]+1
        last[ch]=right
        best=max(best, right-left+1)
    return best

def main():
    assert length_of_longest_substring("abcabcbb")==3
    print("ok")
if __name__=="__main__": main()
