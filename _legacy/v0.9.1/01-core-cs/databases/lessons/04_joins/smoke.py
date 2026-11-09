import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from sql_sandbox import connect, bootstrap

def main():
    con = bootstrap(connect())
    n = con.execute("select count(*) from customers").fetchone()[0]
    assert n == 5
    print("ok", n)

if __name__ == "__main__":
    main()
