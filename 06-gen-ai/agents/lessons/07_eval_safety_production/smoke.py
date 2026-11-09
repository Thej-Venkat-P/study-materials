def score_trajectory(expected_tools, actual_tools):
    return 1.0 if expected_tools == actual_tools else 0.0

def main():
    assert score_trajectory(["a"],["a"])==1.0
    print("ok")
if __name__=="__main__": main()
