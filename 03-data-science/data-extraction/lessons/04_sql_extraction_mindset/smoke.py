import sqlite3
def main():
    c=sqlite3.connect(":memory:"); c.execute("create table t(x int); insert into t values (1)");
    assert c.execute("select x from t").fetchone()[0]==1; print("ok")
if __name__=="__main__": main()
