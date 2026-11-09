class ListNode:
    def __init__(self, val=0, next=None):
        self.val, self.next = val, next

def reverse_list(head):
    prev=None
    while head:
        nxt=head.next; head.next=prev; prev,head=head,nxt
    return prev

def main():
    h=ListNode(1, ListNode(2, ListNode(3)))
    r=reverse_list(h)
    assert r.val==3 and r.next.val==2
    print("ok")
if __name__=="__main__": main()
