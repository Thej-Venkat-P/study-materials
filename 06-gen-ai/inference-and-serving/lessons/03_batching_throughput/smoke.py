def tokens_per_sec(batch, tok_per_req, seconds):
    return (batch * tok_per_req) / seconds

def main():
    assert tokens_per_sec(8, 100, 2.0) == 400
    print("ok")

if __name__ == "__main__":
    main()
