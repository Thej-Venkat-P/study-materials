import hashlib,json
def main():
    print(hashlib.sha256(b"x").hexdigest()[:8]); print("ok")
if __name__=="__main__": main()
