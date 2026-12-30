package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// UserDB is a large type with many methods. Remind needs one of them.
type UserDB struct{ emails map[int]string }

// Email returns the address of a user.
func (db *UserDB) Email(id int) (string, error) {
	email, ok := db.emails[id]
	if !ok {
		return "", fmt.Errorf("no user %d", id)
	}
	return email, nil
}

// Delete removes a user.
func (db *UserDB) Delete(id int) { delete(db.emails, id) }

// emailFinder is what Remind needs. It is defined here, where it is used.
type emailFinder interface {
	Email(id int) (string, error)
}

// Remind writes a reminder for one user.
func Remind(w io.Writer, users emailFinder, id int) error {
	email, err := users.Email(id)
	if err != nil {
		return fmt.Errorf("remind user %d: %w", id, err)
	}
	_, err = fmt.Fprintf(w, "to %s: please return your books\n", email)
	return err
}

// sameEmail is a fake for tests: everybody has the same address.
type sameEmail string

func (s sameEmail) Email(int) (string, error) { return string(s), nil }

func smallInterface() {
	fmt.Println("\n== 3. a small interface where it is used ==")
	db := &UserDB{emails: map[int]string{7: "ada@example.com"}}
	fmt.Println(Remind(os.Stdout, db, 7))
	fmt.Println(Remind(os.Stdout, db, 8))

	var out strings.Builder // in a test: no database, no terminal
	err := Remind(&out, sameEmail("test@example.com"), 1)
	fmt.Printf("%q %v\n", out.String(), err)
}
