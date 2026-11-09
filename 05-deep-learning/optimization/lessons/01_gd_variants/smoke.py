def main():
    w=1.0
    for _ in range(3): w-=0.1*2*w
    assert abs(w)<1; print("ok")
if __name__=="__main__": main()
