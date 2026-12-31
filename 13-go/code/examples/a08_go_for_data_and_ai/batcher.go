package main

import (
	"context"
	"fmt"
	"time"
)

// Batcher collects texts from many goroutines and gives them to a model together.
type Batcher struct {
	jobs chan job
}

type job struct {
	text string
	out  chan answer // has room for one answer, so the batcher never waits for a caller
}

type answer struct {
	vec []float32
	err error
}

// Model embeds several texts in one call.
type Model func(texts []string) ([][]float32, error)

// NewBatcher starts the batcher. It works until ctx ends.
// A batch is sent when it has size texts, or when its first text has waited for wait.
func NewBatcher(ctx context.Context, model Model, size int, wait time.Duration) *Batcher {
	b := &Batcher{jobs: make(chan job)}
	go func() {
		for {
			select {
			case first := <-b.jobs:
				answerAll(model, b.collect(first, size, wait))
			case <-ctx.Done():
				return
			}
		}
	}()
	return b
}

func (b *Batcher) collect(first job, size int, wait time.Duration) []job {
	batch := []job{first}
	timeout := time.After(wait)
	for len(batch) < size {
		select {
		case j := <-b.jobs:
			batch = append(batch, j)
		case <-timeout:
			return batch
		}
	}
	return batch
}

func answerAll(model Model, batch []job) {
	texts := make([]string, len(batch))
	for i, j := range batch {
		texts[i] = j.text
	}
	vecs, err := model(texts)
	if err == nil && len(vecs) != len(texts) {
		err = fmt.Errorf("model returned %d vectors for %d texts", len(vecs), len(texts))
	}
	for i, j := range batch {
		if err != nil {
			j.out <- answer{err: err}
			continue
		}
		j.out <- answer{vec: vecs[i]}
	}
}

// Embed looks like a call for one text. Behind it, the text shares a batch with others.
func (b *Batcher) Embed(ctx context.Context, text string) ([]float32, error) {
	j := job{text, make(chan answer, 1)}
	select {
	case b.jobs <- j:
	case <-ctx.Done():
		return nil, ctx.Err()
	}
	select {
	case a := <-j.out:
		return a.vec, a.err
	case <-ctx.Done():
		return nil, ctx.Err()
	}
}
