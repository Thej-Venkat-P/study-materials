"""Smoke: context managers."""
from contextlib import contextmanager

@contextmanager
def tag(name):
    print(f"<{name}>")
    yield
    print(f"</{name}>")

def main():
    with tag("x"):
        pass
    print("ok")
if __name__ == "__main__":
    main()
