class TrieNode:
    def __init__(self):
        self.children={}; self.end=False

class Trie:
    def __init__(self):
        self.root=TrieNode()
    def insert(self, word):
        n=self.root
        for ch in word:
            n=n.children.setdefault(ch, TrieNode())
        n.end=True
    def search(self, word):
        n=self.root
        for ch in word:
            if ch not in n.children: return False
            n=n.children[ch]
        return n.end

def main():
    t=Trie(); t.insert("app"); assert t.search("app") and not t.search("apple")
    print("ok")
if __name__=="__main__": main()
