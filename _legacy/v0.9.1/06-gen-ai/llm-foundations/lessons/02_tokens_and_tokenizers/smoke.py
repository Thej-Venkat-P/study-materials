def main():
    from collections import Counter
    pairs = Counter({("a","b"): 3, ("b","c"): 1})
    assert pairs.most_common(1)[0][0] == ("a", "b")
    print("ok")
if __name__ == "__main__":
    main()
