"""Smoke: exceptions files."""
from pathlib import Path

def safe_div(a, b):
    try:
        return a / b
    except ZeroDivisionError:
        return None

def main() -> None:
    assert safe_div(1, 0) is None and safe_div(6, 3) == 2
    p = Path("_tmp_smoke.txt")
    p.write_text("hi\n", encoding="utf-8")
    assert "hi" in p.read_text(encoding="utf-8")
    p.unlink()
    print("ok")
if __name__ == "__main__":
    main()
