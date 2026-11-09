def daily_temperatures(temperatures):
    n=len(temperatures); ans=[0]*n; st=[]
    for i,t in enumerate(temperatures):
        while st and temperatures[st[-1]] < t:
            j=st.pop(); ans[j]=i-j
        st.append(i)
    return ans

def main():
    assert daily_temperatures([73,74,75,71,69,72,76,73])==[1,1,4,2,1,1,0,0]
    print("ok")
if __name__=="__main__": main()
