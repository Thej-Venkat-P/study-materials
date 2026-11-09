def pick_store(requirement):
    if "joins" in requirement: return "RDS/Postgres"
    if "blob" in requirement: return "S3"
    return "Postgres"

def main():
    assert pick_store("needs joins")=="RDS/Postgres"
    print("ok")
if __name__=="__main__": main()
