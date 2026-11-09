def pick_rendition(bandwidth_kbps):
    ladder=[(480,800),(720,2000),(1080,5000)]
    choice=ladder[0]
    for rend in ladder:
        if rend[1] <= bandwidth_kbps*0.8: choice=rend
    return choice

def main():
    assert pick_rendition(6000)[0]==1080
    print("ok")
if __name__=="__main__": main()
