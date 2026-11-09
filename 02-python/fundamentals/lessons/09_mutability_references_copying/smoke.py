"""Smoke: mutability references copying."""
import copy

def main() -> None:
    a = [[1], [2]]
    b = a.copy()
    b[0].append(99)
    assert a[0] == [1, 99]
    a2 = [[1], [2]]
    c = copy.deepcopy(a2)
    c[0].append(99)
    assert a2[0] == [1]
    print("ok shallow shares, deep isolates")
if __name__ == "__main__":
    main()
