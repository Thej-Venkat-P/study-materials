"""Smoke: strings."""
def main() -> None:
    s = "Python"
    assert s[0:3] == "Pyt" and len(s) == 6
    assert "-".join(["a", "b"]) == "a-b"
    print("ok", f"{s}!")
if __name__ == "__main__":
    main()
