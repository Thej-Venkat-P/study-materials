ALPHABET="0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

def encode_base62(num):
    if num==0: return ALPHABET[0]
    out=[]
    while num:
        num,rem=divmod(num,62); out.append(ALPHABET[rem])
    return "".join(reversed(out))

def main():
    assert encode_base62(0)=="0"
    n=12345; s=encode_base62(n)
    x=0
    for ch in s: x=x*62+ALPHABET.index(ch)
    assert x==n
    print("ok")
if __name__=="__main__": main()
