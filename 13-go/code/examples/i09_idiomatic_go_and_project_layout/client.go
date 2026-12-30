package main

import (
	"fmt"
	"time"
)

// Client is a client of some service.
type Client struct {
	baseURL string
	timeout time.Duration
	retries int
}

// Option changes one setting of a Client.
type Option func(*Client)

// WithTimeout sets the limit for one request. The default is 10 seconds.
func WithTimeout(d time.Duration) Option {
	return func(c *Client) { c.timeout = d }
}

// WithRetries sets the number of further attempts. The default is 2.
func WithRetries(n int) Option {
	return func(c *Client) { c.retries = n }
}

// NewClient returns a client for the service at baseURL.
func NewClient(baseURL string, opts ...Option) *Client {
	c := &Client{baseURL: baseURL, timeout: 10 * time.Second, retries: 2}
	for _, opt := range opts {
		opt(c)
	}
	return c
}

// Config is the other way: a struct with all settings.
type Config struct {
	BaseURL string
	Timeout time.Duration // 0 means 10 seconds
	Retries int           // 0 means no retries
}

// NewClientFromConfig returns a client with these settings.
func NewClientFromConfig(cfg Config) *Client {
	if cfg.Timeout == 0 {
		cfg.Timeout = 10 * time.Second
	}
	return &Client{baseURL: cfg.BaseURL, timeout: cfg.Timeout, retries: cfg.Retries}
}

func settings() {
	fmt.Println("\n== 4. settings ==")
	const url = "https://api.example.com"
	show(NewClient(url))
	show(NewClient(url, WithTimeout(time.Second), WithRetries(0)))
	show(NewClientFromConfig(Config{BaseURL: url, Retries: 5}))
}

func show(c *Client) {
	fmt.Println("timeout", c.timeout, "retries", c.retries)
}
