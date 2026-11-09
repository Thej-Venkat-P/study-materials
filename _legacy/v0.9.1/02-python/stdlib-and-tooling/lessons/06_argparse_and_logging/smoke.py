import argparse, logging
def main():
    p=argparse.ArgumentParser(); p.add_argument("--x", type=int, default=1)
    assert p.parse_args([]).x==1
    logging.basicConfig(level=logging.INFO)
    print("ok")
if __name__ == "__main__": main()
