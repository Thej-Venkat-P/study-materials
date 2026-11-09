import json, csv, io
from datetime import datetime, timedelta
def main():
    assert json.loads(json.dumps({"a":1}))["a"]==1
    rows=list(csv.DictReader(io.StringIO("a,b\n1,2\n")))
    assert rows[0]["a"]=="1"
    assert (datetime(2026,1,1)+timedelta(days=1)).day==2
    print("ok")
if __name__ == "__main__": main()
