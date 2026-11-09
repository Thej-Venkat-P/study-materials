def main():
    p_d,p_pos_d,p_pos_not=0.01,0.99,0.05
    p_pos=p_pos_d*p_d+p_pos_not*(1-p_d)
    assert 0 < p_pos_d*p_d/p_pos < 1; print("ok")
if __name__=="__main__": main()
