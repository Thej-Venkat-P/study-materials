def supervisor(task):
    if "code" in task.lower(): return "coder"
    if "search" in task.lower() or "docs" in task.lower(): return "research"
    return "general"

def main():
    assert supervisor("search docs")=="research"
    print("ok")
if __name__=="__main__": main()
