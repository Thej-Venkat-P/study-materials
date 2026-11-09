class SegmentTree:
    def __init__(self, data):
        self.n=len(data); self.t=[0]*(4*self.n); self._build(1,0,self.n-1,data)
    def _build(self,v,tl,tr,data):
        if tl==tr: self.t[v]=data[tl]; return
        tm=(tl+tr)//2
        self._build(2*v,tl,tm,data); self._build(2*v+1,tm+1,tr,data)
        self.t[v]=self.t[2*v]+self.t[2*v+1]
    def update(self,idx,val):
        self._upd(1,0,self.n-1,idx,val)
    def _upd(self,v,tl,tr,idx,val):
        if tl==tr: self.t[v]=val; return
        tm=(tl+tr)//2
        if idx<=tm: self._upd(2*v,tl,tm,idx,val)
        else: self._upd(2*v+1,tm+1,tr,idx,val)
        self.t[v]=self.t[2*v]+self.t[2*v+1]
    def query(self,l,r):
        return self._q(1,0,self.n-1,l,r)
    def _q(self,v,tl,tr,l,r):
        if l>r: return 0
        if l==tl and r==tr: return self.t[v]
        tm=(tl+tr)//2
        return self._q(2*v,tl,tm,l,min(r,tm))+self._q(2*v+1,tm+1,tr,max(l,tm+1),r)

def main():
    st=SegmentTree([1,3,5,7]); assert st.query(1,2)==8; st.update(1,10); assert st.query(1,2)==15
    print("ok")
if __name__=="__main__": main()
