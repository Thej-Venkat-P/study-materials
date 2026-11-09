def main():
    state={"u":(2.0,0.0)}; rate=1; cap=2; now=0; tokens,ts=state["u"]
    tokens=min(cap, tokens+(now-ts)*rate)
    assert tokens>=1
    print("ok")
if __name__=="__main__": main()
