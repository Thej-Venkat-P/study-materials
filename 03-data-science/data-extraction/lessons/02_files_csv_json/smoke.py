import csv, io
def main():
    rows=list(csv.DictReader(io.StringIO("a,b\n1,2\n"))); assert rows[0]["a"]=="1"; print("ok")
if __name__=="__main__": main()
