package main

import (
	"slices"
	"sync"
)

// Book is one book on the shelf.
type Book struct {
	ID    int    `json:"id"`
	Title string `json:"title"`
}

// Shelf keeps books in memory. Several requests may use it at the same time.
type Shelf struct {
	mu    sync.Mutex // protects books
	books []Book
}

// Add stores a book and returns it with its ID.
func (s *Shelf) Add(title string) Book {
	s.mu.Lock()
	defer s.mu.Unlock()
	b := Book{ID: len(s.books) + 1, Title: title}
	s.books = append(s.books, b)
	return b
}

// All returns a copy of the list.
func (s *Shelf) All() []Book {
	s.mu.Lock()
	defer s.mu.Unlock()
	return slices.Clone(s.books)
}

// Get returns the book with this ID.
func (s *Shelf) Get(id int) (Book, bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if id < 1 || id > len(s.books) {
		return Book{}, false
	}
	return s.books[id-1], true
}
