def main():
    from collections import defaultdict, Counter
    table = defaultdict(Counter)
    for a, b in zip("a b a c".split(), "b a c a".split()):
        table[a][b] += 1
    assert sum(table["a"].values()) == 2
    print("ok")
if __name__ == "__main__":
    main()
