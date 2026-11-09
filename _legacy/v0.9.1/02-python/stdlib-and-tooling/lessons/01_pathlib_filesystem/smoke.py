from pathlib import Path
def main():
    d = Path("_smoke_pathlib"); d.mkdir(exist_ok=True)
    f = d/"a.txt"; f.write_text("x", encoding="utf-8")
    assert f.read_text(encoding="utf-8")=="x"
    f.unlink(); d.rmdir(); print("ok")
if __name__ == "__main__": main()
