# 07 · Generative AI

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

Generative AI from mechanics to the frontier: tokenization, sampling and a tiny GPT; BERT/GPT/MoE/state-space architectures; training, alignment and RL for reasoning; inference optimization; prompting and evaluation; RAG; agents; image generation; multimodal and world models (incl. VL-JEPA); and a dated log of frontier papers (DeepSeek, NCM, …) with links.

**Prerequisites:** [Deep learning](../06-deep-learning/README.md), especially attention and transformers.
**Format:** Notebooks for mechanics (from scratch, CPU-only); markdown for paper digests. Time-sensitive content is dated.

## Curriculum

### 01-llm-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | What is generative AI | Core | notebook | generative vs discriminative; timeline from n-grams → RNN LMs → attention → transformers → GPT-3 → ChatGPT → reasoning models; capabilities and limits | planned |
| 02 | Tokenization | Core | notebook | char/word/subword; BPE from scratch (merge-step visual); WordPiece; Unigram/SentencePiece; byte-level BPE; quirks (numbers, whitespace, multilingual cost) | planned |
| 03 | Embeddings and vector spaces | Core | notebook | token and positional embeddings; similarity; analogies; PCA/t-SNE views; sentence embeddings preview | planned |
| 04 | Language modeling objective | Core | notebook | n-gram LM from scratch; bigram → MLP (makemore-style); next-token loss; perplexity; teacher forcing | planned |
| 05 | Decoding and sampling | Core | notebook | greedy; beam; temperature/top-k/top-p/min-p (distribution plots); repetition penalties; constrained/structured decoding | planned |
| 06 | Scaling laws and emergence | Core | notebook | Kaplan vs Chinchilla (plots); compute-optimal training; data limits; emergence debate; inference-time scaling | planned |

### 02-architectures

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Modern decoder transformer | Core | notebook | residual-stream view; pre-LN; RMSNorm; SwiGLU; parameter-count calculator; a nanoGPT-style tiny GPT trained on CPU | planned |
| 02 | BERT and encoder models | Core | notebook | MLM/NSP; [CLS] heads; RoBERTa/DistilBERT/DeBERTa/ModernBERT; retrieval embeddings; BERT vs GPT | planned |
| 03 | GPT family and decoder only models | Core | notebook | causal mask (visual); GPT-1→4 evolution; chat models; open-weight families (Llama, Qwen, Mistral, DeepSeek, gpt-oss, …) in a dated table | planned |
| 04 | Encoder decoder models | Core | notebook | T5, BART; where encoder-decoder still wins (translation, ASR/Whisper) | planned |
| 05 | Positional encodings and long context | Core | notebook | sinusoidal; learned; RoPE (rotation visual); ALiBi; PI/NTK/YaRN; needle-in-a-haystack; lost-in-the-middle | planned |
| 06 | Attention variants and efficiency | Core | notebook | MHA vs MQA vs GQA vs MLA (KV-cache size plot); sliding window; sparse attention (NSA, DeepSeek Sparse Attention); linear attention; FlashAttention's IO idea | planned |
| 07 | Mixture of experts | Core | notebook | top-k router from scratch (toy MoE); load-balancing losses vs aux-loss-free balancing; fine-grained + shared experts (DeepSeekMoE); capacity; expert parallelism; Switch → Mixtral → DeepSeek-V3 → Qwen3-MoE → gpt-oss | planned |
| 08 | State space models and hybrids | Stretch | notebook | S4 → Mamba → Mamba-2; RWKV; DeltaNet; hybrids (Jamba, Nemotron-H/3, Qwen3-Next, Kimi Linear), dated | planned |

### 03-training-and-alignment

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Pretraining at scale | Core | notebook | data pipelines (crawl, filter, dedupe, mixtures); parallelism (data/tensor/pipeline/expert; ZeRO/FSDP); BF16/FP8; loss spikes; the 6ND compute calculator | planned |
| 02 | Supervised fine tuning | Core | notebook | instruction tuning; chat templates; data quality; forgetting; full fine-tuning vs PEFT | planned |
| 03 | PEFT LoRA QLoRA | Core | notebook | LoRA math (low-rank update visual, parameter savings); LoRA from scratch on a tiny model; QLoRA (NF4); adapters/prefix/prompt tuning; DoRA | planned |
| 04 | RLHF | Core | notebook | preference data; Bradley–Terry reward model; the PPO loop (diagram); KL penalty; reward hacking | planned |
| 05 | Preference optimization | Core | notebook | DPO idea; IPO/KTO/ORPO/SimPO; online vs offline | planned |
| 06 | RL for reasoning | Core | notebook | o1 and R1; GRPO (group-relative advantage visual); RLVR; R1-Zero; DAPO/Dr.GRPO/GSPO; test-time compute; process vs outcome rewards | planned |
| 07 | Distillation and compression | Stretch | notebook | knowledge distillation; reasoning distillation; pruning; small language models | planned |

