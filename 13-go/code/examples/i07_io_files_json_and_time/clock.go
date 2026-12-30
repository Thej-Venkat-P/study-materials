package main

import (
	"fmt"
	"time"
	_ "time/tzdata" // the time zone database inside the program
)

func durations() error {
	fmt.Println("\n== 11. durations ==")
	d := 90 * time.Second
	fmt.Println(d, d.Minutes(), d+500*time.Millisecond)

	seconds := 5 // a number from a configuration file
	fmt.Println(time.Duration(seconds)*time.Second, time.Duration(seconds))

	d, err := time.ParseDuration("1h15m")
	fmt.Println(int(d.Minutes()), d.Round(time.Hour), err)
	return nil
}

func layouts() error {
	fmt.Println("\n== 12. text and time ==")
	t := time.Date(2026, time.December, 30, 17, 5, 0, 0, time.UTC)
	fmt.Println(t.Format("2006-01-02 15:04"))
	fmt.Println(t.Format("Mon, 2 Jan 2006, 3:04 PM"))
	fmt.Println(t.Format(time.RFC3339))
	fmt.Println(t.Format("YYYY-MM-DD")) // a layout from another language

	t, err := time.Parse(time.DateOnly, "2027-02-28")
	fmt.Println(t, err)
	_, err = time.Parse(time.DateOnly, "2027-02-30")
	fmt.Println(err)
	return nil
}

func zones() error {
	fmt.Println("\n== 13. zones and calendars ==")
	berlin, err := time.LoadLocation("Europe/Berlin")
	if err != nil {
		return err
	}
	kolkata, err := time.LoadLocation("Asia/Kolkata")
	if err != nil {
		return err
	}
	meeting := time.Date(2027, 3, 27, 9, 0, 0, 0, berlin)
	there := meeting.In(kolkata)
	fmt.Println(meeting)
	fmt.Println(there)
	fmt.Println(meeting == there, meeting.Equal(there), there.Sub(meeting))

	fmt.Println("24 hours later:", meeting.Add(24*time.Hour).Format("Mon 15:04 MST"))
	fmt.Println("the next day:  ", meeting.AddDate(0, 0, 1).Format("Mon 15:04 MST"))
	fmt.Println(time.Date(2027, 1, 31, 0, 0, 0, 0, time.UTC).AddDate(0, 1, 0).Format(time.DateOnly))
	return nil
}
