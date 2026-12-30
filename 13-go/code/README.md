# Code for the Go track

One Go module (`example.com/studygo`, Go 1.27). Run everything from this folder.

| Folder | What is in it | Command |
|---|---|---|
| `examples/<name>/` | one runnable program per lesson, prints numbered sections | `go run ./examples/b04...` |
| `exercises/<name>/` | functions for you to write, with tests that fail until you're done | `go test ./exercises/b04...` |
| `solutions/<name>/` | the same functions solved, the same tests | `go test ./solutions/b04...` |
| `projects/<name>/` | reference versions of the three projects | `go test ./projects/...` |

`<name>` is a section letter (`b` basics, `i` intermediate, `a` advanced, `p` projects, `d` data structures), the lesson number and the topic, for example `b04_arrays_slices_and_maps`. Three dots stand for the rest of the name.

```bash
go test ./exercises/b04... -run TestChunk     # one exercise
go test -v ./exercises/b04...                 # show every test
go test -race ./solutions/...                 # with the race detector (needs a C compiler)
go vet ./... && gofmt -l .                    # find suspicious code and unformatted files
```

From the root of the repository, `.venv/bin/python tools/check_go.py` runs all checks of the track.

Please don't run `go mod tidy` while the track is in progress. It would remove packages that later lessons need.
