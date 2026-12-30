package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
)

func files() error {
	fmt.Println("\n== 5. files ==")
	dir, err := os.MkdirTemp("", "i07-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)

	path := filepath.Join(dir, "shop", "list.txt")
	err = os.WriteFile(path, []byte("tea\n"), 0o644)
	fmt.Println("folder is missing:", errors.Is(err, fs.ErrNotExist))

	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(path, []byte("tea\n"), 0o644); err != nil { // creates or replaces
		return err
	}
	if err := appendLine(path, "milk"); err != nil {
		return err
	}
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	fmt.Printf("%q\n", data)

	return filepath.WalkDir(dir, func(p string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		rel, err := filepath.Rel(dir, p)
		fmt.Println(filepath.ToSlash(rel), d.IsDir())
		return err
	})
}

func appendLine(path, line string) (err error) {
	f, err := os.OpenFile(path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, f.Close()) }()
	_, err = fmt.Fprintln(f, line)
	return err
}

func root() error {
	fmt.Println("\n== 6. staying inside a folder ==")
	dir, err := os.MkdirTemp("", "i07-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)
	uploads := filepath.Join(dir, "uploads")
	if err := os.Mkdir(uploads, 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "secret.txt"), []byte("the password"), 0o600); err != nil {
		return err
	}

	name := "../secret.txt" // comes from a user
	data, err := os.ReadFile(filepath.Join(uploads, name))
	fmt.Printf("filepath.Join: %q %v\n", data, err)

	safe, err := os.OpenRoot(uploads)
	if err != nil {
		return err
	}
	defer safe.Close()
	data, err = safe.ReadFile(name)
	fmt.Printf("os.Root: %q %v\n", data, err)
	return nil
}
