def chain(question):
    messages=[("system","Be brief."),("user",question)]
    text=f"echo:{messages[-1][1]}"
    return text.replace("echo:","").strip()

def main():
    assert chain("hi")=="hi"
    print("ok")
if __name__=="__main__": main()
