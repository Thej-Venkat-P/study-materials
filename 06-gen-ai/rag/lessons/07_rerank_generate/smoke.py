def pack_prompt(question, chunks):
    blocks="\n\n".join(f"[{c['id']}] {c['text']}" for c in chunks)
    return f"Q:{question}\n{blocks}"

def main():
    p=pack_prompt("x", [{"id":"c1","text":"hi"}])
    assert "[c1]" in p
    print("ok")
if __name__=="__main__": main()
