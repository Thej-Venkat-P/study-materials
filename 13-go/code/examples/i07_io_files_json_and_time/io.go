package main

import (
	"bufio"
	"bytes"
	"compress/gzip"
	"crypto/sha256"
	"fmt"
	"io"
	"strings"
)

func readByHand() error {
	fmt.Println("== 1. reading by hand ==")
	r := strings.NewReader("tea and milk")
	buf := make([]byte, 5)
	for {
		n, err := r.Read(buf)
		fmt.Printf("%d %q %v\n", n, buf[:n], err)
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
	}
}

func pipeline() error {
	fmt.Println("\n== 2. a pipeline ==")
	source := strings.NewReader(strings.Repeat("buy milk\n", 100_000))

	var packed bytes.Buffer
	zip := gzip.NewWriter(&packed)
	hash := sha256.New()
	n, err := io.Copy(io.MultiWriter(zip, hash), source) // one source, two targets
	if err != nil {
		return err
	}
	if err := zip.Close(); err != nil { // writes the rest
		return err
	}
	fmt.Println(n, "bytes in, less than 5000 out:", packed.Len() < 5000)
	fmt.Printf("hash %x...\n", hash.Sum(nil)[:4])

	unzip, err := gzip.NewReader(&packed)
	if err != nil {
		return err
	}
	start, err := io.ReadAll(io.LimitReader(unzip, 17)) // never more than 17 bytes
	fmt.Printf("%q %v\n", start, err)
	return nil
}

func lines() error {
	fmt.Println("\n== 3. line by line ==")
	sc := bufio.NewScanner(strings.NewReader("tea 4\nmilk 2\r\nbread 3"))
	for sc.Scan() {
		fmt.Printf("%q ", sc.Text())
	}
	fmt.Println(sc.Err())

	long := "short\n" + strings.Repeat("x", 70_000) + "\nend\n"
	fmt.Println(countLines(long, 0))
	fmt.Println(countLines(long, 1<<20))
	return nil
}

// countLines counts the lines of text. limit is the longest allowed line, 0 means the default.
func countLines(text string, limit int) (int, error) {
	sc := bufio.NewScanner(strings.NewReader(text))
	if limit > 0 {
		sc.Buffer(nil, limit)
	}
	n := 0
	for sc.Scan() {
		n++
	}
	return n, sc.Err()
}

func buffered() error {
	fmt.Println("\n== 4. a writer with a buffer ==")
	var target bytes.Buffer
	w := bufio.NewWriter(&target)
	fmt.Fprintf(w, "%d apples", 12)
	fmt.Println("before Flush:", target.Len())
	if err := w.Flush(); err != nil {
		return err
	}
	fmt.Println("after Flush: ", target.Len())
	return nil
}
