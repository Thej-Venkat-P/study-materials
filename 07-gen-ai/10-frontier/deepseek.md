# DeepSeek — a dated digest of its research, 2024–2026

**07 · Gen AI › Frontier** · as of: 2026-11-10 · last verified: 2026-11-10 (every entry checked against its arXiv abstract) · Index: [frontier log](README.md)

DeepSeek is a Chinese AI lab, funded by the quantitative trading firm High-Flyer, that publishes unusually detailed technical reports with open model weights. Its work has one recurring theme: **doing more with less compute**.
- **Sparse experts:** activate only a small part of the model for each token.
- **Smaller attention memory:** shrink the KV cache.
- **Cheaper training:** lower-precision arithmetic and better parallelism.
- **Reinforcement learning:** teach reasoning with RL instead of large human-written datasets.

Many of these ideas were adopted across the industry, which is why they come up in interviews. Each entry below gives the problem, the idea in plain words, why it matters, the authors' own headline numbers (reported, not independently verified) and links. Newest entries are at the bottom; new ones are appended as they appear.

## Timeline

```mermaid
timeline
    title DeepSeek research milestones
    2024-01 : DeepSeekMoE - fine-grained and shared experts
    2024-02 : DeepSeekMath - introduces GRPO
    2024-05 : DeepSeek-V2 - Multi-head Latent Attention
    2024-12 : DeepSeek-V3 - aux-loss-free balancing, multi-token prediction, FP8
    2025-01 : DeepSeek-R1 - reasoning from reinforcement learning
    2025-02 : Native Sparse Attention : Open Infra Week code releases
    2025-10 : DeepSeek-OCR - text compressed as images
    2025-11 : DeepSeekMath-V2 - self-verifying proofs
    2025-12 : DeepSeek-V3.2 - DeepSeek Sparse Attention : mHC - constrained hyper-connections
    2026-01 : Engram - conditional memory lookup
    2026-04 : DeepSeek-V4 - 1M-token context, CSA plus HCA
    2026-09 : DeepSeek-V4.1-Flash - extreme KV cache compression
```

One thread is worth following on its own — **shrinking the attention memory (KV cache)** that limits context length and serving cost:

```mermaid
flowchart LR
    A["Multi-head attention<br/>full keys and values per head"] --> B["MLA (V2, 2024)<br/>cache one small latent vector"]
    B --> C["DSA (V3.2, 2025)<br/>attend only to selected tokens"]
    C --> D["CSA + HCA (V4, 2026)<br/>compress, then sparsely attend"]
    D --> E["CSA2 + FP4 KV (V4.1-Flash, 2026)<br/>reuse across layers, 4-bit cache"]
```

## Entries

### DeepSeekMoE — finer experts plus always-on shared experts

- **Paper date:** 2024-01 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** in a standard Mixture-of-Experts layer (e.g. GShard), each token is routed to the top-K of N large experts. Experts end up overlapping — each learns a bit of everything — which wastes parameters.
- **Idea, in plain words:** cut each expert into several smaller ones and route each token to more of them. That allows far more combinations, so experts can specialise. Also reserve a few **shared experts** that every token uses, to hold common knowledge, so routed experts don't each need to relearn it.
- **Why it matters:** this layer design became the backbone of DeepSeek-V2, V3 and V4. Fine-grained plus shared experts is now a common pattern in large open MoE models.
- **Reported results:** DeepSeekMoE 16B matches LLaMA2 7B with about 40 % of the computation; a 145B prototype matches DeepSeek 67B with 28.5 % of the computation.
- **Links:** [paper (arXiv 2401.06066)](https://arxiv.org/abs/2401.06066)
- **Related lessons:** Gen AI › Architectures › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb).

### DeepSeekMath — and the birth of GRPO

- **Paper date:** 2024-02 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** open models lagged far behind GPT-4 on competition maths, and PPO-style RL fine-tuning is memory-hungry because it trains a separate value (critic) model.
- **Idea, in plain words:**
  - **Data:** a careful pipeline mined 120B tokens of maths from Common Crawl to continue pre-training a 7B model.
  - **GRPO (Group Relative Policy Optimization):** for each question, sample a *group* of answers, score them, and push the model towards the answers that beat the group's average. The group average replaces the critic, which saves memory.
