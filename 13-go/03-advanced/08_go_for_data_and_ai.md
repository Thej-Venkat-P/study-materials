# Go for data and AI — the programs around the model, a small vector search, and what stays in Python

**13 · Go › Advanced · Lesson 08** · ~60 min · Level: Stretch · Prerequisites: [Select, context and concurrency patterns](../02-intermediate/04_select_context_and_concurrency_patterns.md), [Memory layout and performance](02_memory_layout_and_performance.md), [Go and Python](07_go_and_python.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/a08...` It needs no model, no download and no network.
> **Benchmarks:** `go test -bench=. ./examples/a08...`, and with the experimental SIMD package: `GOEXPERIMENT=simd go test -bench=. ./examples/a08...`
> **Check your exercises:** `go test ./exercises/a08...` · solutions in `code/solutions/a08_go_for_data_and_ai/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Say which parts of an AI system are often written in Go, and which ones aren't.
- Write a small vector search, and measure how far it goes.
- Explain why Go is slower than NumPy at pure arithmetic, and what changes that.
- Collect requests from many goroutines into one call to a model.
- Decide between Go and Python for a data or AI task.

## Big picture

A restaurant needs a cook, and it needs people who take orders, carry plates and keep the queue short. In an AI system the model is the cook. Go is seldom the cook. It's very often everything else:

```mermaid
flowchart LR
    U["users"] --> G["your service, gateway<br/>limits, keys, retries<br/>often Go"]
    G --> M["model server<br/>Python and C++, GPU"]
    G --> V["vector database<br/>Go, Rust, C++"]
    K["Kubernetes and its<br/>AI extensions<br/>Go"] -. "starts and stops" .-> M
    T["training, notebooks<br/>Python"] -. "delivers the weights" .-> M
```

The reason is the kind of work. The programs around a model serve thousands of connections that mostly wait, and they run for months. That's what goroutines and a single binary are good at. The model itself multiplies large matrices, and that's done by C++ and GPU code with a Python surface.

## 1. Who uses Go for what

All projects were looked up on GitHub on **31 December 2026**. The stars show how well known a project is, not how good it is.

| Project | What it does | Written in | Stars |
|---|---|---|---:|
| [Ollama](https://github.com/ollama/ollama) | runs language models on your own computer, with an HTTP API | Go around llama.cpp (C++) | 192,000 |
| [Milvus](https://github.com/milvus-io/milvus) | distributed vector database | Go and C++ | 47,000 |
| [Weaviate](https://github.com/weaviate/weaviate) | vector database that stores objects and vectors | Go | 17,000 |
| [chromem-go](https://github.com/philippgille/chromem-go) | vector database as a library inside your program | Go | 1,100 |
| [Bifrost](https://github.com/maximhq/bifrost) | gateway in front of many model providers | Go | 10,800 |
| [KServe](https://github.com/kserve/kserve) | model serving on Kubernetes | Go; the models run in vLLM and others | 6,400 |
| [MCP Go SDK](https://github.com/modelcontextprotocol/go-sdk) | official library for [MCP](../../07-gen-ai/07-agents/07_protocols_mcp_and_a2a.ipynb) servers and clients | Go | 5,500 |

For the model providers there are official Go libraries as well, for example from [OpenAI](https://github.com/openai/openai-go), [Anthropic](https://github.com/anthropics/anthropic-sdk-go) and [Google](https://github.com/googleapis/go-genai).

Now the other side. [PyTorch](https://github.com/pytorch/pytorch) (107,000 stars) and the model server [vLLM](https://github.com/vllm-project/vllm) (100,000) are Python projects with C++ below. Go has competitors in its own places, too: the vector database [Qdrant](https://github.com/qdrant/qdrant) is written in Rust, and the gateway [LiteLLM](https://github.com/BerriAI/litellm) in Python with a core in Rust.

Look at Ollama and Milvus again: **Go organises, C++ calculates.** Section 3 shows why.

## 2. A vector search in one file

A vector search finds texts with a similar meaning. An embedding model turns each text into a list of numbers, and similar texts get similar lists ([how that works](../../07-gen-ai/01-llm-foundations/03_embeddings_and_vector_spaces.ipynb)). We have no model here, so our `Embed` counts groups of three letters. A hash function decides which of the 256 numbers belongs to a group. It knows letters, not meanings.

The index keeps all vectors in **one** block:

```go
type Index struct {
	dim  int
	ids  []string
	data []float32 // all vectors in one block: vector i is data[i*dim : (i+1)*dim]
}
```

A `[][]float32` would work, but then every vector is a separate object somewhere in memory. One block is read from front to back, which the processor likes ([lesson 02](02_memory_layout_and_performance.md)), and the garbage collector sees one object without pointers.

`Add` scales each vector to length 1. After that, the similarity (the cosine of the angle) is only a **dot product**: multiply in pairs, add up.

```go
func Dot(a, b []float32) float32 {
	b = b[:len(a)] // one check here instead of one in every round
	var sum float32
	for i, x := range a {
		sum += x * b[i]
	}
	return sum
}
```

The search compares the query with every vector and keeps the best `k`:

```go
func (t *top) add(h Hit) {
	full := len(t.hits) >= t.k
	if full && (t.k <= 0 || compare(h, t.hits[t.k-1]) >= 0) {
		return // the usual case: not better than the worst of the best
	}
	if full {
		t.hits = t.hits[:t.k-1]
	}
	at, _ := slices.BinarySearchFunc(t.hits, h, compare)
	t.hits = slices.Insert(t.hits, at, h)
}
```

```text
how to sort structs
  0.49 sorting
  0.29 channels
waiting goroutines
  0.41 channels
  0.23 tea
hot drinks
  0.17 channels
  0.09 context
```

**What just happened:** seven notes became 1,792 numbers in one slice. The first two questions share letters with the right note, so it wins. "hot drinks" should find the note about green tea, but the two have no group of letters in common. The hits are accidents: different groups with the same place among the 256. A real embedding model closes that gap, and the rest of the program would stay the same.

Nearly every vector is rejected by the first `if`, so the sorted list costs little. For a large `k`, use [a heap](../05-data-structures/07_heaps_and_priority_queues.md).

## 3. How fast is it?

The search is easy to split, because every goroutine gets its own range and its own list:

```go
	parts := make([]top, workers)
	var wg sync.WaitGroup
	for w := range workers {
		wg.Go(func() {
			from, to := w*x.Len()/workers, (w+1)*x.Len()/workers
			parts[w] = x.scan(query, k, from, to) // each goroutine writes only its own part
		})
	}
	wg.Wait()
```

The benchmark uses 100,000 random vectors with 384 numbers each, together 154 MB. Medians on the author's machine (12 logical cores), 31 December 2026:

| Compare the query with all 100,000 vectors | One core | All cores |
|---|---:|---:|
| Go, `Dot` | 16.5 ms | |
| Go, `Dot4` (four sums) | 14.4 ms | |
| Go, `DotSIMD` (experimental) | 7.5 ms | |
| Go, complete search with `Dot4`, 10 best | 15.2 ms | 4.0 ms |
| NumPy 2.5, `data @ query` | 5.4 ms | 2.3 ms |
| NumPy 2.5, with the 10 best | 5.9 ms | 3.3 ms |

Two results matter.

**A simple search goes far.** With 100,000 texts, an exact answer takes 4 ms. chromem-go searches in the same way. You need an approximate index such as [HNSW or IVF](../../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb) for many millions of vectors, or for very many questions per second.

**NumPy is three times as fast on one core.** Python isn't doing the work. NumPy calls a library whose inner loop uses **SIMD**: on this processor, one instruction multiplies eight pairs of numbers. The Go compiler doesn't turn our loop into that. You can check it:

```console
$ go build -o /tmp/a08 ./examples/a08... && go tool objdump -s 'main.Dot$' /tmp/a08
  dot.go:8    MULSS 0(DI)(CX*4), X5      (addresses left out)
  dot.go:8    ADDSS X5, X4
```

`MULSS` multiplies **one** pair ("scalar, single"). `Dot4` keeps four separate sums, so an addition doesn't always wait for the one before it. That gains a little.

### The experimental package `simd`

Go 1.27 has a new package [`simd`](https://pkg.go.dev/simd). It's an [experiment](https://go.dev/doc/go1.27): it exists only if you build with `GOEXPERIMENT=simd`, and it can still change.

```go
	var s0, s1, s2, s3 simd.Float32s // each one holds several numbers
	n := s0.Len()                    // 4, 8 or 16: it depends on the processor
	for len(a) >= 4*n && len(b) >= 4*n {
		s0 = simd.LoadFloat32s(a).MulAdd(simd.LoadFloat32s(b), s0) // a*b + s0
		// ...
		a, b = a[4*n:], b[4*n:]
	}
```

For one pair of vectors the time fell from 148 ns to 30 ns. In the whole scan the gain is smaller (16.5 to 7.5 ms), because now the processor also waits for 154 MB from memory.

The first version of this function took 130 ns, hardly better than the simple loop. One line was missing:

```go
	if archsimd.X86.AVX() {
		archsimd.ClearAVXUpperBits() // without this line, every call costs about 100 ns more
	}
```

The narrow instructions that Go uses for ordinary `float32` code share their registers with the wide ones, and they were slowed down by what was left there. The [documentation](https://pkg.go.dev/simd/archsimd#ClearAVXUpperBits) says that a later compiler may do this for you. All results were correct. Only the benchmark showed that something was wrong.

## 4. One model, many callers

For a model on a GPU, 16 texts in one call are much cheaper than 16 calls. But web requests arrive one by one. Somebody must collect them, and such a **batcher** is a natural program for Go. Each request is a job with its own channel for the answer:

```go
type job struct {
	text string
	out  chan answer // has room for one answer, so the batcher never waits for a caller
}
```

One goroutine waits for a first job, and then for more, until the batch is full or the time is up:

```go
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
```

The caller doesn't see any of this. It calls `b.Embed(ctx, text)`, which sends a job and waits for the answer or for the end of `ctx`.

Our fake model needs 20 ms per call, plus 1 ms per text. The batcher takes up to 16 texts and waits up to 200 ms. 32 goroutines ask at the same time:

```text
one by one: 32 calls, 672ms
batched:    2 calls, 72ms
a caller with little time: context deadline exceeded
```

**What just happened:** 32 questions became two batches of 16, and the model worked for 72 ms instead of 672 ms. The last line shows the price. A single caller waits for others who don't come, and this one had only 50 ms. In a real service, `wait` is a few milliseconds.

The caller that gave up is still in the batch. The model does its work for nothing, but nobody blocks: the answer goes into the channel's free place, and the garbage collector removes both.

Check your model server before you write a batcher. Servers for language models such as vLLM do it themselves, and better: with [continuous batching](../../07-gen-ai/04-inference-and-serving/03_serving_systems.ipynb), new requests join while others are running.

## 5. Where Python stays

Go has libraries for numbers and models:

- [Gonum](https://github.com/gonum/gonum): matrices, statistics, optimisation, `float64` in most places.
- [GoMLX](https://github.com/gomlx/gomlx): a machine-learning framework that can use GPUs. Its own README calls it "still only a slice of what a major ML library/framework should provide".
- [onnxruntime_go](https://github.com/yalue/onnxruntime_go): runs finished models in the ONNX format. It needs cgo and a C++ library next to your program.

They have their uses, but a data scientist would miss pandas, plots, notebooks, thousands of finished models, and the Python code that comes with most new research.

| Task | Take | Why |
|---|---|---|
| explore data, draw plots | Python | notebooks, pandas or Polars, Matplotlib |
| train or fine-tune a model | Python | PyTorch and everything built on it |
| serve a large language model | a finished server | years of GPU work are in vLLM and llama.cpp |
| gateway, limits, streaming to many users | Go | many open connections, one binary |
| search in up to some 100,000 vectors | either | a loop or NumPy is enough, without a database |
| command-line tool or MCP server for others | Go | users don't need Python on their machine |

The border between both sides is usually HTTP, as in [lesson 07](07_go_and_python.md). The project [Model gateway](../04-projects/03_model_gateway.md) builds such a program with limits, retries and streaming.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| many vectors in memory | a NumPy array with two dimensions | `Vec<f32>` or `ndarray` | one `[]float32` and `i*dim` |
| dot product with SIMD | NumPy does it | the compiler does it if you keep eight separate sums | only by hand |
| the 10 best | `np.argpartition` | `BinaryHeap` | a sorted slice or a heap |
| use all cores | NumPy does it | `rayon` | goroutines, one range each |
| collect requests | `asyncio.Queue` and `wait_for` | `tokio::sync::mpsc` and `timeout` | a channel and `select` |
| train a model | PyTorch | burn, candle | rarely done |

**The shift from Python.** In Python you avoid loops, because the fast code is in NumPy. In Go a loop is fine and readable, and it's still slower than NumPy for this one kind of work. Don't move arithmetic from NumPy to Go and expect a gain. Move the waiting, the connections and the coordination.

**The shift from Rust.** Rust competes for the arithmetic too ([Rust for data and ML](../../09-rust/03-advanced/09_rust_for_data_and_ml.md)). A plain `.sum()` of `f32` products gives `mulss` there as well (rustc 1.99.1), because a different order of additions can change the last digits. With eight separate sums, rustc uses SIMD, and Go doesn't. Go's part is the network service, where fast builds and simple concurrency count for more than the last factor of two.

## Visualize it

```mermaid
sequenceDiagram
    participant A as request 1
    participant C as request 2
    participant B as batcher
    participant M as model
    A->>B: text 1
    Note over B: first job, the clock starts
    C->>B: text 2
    Note over B: batch full, or time is up
    B->>M: texts 1 and 2
    M-->>B: two vectors
    B-->>A: vector 1
    B-->>C: vector 2
```

**Reading the diagram:** time runs from top to bottom. Both requests seem to have the model for themselves. While the model works, the batcher accepts no new jobs, so later callers wait at the channel. They form the next batch, which fills up at once. The busier the service is, the shorter is the extra wait.

## Common mistakes

- **Vectors that aren't normalised.** Long vectors win, whatever their direction. → Scale them in `Add`.
- **A new model for the questions, old vectors in the index.** The numbers don't fit together, and nobody reports an error. → Store the name of the model with the index, and embed everything again after a change.
- **A shared result list with a mutex.** All goroutines wait for each other. → One list for each, merged at the end.
- **`text[:500]` to cut a text.** That counts bytes and can cut a letter in half. → `[]rune`, exercise 2.
- **`Add` and `Search` at the same time.** That's a data race: `append` may move the block. → An `RWMutex`, or build a new index and exchange it with `atomic.Pointer`.
- **A batcher without a time limit.** The last request of the evening waits until morning. → Always size **and** time.

## Interview corner

**Q1. Why are so many tools around language models written in Go, and the models aren't?**

<details><summary>Answer</summary>

They're different kinds of work. Gateways, schedulers and databases handle many connections that mostly wait, run for months, and are easy to deliver as one binary. Kubernetes is written in Go, so most of its extensions are too. Models need fast matrix arithmetic on GPUs, automatic differentiation and a large research community, and all of that is in Python with C++ below.
</details>

**Q2. How do you find the 10 most similar of 100,000 vectors, and when is that not enough?**

<details><summary>Answer</summary>

Normalise all vectors, calculate the dot product of the query with each one, and keep the 10 best in a small sorted list or a heap. That's O(n·d) and exact, and it takes a few milliseconds for n = 100,000 and d = 384. With many millions of vectors, or thousands of questions per second, the cost of memory traffic is too high. Then you use an approximate index such as HNSW or IVF, accept that some neighbours are missed, and measure the recall.
</details>

**Q3. Why does NumPy beat a Go loop, although Python is slow?**

<details><summary>Answer</summary>

`data @ query` is one Python call. The work happens in a C and assembly library that uses SIMD instructions and several numbers per step. The Go compiler translates the loop into instructions for one number at a time. With assembly, cgo or the experimental package `simd` (Go 1.27), Go can do the same, with more work for the programmer.
</details>

**Q4. What does batching do to latency and throughput?**

<details><summary>Answer</summary>

Throughput goes up, because the fixed cost of a model call is shared. The latency of a single request goes up by the time spent waiting for others, at most the configured limit. Under high load the latency can even go down, because requests no longer queue behind many single calls. Both limits, size and time, are tuned with measurements.
</details>

## Exercises

Open `code/exercises/a08_go_for_data_and_ai/exercises.go`. No exercise needs a model.

### Exercise 1 — length 1 (easy)

`Normalize(v)` returns a new vector with the same direction and length 1. Be careful: the square of `3e30` doesn't fit into a `float32`.

<details><summary>Solution</summary>

```go
	var sum float64
	for _, x := range v {
		sum += float64(x) * float64(x)
	}
	if sum == 0 {
		return nil
	}
	length := math.Sqrt(sum)
```
`float64(x*x)` would be too late: the product is already infinite. A vector of zeros has no direction. Without the check, 0/0 gives `NaN` everywhere, and `NaN` spreads through every later sum.
</details>

### Exercise 2 — pieces of a text (medium)

Embedding models accept texts up to a certain length, so long texts are cut into [chunks](../../07-gen-ai/06-rag/02_chunking_and_embeddings.ipynb). `Chunks("abcdefgh", 4, 1)` gives `abcd`, `defg`, `gh`. The overlap keeps a sentence at the border readable in one of the pieces.

<details><summary>Solution</summary>

```go
	runes := []rune(text)
	var out []string
	for start := 0; ; start += size - overlap {
		end := min(start+size, len(runes))
		out = append(out, string(runes[start:end]))
		if end == len(runes) {
			return out
		}
	}
```
The loop stops when a piece reaches the end. With the more obvious condition `start < len(runes)`, a text that ends exactly with a piece gets one more, which is only the overlap again. If `overlap` were as large as `size`, `start` would never move, so this case is refused at the beginning.
</details>

### Exercise 3 — a quarter of the memory (medium)

A `float32` needs 4 bytes, an `int8` only one. Vector databases use that to keep more vectors in memory. Write `Quantize`, which maps the numbers to -127…127, and `DotInt8`.

<details><summary>Solution</summary>

```go
	for i, x := range v {
		codes[i] = int8(math.Round(float64(x) / largest * 127))
	}
	return codes, float32(largest / 127)
```

```go
	var sum int32
	for i, x := range a {
		sum += int32(x) * int32(b[i]) // convert first, then multiply
	}
	return sum
```
`int32(x * b[i])` compiles and is wrong: the product is calculated as an `int8` and wraps around without a message. 127 × 127 becomes 1. To get the similarity back, multiply the sum by both scales. A common trick is to find 100 candidates with the small codes and to sort those with the exact vectors.
</details>

### Exercise 4 — ask all shards (hard)

A large collection is spread over several machines, the **shards**. `Gather` asks all of them at the same time and merges the answers. If one is too slow, the others must be enough, and the caller learns how many are missing.

<details><summary>Solution</summary>

```go
	answers := make(chan answer, len(shards)) // room for everybody, so a late shard can still send
	for _, shard := range shards {
		go func() {
			found, err := shard(ctx, query, k)
			answers <- answer{found, err}
		}()
	}
```

```go
	missing = len(shards)
wait:
	for range shards {
		select {
		case a := <-answers:
			if a.err == nil {
				missing--
				hits = append(hits, a.hits...)
			}
		case <-ctx.Done():
			break wait
		}
	}
```
After that, sort and cut to `k`. A `WaitGroup` doesn't fit here, because it waits for everybody, also for the shard that ignores `ctx`. A plain `break` would only leave the `select`, hence the label. Each shard must deliver `k` hits and not `k` divided by the number of shards: all the best ones may be in the same place.
</details>

## Recap

- Go is strong around the model: gateways, vector databases, Kubernetes extensions, tools. Training and exploring stay in Python.
- An exact vector search is a loop over one large slice. 100,000 vectors took 4 ms on all cores.
- NumPy is faster at arithmetic, because it uses SIMD. In Go that's possible only by hand; the package `simd` is an experiment in Go 1.27.
- A batcher turns many single requests into few model calls. It needs a limit for the size and one for the time.
- Measure the simple version before you add a database or an index.

## Go deeper

- [Go 1.27 release notes](https://go.dev/doc/go1.27) — the section about the package `simd`.
- [chromem-go](https://github.com/philippgille/chromem-go) — an exact vector search like ours as a real library; readable code.
- [Milvus](https://github.com/milvus-io/milvus) — what a distributed vector database adds to the loop of this lesson.
- [MCP Go SDK](https://github.com/modelcontextprotocol/go-sdk) — a small server for AI tools, with examples.
- [GoMLX](https://github.com/gomlx/gomlx) — if you want to see how far machine learning in Go has come.

**Next:** [04-projects · lesson 01 — CLI tool](../04-projects/01_cli_tool.md).
