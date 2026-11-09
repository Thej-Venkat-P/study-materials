"""Smoke: decorators."""
import functools

def shout(fn):
    @functools.wraps(fn)
    def wrapper(*args, **kwargs):
        return str(fn(*args, **kwargs)).upper()
    return wrapper

@shout
def greet(name):
    return f"hello {name}"

def main():
    assert greet("ada") == "HELLO ADA"
    assert greet.__name__ == "greet"
    print("ok")
if __name__ == "__main__":
    main()