- **Why it matters:** GRPO became the standard RL algorithm for reasoning models — it powers DeepSeek-R1 and many open replications.
- **Reported results:** 51.7 % on the MATH benchmark for a 7B model without tools (60.9 % with self-consistency over 64 samples).
- **Links:** [paper (arXiv 2402.03300)](https://arxiv.org/abs/2402.03300)
- **Related lessons:** Gen AI › Training and alignment › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb).

### DeepSeek-V2 — Multi-head Latent Attention shrinks the KV cache

- **Paper date:** 2024-05 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** during generation, every past token's keys and values must be kept in GPU memory (the **KV cache**). It grows with context length and number of heads, and it limits batch size, context length and serving cost.
- **Idea, in plain words:** **MLA (Multi-head Latent Attention)** compresses each token's keys and values into one small *latent* vector, and caches only that. The full keys and values are reconstructed from it when needed. It's like storing a zipped file and unzipping on demand, except the compression is learned during training.
- **Why it matters:** a dramatically smaller cache means longer contexts and bigger batches on the same hardware. MLA (with DeepSeekMoE) made DeepSeek's later models cheap to serve, and other teams have since tried converting existing models to MLA.
- **Reported results:** 236B total parameters, 21B active per token, 128K context. Compared with DeepSeek 67B: 42.5 % lower training cost, **93.3 % smaller KV cache**, 5.76× higher maximum generation throughput.
- **Links:** [paper (arXiv 2405.04434)](https://arxiv.org/abs/2405.04434) · [code and weights](https://github.com/deepseek-ai/DeepSeek-V2)
- **Related lessons:** Gen AI › Architectures › [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb); Inference › [Inference fundamentals (KV cache)](../04-inference-and-serving/01_inference_fundamentals.ipynb).

### DeepSeek-V3 — frontier quality at a fraction of the training cost

- **Paper date:** 2024-12 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** match leading closed models while keeping training affordable and stable.
- **Idea, in plain words:** scale up MLA + DeepSeekMoE, with three additions:
  1. **Auxiliary-loss-free load balancing.** Instead of adding a penalty to the loss when experts are unevenly used (which can hurt quality), adjust a per-expert bias that nudges routing towards under-used experts.
  2. **Multi-token prediction (MTP).** Train the model to predict more than one future token, which gives a richer training signal and can later speed up decoding.
  3. **FP8 mixed-precision training** with careful engineering, to cut memory and compute.
- **Why it matters:** it showed a top-tier open model could be trained for a reported compute budget far below what many assumed, and the release (with R1 a month later) shifted industry expectations about training costs.
- **Reported results:** 671B total / 37B active parameters; 14.8T training tokens; **2.788M H800 GPU-hours** for the full training run; no irrecoverable loss spikes or rollbacks.
- **Caveats:** the GPU-hour figure covers the final training run, not prior research, ablations or data work. Comparing it with other labs' total spending is apples to oranges.
- **Links:** [paper (arXiv 2412.19437)](https://arxiv.org/abs/2412.19437) · [code and weights](https://github.com/deepseek-ai/DeepSeek-V3)
- **Related lessons:** Gen AI › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb); [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb); [Speculative decoding](../04-inference-and-serving/04_speculative_decoding.ipynb).

### DeepSeek-R1 — reasoning that emerges from reinforcement learning

- **Paper date:** 2025-01 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** "reasoning models" (OpenAI's o1, Sept 2024) showed that long chains of thought improve maths and coding, but how to train them openly was unclear, and supervised fine-tuning needs expensive human-written reasoning traces.
- **Idea, in plain words:** reward the model only for **verifiably correct final answers** (maths checked against the answer key, code against tests) and train with GRPO.
  - **R1-Zero:** RL straight from the base model, with no supervised fine-tuning first. Long reasoning, self-checking and "re-thinking" behaviours *emerged* on their own.
  - **R1:** adds a small "cold-start" supervised dataset and multiple training stages, fixing R1-Zero's readability problems.
  - **Distilled models:** smaller dense models trained on R1's outputs.
- **Why it matters:** it made reasoning-model training reproducible, with open weights, and launched a wave of RL-with-verifiable-rewards (RLVR) research. "GRPO + verifiable rewards" is now a standard recipe.
- **Reported results:** strong performance on maths, coding-competition and STEM benchmarks. The reasoning patterns transfer to smaller models through distillation.
- **Links:** [paper (arXiv 2501.12948)](https://arxiv.org/abs/2501.12948) · [code and weights](https://github.com/deepseek-ai/DeepSeek-R1)
- **Related lessons:** Gen AI › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); [Distillation and compression](../03-training-and-alignment/07_distillation_and_compression.ipynb).

### Native Sparse Attention (NSA) — sparse attention you can train from the start

- **Paper date:** 2025-02 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** full attention costs grow with the square of the sequence length. Many sparse-attention methods only speed up inference, or are hard to run fast on GPUs.
- **Idea, in plain words:** each query looks at the context hierarchically. It sees a **coarse compressed summary** of everything, **selects** the few blocks that look most relevant and attends to them in full detail, and also keeps nearby tokens. The design matches how GPUs move memory, and the whole thing is trained end to end, not bolted on afterwards.
- **Why it matters:** it established that trainable, hardware-aligned sparse attention can match full attention, and it paved the way for DeepSeek Sparse Attention in V3.2.
- **Reported results:** matches or beats full attention on general, long-context and reasoning benchmarks. Substantial speed-ups on 64K-token sequences for decoding, forward and backward passes.
- **Links:** [paper (arXiv 2502.11089)](https://arxiv.org/abs/2502.11089)
- **Related lessons:** Gen AI › [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb).

### Open Infra Week — the training and serving plumbing, open-sourced

- **Date:** 2025-02 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **What:** over one week DeepSeek released the infrastructure behind V3 and R1:
  - **FlashMLA:** fast MLA decoding kernels.
  - **DeepEP:** expert-parallel communication.
  - **DeepGEMM:** FP8 matrix multiplication.
  - **DualPipe and EPLB:** pipeline parallelism and expert load balancing.
  - **3FS:** a distributed file system for AI workloads.
- **Why it matters:** rare, production-grade open code for the hardest parts of large-scale MoE training and serving. It's useful reading for anyone moving into LLM infrastructure.
- **Links:** [index repository](https://github.com/deepseek-ai/open-infra-index)
- **Related lessons:** Gen AI › [Inference and serving](../04-inference-and-serving/01_inference_fundamentals.ipynb).

### DeepSeek-OCR — compressing long text into images

- **Paper date:** 2025-10 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** long text contexts are expensive in tokens. Is a page *image* a cheaper way to carry the same information into a model?
- **Idea, in plain words:** render text as an image, encode it with a vision encoder built to produce few **vision tokens**, and train a small MoE decoder to read the text back out. If 100 vision tokens can stand in for 1,000 text tokens, contexts get 10× cheaper.
- **Why it matters:** it's an unusual idea for long-context memory — old context could be kept as progressively blurrier images, a kind of built-in forgetting. It is also a strong practical document-OCR system.
- **Reported results:** about **97 % decoding precision at under 10× compression**, about 60 % at 20×. On OmniDocBench it beats GOT-OCR2.0 with 100 vision tokens, and MinerU2.0 with under 800. It produces 200k+ pages of training data per day on one A100-40G.
- **Caveats:** this is OCR fidelity, not proof that a language model *reasons* as well over image-compressed context.
- **Links:** [paper (arXiv 2510.18234)](https://arxiv.org/abs/2510.18234) · [code and weights](https://github.com/deepseek-ai/DeepSeek-OCR)
- **Related lessons:** Gen AI › [Vision-language models](../09-multimodal-and-world-models/02_vision_language_models.ipynb).

### DeepSeekMath-V2 — proofs that check themselves

- **Paper date:** 2025-11 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** rewarding only correct final answers doesn't guarantee correct reasoning, and theorem proving has no single numeric answer to check.
- **Idea, in plain words:**
  - Train an LLM **verifier** that grades whole proofs.
  - Use it as the reward model for a proof **generator**, which is encouraged to find and fix problems in its own proofs before answering.
  - Spend extra compute on verification to label new hard proofs, so the verifier keeps up as the generator improves.
- **Why it matters:** it moves reasoning RL from "is the final number right?" towards "is every step right?" — needed for theorem proving and for open problems without answer keys.
- **Reported results:** gold-level scores on IMO 2025 and CMO 2024, and 118/120 on Putnam 2024 with scaled test-time compute.
- **Links:** [paper (arXiv 2511.22570)](https://arxiv.org/abs/2511.22570)
- **Related lessons:** Gen AI › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb).

### DeepSeek-V3.2 — sparse attention in production, plus scaled RL

- **Paper date:** 2025-12 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** long-context agent workloads make attention cost the bottleneck, while reasoning and tool use need much more post-training.
- **Idea, in plain words:**
  - **DeepSeek Sparse Attention (DSA)** cuts attention cost by attending to a selected subset of tokens.
  - A larger, more robust **RL post-training** stage.
  - A **pipeline that synthesises agentic tasks** at scale to train tool use.
- **Why it matters:** NSA-style ideas moved into a flagship model and its API pricing. The high-compute variant shows how much reasoning performance comes from post-training compute.
- **Reported results:** comparable to GPT-5 overall. The high-compute **V3.2-Speciale** surpasses GPT-5, is on par with Gemini-3.0-Pro in reasoning, and reaches gold-medal level at IMO 2025 and IOI 2025.
- **Links:** [paper (arXiv 2512.02556)](https://arxiv.org/abs/2512.02556)
- **Related lessons:** Gen AI › [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb); [Agents](../07-agents/01_what_are_agents.ipynb).

### mHC — making hyper-connections stable

- **Paper date:** 2025-12 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** *hyper-connections* widen the residual stream into several parallel streams and learn how to mix them. This improves quality, but it breaks the "identity mapping" that makes residual networks stable, causing training instability at scale and extra memory traffic.
- **Idea, in plain words:** keep the extra streams, but **constrain the mixing matrices** to a mathematically well-behaved set (a manifold). The network can still route information richly, yet behaves like a plain residual connection where stability needs it. This is backed by low-level engineering so it stays efficient.
- **Why it matters:** it's a change to the most basic wiring of the transformer — the residual connection — and it ships in DeepSeek-V4.
- **Reported results:** effective for training at scale, with performance gains and better scalability than unconstrained hyper-connections.
- **Links:** [paper (arXiv 2512.24880)](https://arxiv.org/abs/2512.24880)
- **Related lessons:** Gen AI › [Modern decoder transformer](../02-architectures/01_modern_decoder_transformer.ipynb); Deep learning › [Training dynamics](../../06-deep-learning/06_training_dynamics.ipynb).

### Engram — conditional memory as a new axis of sparsity

- **Paper date:** 2026-01 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** MoE makes *computation* sparse, but transformers have no cheap built-in way to *look up* knowledge. They spend layers of computation reconstructing facts and common phrases.
- **Idea, in plain words:** add **Engram**, a huge table of learned embeddings for short token sequences (N-grams), looked up in constant time — like a phrase dictionary the model can consult instead of recomputing. Then decide how to split a parameter budget between MoE experts (computation) and Engram (memory). The authors find a U-shaped scaling curve with a sweet spot.
- **Why it matters:** "memory vs computation" becomes a design dimension of its own. The lookups are deterministic, so tables can live in cheaper host memory and be prefetched.
- **Reported results:** a 27B-parameter Engram model beats an MoE baseline with equal parameters and equal FLOPs:
  - knowledge: MMLU +3.4;
  - general reasoning: BBH +5.0;
  - code and maths: HumanEval +3.0, MATH +2.4;
  - long-context retrieval: Multi-Query NIAH 84.2 → 97.0.
- **Caveats:** not listed among the DeepSeek-V4 components (the V4 abstract names CSA/HCA, mHC and Muon). Treat it as a research line, not a shipped feature.
- **Links:** [paper (arXiv 2601.07372)](https://arxiv.org/abs/2601.07372) · [code](https://github.com/deepseek-ai/Engram)
- **Related lessons:** Gen AI › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb); [Efficient architectures digest](efficient_architectures.md).

### DeepSeek-V4 — million-token context made routine

- **Date:** 2026-04 (preview release; announced 2026-04-24, arXiv 2026-04-26) · **Added:** 2026-11-10 · **Last verified:** 2026-12-11
- **Problem:** long-horizon agents need very long contexts, and at a million tokens both attention compute and KV-cache memory explode.
- **Idea, in plain words:**
  - A **hybrid attention** design combining **Compressed Sparse Attention (CSA)** and **Heavily Compressed Attention (HCA)**: compress the past, then attend sparsely or over a much smaller compressed stream.
  - **mHC** for the residual connections.
  - The **Muon** optimizer, for faster and more stable training.
- **Why it matters:** it puts the KV-cache thread (MLA → DSA → CSA/HCA) into a flagship model and makes 1M-token contexts a default rather than a stunt.
- **Reported results:**
  - **V4-Pro:** 1.6T parameters (49B active). **V4-Flash:** 284B (13B active). Both support 1M tokens and were pre-trained on 32T+ tokens.
  - At 1M tokens, V4-Pro needs **27 % of the single-token inference FLOPs and 10 % of the KV cache** of DeepSeek-V3.2.
- **Caveats:** a "preview" release. Several pre-launch articles in early 2026 described different specs — rely on the technical report.
- **Links:** [paper (arXiv 2606.19348)](https://arxiv.org/abs/2606.19348) · [weights](https://huggingface.co/collections/deepseek-ai/deepseek-v4)
- **Related lessons:** Gen AI › [Positional encodings and long context](../02-architectures/05_positional_encodings_and_long_context.ipynb); [Inference fundamentals](../04-inference-and-serving/01_inference_fundamentals.ipynb).

### DeepSeek-V4.1-Flash — KV cache down to under a kilobyte per token

- **Paper date:** 2026-09 · **Added:** 2026-11-10 · **Last verified:** 2026-11-10
- **Problem:** agent workloads are input-heavy. Prefill compute and huge KV caches — straining GPU memory, SSDs and bandwidth — are now the main cost of serving.
- **Idea, in plain words:**
  - A multimodal MoE with a **Causal Encoder-Decoder** layout: fewer parameters run while reading the prompt (prefill) than while generating.
  - **CSA2 with cross-layer KV reuse**: layers share cached keys and values.
  - A **4-bit (FP4) KV cache**.
  - "SWA Bounded Replay", which bounds the cache that must persist on SSD or in host memory.
- **Why it matters:** serving cost is now dominated by memory, not arithmetic, and this pushes cache compression further than any prior DeepSeek model.
- **Reported results:**
  - 552B backbone parameters; 16B active when decoding, 8B during prefill; contexts up to 1M tokens.
  - Global KV cache of **890 bytes per token**, about ¼ of V4-Flash's. Persistent cache about ⅛ of V4-Flash's.
  - Pre-trained on 45T multimodal tokens.
- **Links:** [paper (arXiv 2609.19969)](https://arxiv.org/abs/2609.19969) · [weights](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash)
- **Related lessons:** Gen AI › [Quantization](../04-inference-and-serving/02_quantization.ipynb); [Serving systems](../04-inference-and-serving/03_serving_systems.ipynb).

## How to keep this digest current

1. Search arXiv for new papers by `au:"DeepSeek-AI"`, and check [DeepSeek's GitHub](https://github.com/deepseek-ai) and [Hugging Face](https://huggingface.co/deepseek-ai).
2. Append a new entry at the bottom using the [entry template](../../tools/templates/frontier_entry.md), quoting numbers only from the paper or official model card.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`. The link checker confirms every arXiv ID matches its title.
