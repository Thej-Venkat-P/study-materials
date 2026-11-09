"""Smoke: conditionals."""
def main() -> None:
    score = 85
    if score >= 90:
        grade = "A"
    elif score >= 80:
        grade = "B"
    else:
        grade = "C"
    assert grade == "B"
    assert bool("0") is True
    print("ok", grade)
if __name__ == "__main__":
    main()
