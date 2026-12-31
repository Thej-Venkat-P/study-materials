package main

import (
	"errors"
	"fmt"
	"log/slog"
	"time"
)

// Config holds everything that differs between your laptop and production.
type Config struct {
	Addr        string
	LogLevel    slog.Level
	Drain       time.Duration
	DatabaseURL Secret
}

// Secret is a text that must not end up in a log.
type Secret string

// String hides the value from fmt. Exercise 2 closes the other holes.
func (Secret) String() string { return "[hidden]" }

// loadConfig reads the configuration and reports all problems at once.
func loadConfig(getenv func(string) string) (Config, error) {
	cfg := Config{Addr: "127.0.0.1:8080", Drain: 5 * time.Second} // the defaults
	var problems []error
	if v := getenv("ADDR"); v != "" {
		cfg.Addr = v
	}
	if v := getenv("LOG_LEVEL"); v != "" {
		if err := cfg.LogLevel.UnmarshalText([]byte(v)); err != nil {
			problems = append(problems, fmt.Errorf("LOG_LEVEL: %w", err))
		}
	}
	if v := getenv("DRAIN"); v != "" {
		d, err := time.ParseDuration(v)
		if err != nil || d < 0 {
			problems = append(problems, fmt.Errorf("DRAIN: %q is not a duration such as 5s", v))
		}
		cfg.Drain = d
	}
	cfg.DatabaseURL = Secret(getenv("DATABASE_URL"))
	if cfg.DatabaseURL == "" {
		problems = append(problems, errors.New("DATABASE_URL: missing"))
	}
	return cfg, errors.Join(problems...)
}
