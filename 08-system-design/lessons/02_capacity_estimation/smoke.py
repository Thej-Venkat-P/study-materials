def qps(events_per_day, peak_factor=3):
    avg = events_per_day / 86400
    return avg, avg * peak_factor

def main():
    avg, peak = qps(86400)
    assert abs(avg-1)<1e-9 and abs(peak-3)<1e-9
    print("ok")
if __name__=="__main__": main()
