"""Smoke: functions."""
def good(x=None):
    if x is None:
        x = []
    x.append(1)
    return x

def main() -> None:
    assert good() == [1] and good() == [1]
    assert [x * x for x in range(4) if x % 2 == 0] == [0, 4]
    print("ok")
if __name__ == "__main__":
    main()
