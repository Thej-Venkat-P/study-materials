class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val, self.left, self.right = val, left, right

def max_depth(root):
    if not root: return 0
    return 1+max(max_depth(root.left), max_depth(root.right))

def is_valid_bst(root):
    def ok(node, lo, hi):
        if not node: return True
        if not (lo < node.val < hi): return False
        return ok(node.left, lo, node.val) and ok(node.right, node.val, hi)
    return ok(root, float('-inf'), float('inf'))

def main():
    t=TreeNode(2, TreeNode(1), TreeNode(3))
    assert max_depth(t)==2 and is_valid_bst(t)
    print("ok")
if __name__=="__main__": main()