### 04-inference-and-serving

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Inference fundamentals | Core | notebook | prefill vs decode; KV cache (memory calculator + plot); TTFT/TPOT/throughput; memory-bound vs compute-bound (roofline idea) | planned |
| 02 | Quantization | Core | notebook | FP32/BF16/FP8/INT8/INT4/FP4/MXFP4; quantisation-error visual; GPTQ/AWQ/SmoothQuant; QAT; GGUF/llama.cpp; KV-cache quantisation | planned |
| 03 | Serving systems | Core | notebook | continuous batching (visual); PagedAttention/vLLM; prefix caching; SGLang; TensorRT-LLM; disaggregated prefill/decode | planned |
| 04 | Speculative decoding | Core | notebook | draft-and-verify (visual); acceptance-rate math; Medusa; EAGLE; multi-token prediction | planned |
| 05 | Cost and latency engineering | Core | notebook | routing and cascades; semantic and prompt caching; batch APIs; model-size choice | planned |

### 05-prompting-and-evaluation

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Prompt engineering | Core | notebook | instructions; few-shot; chain-of-thought; self-consistency; decomposition; JSON-schema outputs; prompt-injection awareness | planned |
| 02 | Evaluating LLMs | Core | notebook | benchmark landscape (dated); contamination; LLM-as-judge and its biases; human evaluation; BLEU/ROUGE/BERTScore; building an eval set and harness | planned |
| 03 | Hallucinations safety and guardrails | Core | notebook | causes; mitigations (grounding, citations, abstention, verification); jailbreaks; guardrails; red teaming | planned |

### 06-rag

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Why RAG | Core | notebook | RAG vs fine-tuning vs long context; pipeline diagram | planned |
| 02 | Chunking and embeddings | Core | notebook | chunking strategies (visual); embedding models; cosine similarity; normalisation | planned |
| 03 | Vector search and ANN | Core | notebook | exact vs approximate search; HNSW (graph visual); IVF; product quantisation; vector DB landscape (dated) | planned |
| 04 | Sparse retrieval BM25 | Core | notebook | TF-IDF → BM25 from scratch; when lexical search wins | planned |
| 05 | Hybrid search and fusion | Core | notebook | RRF; score normalisation (DBSF); weighting; evaluation | planned |
| 06 | Reranking and generation | Core | notebook | bi- vs cross-encoders; rerankers; context assembly; citations | planned |
| 07 | RAG evaluation and failure modes | Core | notebook | recall@k/MRR/nDCG; faithfulness and answer relevance; failure taxonomy; debugging | planned |
| 08 | Advanced RAG | Core | notebook | query rewriting; HyDE; multi-query; hierarchical retrieval; GraphRAG; agentic RAG | planned |

### 07-agents

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | What are agents | Core | notebook | the ReAct loop from scratch with a scripted fake LLM (deterministic); agent vs workflow | planned |
| 02 | Tool use and function calling | Core | notebook | tool schemas; tool selection; parallel calls; error handling | planned |
| 03 | Memory planning and reflection | Core | notebook | memory types; plan-and-execute; reflection; context engineering | planned |
| 04 | LangChain building blocks | Stretch | notebook | prompts, models, tools, LCEL | planned |
| 05 | LangGraph orchestration | Stretch | notebook | state graphs; checkpoints; human-in-the-loop | planned |
| 06 | Multi agent systems | Core | notebook | supervisor/hierarchical/debate patterns; failure modes | planned |
| 07 | Protocols MCP and A2A | Core | notebook | MCP servers, tools and resources; A2A; interoperability (dated) | planned |
| 08 | Agent evaluation and safety | Core | notebook | task and trajectory evals; sandboxing; permissions; prompt injection; cost control | planned |

