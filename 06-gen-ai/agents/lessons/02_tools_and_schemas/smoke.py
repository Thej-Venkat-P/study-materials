def dispatch(name, args, allow={"calculator"}):
    if name not in allow: return {"error": "denied"}
    if name=="calculator":
        return {"result": str(eval(args["expression"], {"__builtins__": {}}))}
    return {"error": "x"}

def main():
    assert dispatch("calculator", {"expression": "1+1"})["result"]=="2"
    assert "error" in dispatch("shell", {})
    print("ok")
if __name__=="__main__": main()
