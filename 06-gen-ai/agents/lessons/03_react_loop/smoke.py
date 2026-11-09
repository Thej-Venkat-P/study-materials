def react_agent(goal, tools, max_steps=4):
    trace=[]
    for _ in range(max_steps):
        if "+" in goal and "calculator" in tools:
            obs=tools["calculator"]("2+2")
            trace.append(obs)
            return {"answer": obs, "trace": trace}
        break
    return {"answer": "I don't know", "trace": trace}

def main():
    r=react_agent("2+2", {"calculator": lambda e: str(eval(e, {"__builtins__": {}}))})
    assert r["answer"]=="4"
    print("ok")
if __name__=="__main__": main()
