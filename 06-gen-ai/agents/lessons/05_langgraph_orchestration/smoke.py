from typing import TypedDict, Literal

class AgentState(TypedDict):
    messages: list
    steps: int

def llm_node(state):
    state=dict(state)
    state["messages"]=list(state["messages"])+[{"role":"assistant","tool":"calculator","args":{"expression":"2+2"}}]
    state["steps"]+=1
    return state

def tool_node(state):
    last=state["messages"][-1]
    result=str(eval(last["args"]["expression"], {"__builtins__": {}}))
    state=dict(state)
    state["messages"]=list(state["messages"])+[{"role":"tool","content":result}]
    return state

def route(state) -> Literal["tools","end"]:
    last=state["messages"][-1]
    return "tools" if last.get("tool") and state["steps"]<3 else "end"

def main():
    s: AgentState={"messages":[{"role":"user","content":"?"}],"steps":0}
    s=llm_node(s); assert route(s)=="tools"
    s=tool_node(s); assert s["messages"][-1]["content"]=="4"
    print("ok")
if __name__=="__main__": main()
