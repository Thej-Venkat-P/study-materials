from dataclasses import dataclass
@dataclass
class User:
    id: int
    name: str
def main():
    assert User(1,"a").name=="a"
    print("ok")
if __name__ == "__main__": main()
