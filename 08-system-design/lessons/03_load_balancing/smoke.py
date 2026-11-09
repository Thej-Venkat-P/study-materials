from itertools import cycle

def main():
    c=cycle(["a","b"]); assert next(c)=="a" and next(c)=="b"
    print("ok")
if __name__=="__main__": main()
