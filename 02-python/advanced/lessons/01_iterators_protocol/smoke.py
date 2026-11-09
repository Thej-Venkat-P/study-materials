"""Smoke: iterators."""
class Countdown:
    def __init__(self, start):
        self.current = start
    def __iter__(self):
        return self
    def __next__(self):
        if self.current <= 0:
            raise StopIteration
        self.current -= 1
        return self.current + 1

def main():
    assert list(Countdown(3)) == [3, 2, 1]
    print("ok", list(iter([1, 2])))
if __name__ == "__main__":
    main()
