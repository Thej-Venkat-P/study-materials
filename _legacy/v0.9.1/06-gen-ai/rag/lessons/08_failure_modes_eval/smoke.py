def recall_at_k(retrieved_ids, relevant_ids, k):
    top=set(retrieved_ids[:k]); rel=set(relevant_ids)
    return len(top&rel)/len(rel) if rel else 0.0

def main():
    assert abs(recall_at_k(["a","b","c"],["a","d"],3)-0.5)<1e-9
    print("ok")
if __name__=="__main__": main()
