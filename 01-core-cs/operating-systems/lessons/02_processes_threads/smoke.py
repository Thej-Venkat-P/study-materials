import threading
def main():
    x={"n":0}
    def f():
        for _ in range(100): x["n"]+=1
    t=threading.Thread(target=f); t.start(); t.join()
    assert x["n"]==100; print("ok")
if __name__=="__main__": main()