### 08-image-generation

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Generative model families | Core | notebook | autoregressive, VAE, GAN, flows, diffusion, flow matching: comparison table and timeline | planned |
| 02 | Diffusion from scratch | Core | notebook | forward noising (visual); reverse process; DDPM noise-prediction loss; DDIM; a toy 2-D diffusion trained on CPU (denoising-trajectory plot) | planned |
| 03 | Latent diffusion and stable diffusion | Core | notebook | VAE latents; U-Net; CLIP text conditioning via cross-attention; classifier-free guidance (guidance-scale visual); schedulers | planned |
| 04 | Diffusion transformers and flow matching | Core | notebook | DiT; rectified flow / flow matching (straight-path visual); SD3 (MMDiT); FLUX; consistency models and latent consistency models; score-based models (NCSN/SDE) | planned |
| 05 | Autoregressive and unified image generation | Core | notebook | DALL·E 1; Parti; MaskGIT/MUSE; **VAR (next-scale prediction)**, which NCM builds on; native image generation in LLMs; Janus/Transfusion | planned |
| 06 | Control editing and video | Stretch | notebook | ControlNet; IP-Adapter; LoRA/DreamBooth; InstructPix2Pix; video models (Sora, Veo, Wan), dated | planned |

### 09-multimodal-and-world-models

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Vision transformers and CLIP | Core | notebook | ViT patches (visual); CLIP contrastive similarity matrix; zero-shot classification; SigLIP | planned |
| 02 | Vision language models | Core | notebook | LLaVA-style encoder + projector + LLM; Qwen-VL/InternVL; visual instruction tuning; OCR-free documents (DeepSeek-OCR, dated) | planned |
| 03 | JEPA and world models | Core | notebook | predicting in embedding space vs pixel space (visual); I-JEPA → V-JEPA → V-JEPA 2 → **VL-JEPA** (arXiv 2512.10942) → LeJEPA; world models for planning (dated) | planned |
| 04 | Speech and audio | Stretch | notebook | Whisper; TTS; speech-to-speech; audio tokenizers | planned |

### 10-frontier

Dated, append-only log of important papers — start at the [frontier index](10-frontier/README.md) (snapshot 2026-11-10).

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| — | [DeepSeek](10-frontier/deepseek.md) | Core | markdown | DeepSeek's innovations 2024–2026 (MoE, MLA, GRPO, MTP, FP8, R1, sparse attention, OCR, mHC, Engram, V4), dated, with paper links | ready |
| — | Latent and concept level models | Core | markdown | Large Concept Models (Meta), Coconut, CoCoMix, Byte Latent Transformer, HRM, TRM, CALM, **NCM — Next-Concept Modeling** (Hazy Research / Together AI, arXiv Oct 2026), diffusion LLMs (LLaDA, Mercury, Gemini Diffusion) | planned |
| — | Reasoning and test time compute | Core | markdown | o1, R1, s1, RLVR, GRPO variants, process reward models, thinking budgets | planned |
| — | Efficient architectures | Core | markdown | SSM/hybrid/linear/sparse attention, MoE trends, mHC/hyper-connections, "scaling embeddings vs experts" (2026) | planned |
| — | World models and JEPA | Core | markdown | the JEPA lineage + world models (Genie etc.) | planned |
| — | Image and video generation | Core | markdown | milestone digest | planned |
| — | Training and optimizers | Core | markdown | Muon, FP8/FP4 training, data curation | planned |
| — | Agents and tooling | Core | markdown | MCP, computer use, coding agents, agent benchmarks | planned |
| — | Open models timeline | Core | markdown | dated table of major model releases 2023–2026 | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

## Sources and further study

Links are checked online before the track is marked complete.

- [Stanford CS336 — LM from Scratch](https://stanford-cs336.github.io/)
- [Hugging Face LLM course](https://huggingface.co/learn/llm-course)
- [Hugging Face diffusion course](https://huggingface.co/learn/diffusion-course)
- [Raschka — LLMs from Scratch (code)](https://github.com/rasbt/LLMs-from-scratch)
- [Ahead of AI (Raschka) — 2026 papers list](https://magazine.sebastianraschka.com/p/llm-research-papers-2026-part1)
- [Illustrated Transformer (Alammar)](https://jalammar.github.io/illustrated-transformer/)
- [Lilian Weng's blog](https://lilianweng.github.io/)
- [nanoGPT](https://github.com/karpathy/nanoGPT)
- [Attention Is All You Need (arXiv 1706.03762)](https://arxiv.org/abs/1706.03762)
- [Model Context Protocol](https://modelcontextprotocol.io/)
- [LangGraph docs](https://docs.langchain.com/oss/python/langgraph/overview)
- [VL-JEPA (arXiv 2512.10942)](https://arxiv.org/abs/2512.10942)
- [NCM — Next-Concept Modeling (secondary; arXiv ID TBD)](https://explainx.ai/blog/next-concept-modeling-ncm-parallel-text-generation-31x-faster-than-diffusion-hazy-research-2026)
- [DeepSeek GitHub org](https://github.com/deepseek-ai)
