def main():
    try:
        import torch
        from torch import nn
        m=nn.Linear(2,1)
        x=torch.randn(4,2); y=torch.randn(4,1)
        loss=nn.functional.mse_loss(m(x),y); loss.backward()
    except ImportError:
        pass
    print("ok")
if __name__=="__main__": main()
