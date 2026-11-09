def choose_model(domain):
    if domain in {"payments","inventory"}: return "CP"
    if domain in {"likes","feed_ranking"}: return "AP"
    return "discuss"

def main():
    assert choose_model("payments")=="CP"
    print("ok")
if __name__=="__main__": main()
