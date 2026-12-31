package main

//go:generate go run gen.go Status status.go

// Status is the state of an order.
type Status int

const (
	Open Status = iota
	Paid
	Shipped
)
