# Efficient architectures — a dated digest of SSMs, linear and sparse attention, hybrids and MoE, 2023–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every entry checked against its arXiv abstract, model card or official report) · Index: [frontier log](README.md)

A standard transformer has two cost problems:
- **Attention cost:** every token attends to every earlier token, so compute grows with the *square* of the context length.
- **KV-cache memory:** the cache of past keys and values grows *linearly* with the context, and limits long contexts and batch sizes.

A dense model has a third: every parameter works on every token.

This digest tracks the main answers:
- **Recurrent layers with a fixed-size state:** state-space models (Mamba), RWKV, and linear attention with the delta rule (Gated DeltaNet).
- **Hybrids:** mostly recurrent layers plus a few full-attention layers. This became the mainstream design for efficient long-context models in 2025–2026.
- **Sparse attention:** look at only the tokens that matter.
- **Mixture of experts (MoE):** activate a small fraction of the parameters per token. Its 2026 challenger is *embedding* sparsity.
- **Residual wiring:** hyper-connections.

Each entry gives the problem, the idea in plain words, why it matters, the authors' own numbers (reported, not independently verified) and links. Oldest entries come first. The lessons [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb), [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb) and [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb) build these mechanisms from scratch.

## Timeline

```mermaid
timeline
    title Efficient architecture milestones
    2023-05 : RWKV - an RNN that trains like a transformer
    2023-12 : Mamba - selective state spaces
    2024-03 : Jamba - hybrid Transformer-Mamba MoE
    2024-04 : RULER - claimed versus effective context length
    2024-05 : Mamba-2 - state space duality
    2024-08 : Auxiliary-loss-free MoE load balancing
    2024-09 : Hyper-connections
    2024-12 : Gated DeltaNet
    2025-02 : Native Sparse Attention
    2025-04 : Nemotron-H - hybrid Mamba-Transformer
    2025-06 : MiniMax-M1 - lightning attention hybrid
    2025-09 : Qwen3-Next - Gated DeltaNet hybrid with 512 experts
    2025-10 : Kimi Linear : MiniMax-M2 goes back to full attention
    2025-12 : DeepSeek Sparse Attention : mHC : Nemotron 3 Nano
    2026-01 : Scaling embeddings instead of experts
    2026-02 : Qwen3.5 - the hybrid at 397B
    2026-06 : Nemotron 3 Ultra - 550B hybrid
```

Two routes away from full attention, and where they meet:

```mermaid
flowchart LR
    A["Full softmax attention<br/>compute grows with n squared"] --> B["Fixed-size recurrent state<br/>Mamba, RWKV, linear attention"]
    B --> C["Smarter state updates<br/>gating and the delta rule"]
    C --> D["Hybrids<br/>3 linear layers per full-attention layer"]
    A --> E["Sparse attention<br/>NSA, DSA"]
    E --> F["Compressed plus sparse<br/>DeepSeek-V4"]
    D --> G["Long-context models of 2025-2026"]
    F --> G
```

## Entries

### RWKV — an RNN that trains in parallel like a transformer

- **Paper date:** 2023-05 (RWKV-7 "Goose": 2025-03) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** the RWKV open-source community, led by Bo Peng, with many institutions
- **Problem:** recurrent networks (RNNs) are cheap at inference (a fixed-size state per token) but slow to train, because each step waits for the previous one. Transformers train in parallel but get expensive on long sequences.
- **Idea, in plain words:** **RWKV** ("Receptance Weighted Key Value") uses a form of linear attention with time decay. It can be computed in parallel across the sequence during training, like a transformer, and as a step-by-step RNN with constant memory during inference. **RWKV-7** replaces the simple decay with a generalised **delta rule**: the state is *corrected* towards new information instead of just accumulating it (see the Gated DeltaNet entry).
- **Why it matters:** it was the first large-scale demonstration that an RNN could compete with transformers at the same size.
- **Reported results (authors' claims):** RWKV scaled to 14B parameters, which the authors call the largest dense RNN trained at the time, and performs on par with similarly sized transformers. RWKV-7 (2.9B) reports a new state of the art for 3B models on multilingual tasks while trained on far fewer tokens. The authors also show it can track state and recognise all regular languages, which standard transformers cannot under common complexity assumptions.
- **Caveats:** no frontier-scale pure-RWKV model exists. Pure recurrent models still trail attention on exact recall from long contexts.
- **Links:** [RWKV: Reinventing RNNs for the Transformer Era (arXiv 2305.13048)](https://arxiv.org/abs/2305.13048) · [RWKV-7 "Goose" with Expressive Dynamic State Evolution (arXiv 2503.14456)](https://arxiv.org/abs/2503.14456)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb).

### Mamba — selective state spaces

- **Paper date:** 2023-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Carnegie Mellon University and Princeton University (Gu and Dao)
- **Problem:** earlier state-space models (SSMs) such as S4 process every token with the same fixed dynamics. They cannot decide, based on content, what to remember and what to ignore, and they lagged transformers on language.
- **Idea, in plain words:** make the SSM's parameters **functions of the input** ("selective"). Each token can then decide how strongly to write into the running state and how much of the old state to forget, a bit like a reader choosing what to underline. This breaks the fast convolution trick of earlier SSMs, so the authors wrote a hardware-aware **parallel scan** that keeps the state in fast GPU memory.
- **Why it matters:** the first attention-free model to match transformers on language at small-to-medium scale. Mamba layers are now inside most hybrid models (Jamba, Nemotron-H, Nemotron 3).
- **Reported results (authors' claims):** 5× higher inference throughput than transformers and linear scaling in sequence length. Mamba-3B outperforms transformers of the same size and matches transformers twice its size, in pretraining and downstream evaluation.
- **Caveats:** a fixed-size state must compress the whole past, so exact copying and retrieval from long contexts are weaker than with attention. This is why production models mix in some attention layers.
- **Links:** [Mamba: Linear-Time Sequence Modeling with Selective State Spaces (arXiv 2312.00752)](https://arxiv.org/abs/2312.00752)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb) (implements the selective scan).

### Jamba — the first large hybrid Transformer-Mamba MoE

- **Paper date:** 2024-03 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** AI21 Labs
- **Problem:** pure Mamba is efficient but weaker at in-context retrieval; pure attention is strong but memory-hungry at long context. Can you have both?
- **Idea, in plain words:** interleave blocks of transformer and Mamba layers, with **one attention layer for every seven Mamba layers**, and add MoE to some layers for capacity. The few attention layers handle precise lookups; the Mamba layers carry most of the sequence cheaply.
- **Why it matters:** it set the template that most efficient long-context models of 2025–2026 follow: *mostly* linear-time layers, a *few* attention layers, and MoE.
- **Reported results (authors' claims):** 52B total parameters with 12B active. It fits in a single 80 GB GPU, gives high throughput and a small memory footprint compared with vanilla transformers, and reports strong results up to 256K tokens of context.
- **Caveats:** quality comparisons are against 2024 open models. The best ratio of attention to Mamba layers is still an empirical choice.
- **Links:** [Jamba: A Hybrid Transformer-Mamba Language Model (arXiv 2403.19887)](https://arxiv.org/abs/2403.19887)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb); [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb).

### RULER — how long is a context window really?

- **Paper date:** 2024-04 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** NVIDIA (Hsieh et al.)
- **Problem:** models advertised huge context windows and scored nearly 100 % on the needle-in-a-haystack test (find one planted fact in a long text). That test only checks simple retrieval.
- **Idea, in plain words:** a synthetic benchmark with adjustable length and difficulty. It covers many needles and distractors, **multi-hop tracing** (follow a chain of variable assignments) and **aggregation** (count the most frequent words). The **effective** context length is the longest length at which a model still performs satisfactorily.
- **Why it matters:** "supports 1M tokens" and "works well at 1M tokens" are different claims. Every efficient-architecture paper above should be read with this in mind, and long-context reports now routinely include RULER-style tests.
- **Reported results (authors' claims):** of 17 long-context models, almost all drop sharply as length grows despite near-perfect needle scores. All claim 32K tokens or more, yet only half perform satisfactorily at 32K.
- **Caveats:** synthetic tasks don't capture real document understanding. The 2024 numbers are outdated for current models; the method is what lasts.
- **Links:** [RULER: What's the Real Context Size of Your Long-Context Language Models? (arXiv 2404.06654)](https://arxiv.org/abs/2404.06654)
- **Related lessons:** Gen AI › Architectures › [Positional encodings and long context](../02-architectures/05_positional_encodings_and_long_context.ipynb) (needle-in-a-haystack and lost-in-the-middle).

### Mamba-2 — state space duality

- **Paper date:** 2024-05 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Princeton University and Carnegie Mellon University (Dao and Gu)
- **Problem:** Mamba's scan does not use GPU tensor cores (the fast matrix-multiply units) well, and SSMs and attention looked like unrelated families.
- **Idea, in plain words:** show that a restricted selective SSM is **mathematically the same** as a form of linear attention with a decaying causal mask ("state space duality"). The same layer can then be computed as a recurrence, or in chunks with matrix multiplications, whichever is faster.
- **Why it matters:** it unified SSMs and linear attention into one design space, so ideas move freely between them. Mamba-2 layers are the ones used in NVIDIA's Nemotron hybrids.
- **Reported results (authors' claims):** the core layer is 2–8× faster than Mamba's selective SSM, while staying competitive with transformers on language modelling.
- **Caveats:** the restriction (a scalar decay per head) trades some expressiveness for speed.
- **Links:** [Transformers are SSMs: Generalized Models and Efficient Algorithms Through Structured State Space Duality (arXiv 2405.21060)](https://arxiv.org/abs/2405.21060)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb); [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb) (linear attention).

### MoE trends — fine-grained experts, shared experts, bias-based balancing, ever-higher sparsity

- **Date:** 2024-08 (auxiliary-loss-free balancing paper); trend 2021 → 2026 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** DeepSeek (DeepSeekMoE, loss-free balancing), adopted by Moonshot AI, Alibaba Qwen, OpenAI and others
- **Problem:** MoE routers collapse onto a few favourite experts. The usual fix, an auxiliary **load-balancing loss**, adds gradients that fight the language-modelling objective and hurt quality.
- **Idea, in plain words:** four shifts.
  1. **Fine-grained experts:** many small experts instead of a few big ones.
  2. **Shared experts:** one or more experts every token uses ([DeepSeekMoE](deepseek.md#deepseekmoe--finer-experts-plus-always-on-shared-experts)).
  3. **Auxiliary-loss-free balancing:** add a per-expert **bias** to the routing scores *before* the top-k choice, raise it for under-used experts and lower it for over-used ones. Balance is restored without touching the gradients. DeepSeek-V3 uses this.
  4. **Higher sparsity:** the active fraction keeps falling.

  | Model (date) | Experts per MoE layer | Active per token | Total / active parameters |
  |---|---|---|---|
  | Mixtral 8x7B (2024-01) | 8 | 2 | 47B / 13B |
  | DeepSeek-V3 (2024-12) | 256 routed + 1 shared | 8 + 1 shared | 671B / 37B |
  | Kimi K2 (2025-07) | 384 routed + 1 shared | 8 + 1 shared | 1T / 32B |
  | gpt-oss-120b (2025-08) | 128 | 4 | 117B / 5.1B |
  | Qwen3-Next-80B-A3B (2025-09) | 512 routed + 1 shared | 10 + 1 shared | 80B / 3B |
  | Qwen3.5-397B-A17B (2026-02) | 512 routed + 1 shared | 10 + 1 shared | 397B / 17B |

- **Why it matters:** the active fraction fell from about 28 % (Mixtral) to about 3–4 % (Kimi K2, Qwen3-Next). Frontier capacity now costs far less compute per token, but memory and communication become the bottleneck. NVIDIA's **LatentMoE** (Nemotron 3 Super and Ultra) attacks that by routing in a smaller latent space.
- **Reported results (authors' claims):** for loss-free balancing, better performance *and* better load balance than auxiliary-loss balancing, on MoE models up to 3B parameters trained on up to 200B tokens.
- **Caveats:** the table lists published configurations; exact counting conventions (embeddings, shared experts) differ between reports. The loss-free balancing paper's own experiments are small; the large-scale evidence is DeepSeek-V3.
- **Links:** [Auxiliary-Loss-Free Load Balancing Strategy for Mixture-of-Experts (arXiv 2408.15664)](https://arxiv.org/abs/2408.15664) · [Mixtral of Experts (arXiv 2401.04088)](https://arxiv.org/abs/2401.04088) · [Kimi K2: Open Agentic Intelligence (arXiv 2507.20534)](https://arxiv.org/abs/2507.20534) · [gpt-oss-120b & gpt-oss-20b Model Card (arXiv 2508.10925)](https://arxiv.org/abs/2508.10925) · [Qwen3.5-397B-A17B model card](https://huggingface.co/Qwen/Qwen3.5-397B-A17B)
- **Related lessons:** Gen AI › Architectures › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb) (simulates both balancing methods).

### Hyper-connections → mHC — widening the residual stream

- **Paper date:** 2024-09 (mHC: 2025-12) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** ByteDance Seed (hyper-connections); DeepSeek (mHC)
- **Problem:** the residual connection, `x + f(x)`, has hardly changed since 2015. Its variants (pre-norm, post-norm) trade vanishing gradients against **representation collapse**, where deep layers become too similar.
- **Idea, in plain words:** keep **several parallel residual streams** instead of one, and *learn* how much each layer reads from and writes to each stream. The network can, in effect, adjust connection strengths between depths and rearrange its layers. DeepSeek's **mHC** later constrains the mixing matrices to a well-behaved set so training stays stable at scale (details in the [DeepSeek digest](deepseek.md#mhc--making-hyper-connections-stable)).
- **Why it matters:** a change to the most basic wiring of the transformer that shipped in a frontier model (DeepSeek-V4).
- **Reported results (authors' claims):** significant improvements over residual connections when pre-training dense and MoE language models, with similar gains on vision tasks.
- **Caveats:** unconstrained hyper-connections can be unstable at scale and add memory traffic, which is exactly what mHC addresses. Few labs outside ByteDance and DeepSeek have published results with them yet.
- **Links:** [Hyper-Connections (arXiv 2409.19606)](https://arxiv.org/abs/2409.19606)
- **Related lessons:** Gen AI › Architectures › [Modern decoder transformer](../02-architectures/01_modern_decoder_transformer.ipynb) (the residual-stream view).

### DeltaNet → Gated DeltaNet — linear attention that can overwrite

- **Paper date:** 2024-06 and 2024-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** MIT and collaborators (Yang et al., parallel DeltaNet); NVIDIA and MIT (Yang, Kautz, Hatamizadeh, Gated DeltaNet)
- **Problem:** plain linear attention keeps *adding* key-value pairs into a fixed-size memory matrix. It never removes anything, so old entries interfere and recall degrades.
- **Idea, in plain words:**
  - **Delta rule:** before writing a new value for a key, read what the memory currently returns for that key and write only the *difference*, like correcting a wrong entry in a notebook instead of scribbling on top of it. The 2024-06 paper made this trainable in parallel on GPUs.
  - **Gating:** a learned forget gate (as in Mamba-2) can also *erase* memory quickly when the context changes.
  - **Gated DeltaNet** combines the two: gating for fast erasure, the delta rule for targeted updates.
- **Why it matters:** Gated DeltaNet is the linear layer inside Qwen3-Next and Qwen3.5, and Kimi Linear's KDA extends it. It is the most-shipped linear-attention design of 2025–2026.
- **Reported results (authors' claims):** a 1.3B DeltaNet trained on 100B tokens beats Mamba and GLA on perplexity and zero-shot tasks, and DeltaNet hybrids beat strong transformer baselines. Gated DeltaNet consistently surpasses Mamba-2 and DeltaNet on language modelling, in-context retrieval, length extrapolation and long-context understanding.
- **Caveats:** results are at research scale (around 1–2B parameters); the large-scale evidence comes from the hybrids below.
- **Links:** [Parallelizing Linear Transformers with the Delta Rule over Sequence Length (arXiv 2406.06484)](https://arxiv.org/abs/2406.06484) · [Gated Delta Networks: Improving Mamba2 with Delta Rule (arXiv 2412.06464)](https://arxiv.org/abs/2412.06464)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb) (implements the delta rule and its recall test).

### NSA → DSA — trainable sparse attention (pointer)

- **Paper date:** 2025-02 (NSA) and 2025-12 (DSA in DeepSeek-V3.2) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** DeepSeek and academic collaborators
- **Problem and idea, in brief:** instead of replacing attention with a recurrence, keep softmax attention but let each query attend only to a **selected** subset of tokens. NSA combines a compressed summary, top-block selection and a local window, and is trained end to end. DeepSeek Sparse Attention (DSA) put the idea into a production model, and DeepSeek-V4 combines compression with sparsity to make 1M-token contexts routine.
- **Why it matters:** sparse attention keeps exact access to any past token, which linear layers lose. It is the main alternative to hybrids for long context.
- **Details and numbers:** in the DeepSeek digest: [NSA](deepseek.md#native-sparse-attention-nsa--sparse-attention-you-can-train-from-the-start), [V3.2 and DSA](deepseek.md#deepseek-v32--sparse-attention-in-production-plus-scaled-rl), [V4](deepseek.md#deepseek-v4--million-token-context-made-routine).
- **Links:** [Native Sparse Attention: Hardware-Aligned and Natively Trainable Sparse Attention (arXiv 2502.11089)](https://arxiv.org/abs/2502.11089)
- **Related lessons:** Gen AI › Architectures › [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb) (toy sparse selection experiment).

### Nemotron-H → Nemotron 3 — hybrids go to production at NVIDIA

- **Paper date:** 2025-04 (Nemotron-H); 2025-12 (Nemotron 3 Nano); 2026-04 (Super); 2026-06 (Ultra) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** NVIDIA
- **Problem:** reasoning models generate long outputs, so the per-token cost of generation, dominated by attention and the KV cache, now matters more than ever.
- **Idea, in plain words:** replace **most** self-attention layers with Mamba-2 layers, which need constant compute and memory per generated token, and keep a few attention layers for precise retrieval. The Nemotron 3 family adds MoE, **LatentMoE** (route experts in a smaller latent space to cut communication), multi-token prediction layers for speculative decoding, and **NVFP4** pre-training for Super and Ultra (see the training digest).
- **Why it matters:** an open, fully documented line of hybrid models from 8B to 550B parameters, with weights, data and recipes. It shows hybrids are a production choice, not a research curiosity.
- **Reported results (NVIDIA's claims):**
  - Nemotron-H (8B, 56B) is on par with or better than similar-size Qwen-2.5 and Llama-3.1 models while up to 3× faster at inference.
  - Nemotron 3 Nano (30B total, 3B active, 25T tokens) reports up to 3.3× the throughput of similar-size open models such as GPT-OSS-20B.
  - Nemotron 3 Super (120B total, 12B active) reports up to 2.2× and 7.5× the throughput of GPT-OSS-120B and Qwen3.5-122B at comparable accuracy.
  - Nemotron 3 Ultra (report dated 2026-06-09; 550B total, 55B active) reports up to about 6× the throughput of comparable open models.
  - All three support contexts up to 1M tokens.
- **Caveats:** throughput comparisons depend heavily on the serving setup (input and output lengths, batch size, hardware). They are NVIDIA's own measurements on NVIDIA hardware.
- **Links:** [Nemotron-H: A Family of Accurate and Efficient Hybrid Mamba-Transformer Models (arXiv 2504.03624)](https://arxiv.org/abs/2504.03624) · [Nemotron 3 Nano: Open, Efficient Mixture-of-Experts Hybrid Mamba-Transformer Model for Agentic Reasoning (arXiv 2512.20848)](https://arxiv.org/abs/2512.20848) · [Nemotron 3 Super: Open, Efficient Mixture-of-Experts Hybrid Mamba-Transformer Model for Agentic Reasoning (arXiv 2604.12374)](https://arxiv.org/abs/2604.12374) · [Nemotron 3 Ultra technical report (NVIDIA, PDF)](https://research.nvidia.com/labs/nemotron/files/NVIDIA-Nemotron-3-Ultra-Technical-Report.pdf)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb); Inference › [Speculative decoding](../04-inference-and-serving/04_speculative_decoding.ipynb).

### MiniMax-M1 and M2 — a lightning-attention hybrid, then a step back

- **Paper date:** 2025-06 (M1); 2025-10 (M2 release, explained in a later official post) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** MiniMax
- **Problem:** long reasoning traces and RL training on million-token contexts are prohibitively expensive with full attention.
- **Idea, in plain words:** M1 is a hybrid MoE in which most layers use **lightning attention** (an I/O-efficient linear attention) with periodic softmax-attention layers. It also introduces **CISPO**, an RL algorithm that clips importance-sampling weights instead of token updates.
- **Why it matters:** it was the first open-weight, large-scale hybrid-attention *reasoning* model. Its successor tells the other half of the story: for **M2**, MiniMax went back to **full attention**. Their pretraining lead explained why in an official post: at industrial scale, efficient attention was not yet clearly ahead; linear-attention infrastructure is less mature and often memory-bound; and linear attention is more sensitive to numerical precision.
- **Reported results (authors' claims):** M1 has 456B total and 45.9B active parameters with a native 1M-token context, 8× DeepSeek-R1's. Full RL training ran on 512 H800 GPUs for three weeks at a rental cost of about $534,700.
- **Caveats:** M2's decision is one lab's engineering judgement at one moment, not a proof that hybrids fail. Qwen, NVIDIA and Moonshot shipped hybrids in the same period.
- **Links:** [MiniMax-M1: Scaling Test-Time Compute Efficiently with Lightning Attention (arXiv 2506.13585)](https://arxiv.org/abs/2506.13585) · [Why Did M2 End Up as a Full Attention Model? (MiniMax)](https://www.minimax.io/news/why-did-m2-end-up-as-a-full-attention-model)
- **Related lessons:** Gen AI › Architectures › [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb); Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb).

### Qwen3-Next → Qwen3.5 — Gated DeltaNet plus gated attention, at scale

- **Model date:** 2025-09 (Qwen3-Next); 2026-02 (Qwen3.5) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Qwen Team, Alibaba
- **Problem:** make a flagship open model family cheap to train and fast at long context without losing quality.
- **Idea, in plain words:** three ingredients.
  - **Hybrid layout:** repeating blocks of **three Gated DeltaNet layers followed by one gated-attention layer**, each followed by an MoE layer.
  - **Very sparse MoE:** 512 experts, 10 routed plus 1 shared per token.
  - **Multi-token prediction:** for faster decoding.

  The attention layers use **gated attention**: a head-specific sigmoid gate on the attention output. The Qwen team's own study found that this gate improves quality and training stability and removes the "attention sink", where many heads dump attention on the first token.
- **Why it matters:** the clearest sign that hybrids went mainstream. Qwen3.5, a flagship open family, uses the same 3:1 layout from small dense models up to 397B parameters.
- **Reported results (authors' claims):**
  - Qwen3-Next-80B-A3B (80B total, 3B active): the base model outperforms Qwen3-32B-Base with 10 % of its training cost, and gives 10× its inference throughput beyond 32K tokens of context.
  - Qwen3.5-397B-A17B (397B total, 17B active, 60 layers): a native context of 262,144 tokens, extendable to about 1M.
  - Gated-attention study: compared over 30 variants of 15B MoE and 1.7B dense models trained on 3.5T tokens.
- **Caveats:** efficiency claims are the Qwen team's own. The model cards report the architecture, but the training details are thinner than in a full paper.
- **Links:** [Qwen3-Next-80B-A3B-Instruct model card](https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct) · [Qwen3.5-397B-A17B model card](https://huggingface.co/Qwen/Qwen3.5-397B-A17B) · [Gated Attention for Large Language Models: Non-linearity, Sparsity, and Attention-Sink-Free (arXiv 2505.06708)](https://arxiv.org/abs/2505.06708)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb); [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb).

### Kimi Linear — a hybrid that claims to beat full attention

- **Paper date:** 2025-10 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Moonshot AI
- **Problem:** hybrids were usually sold as "almost as good as full attention, but cheaper". Can a linear-attention hybrid be *better* under a fair comparison?
- **Idea, in plain words:** **Kimi Delta Attention (KDA)** extends Gated DeltaNet with **finer-grained gating** (per channel rather than one value per head), so the limited recurrent memory is used more carefully. A custom chunkwise algorithm keeps it fast. Layers mix KDA and Multi-head Latent Attention (MLA) in a **3:1** ratio.
- **Why it matters:** if it holds up, it changes the default question from "how much quality do we give up for efficiency?" to "why use full attention at all?"
- **Reported results (authors' claims):** a 48B-total, 3B-active model, trained with an identical recipe, outperforms full MLA across all evaluated tasks: short context, long context and RL scaling. It cuts KV-cache use by up to 75 % and reaches up to 6× decoding throughput at 1M tokens of context.
- **Caveats:** a single model scale with the authors' own baselines; independent replications at frontier scale are still limited. MiniMax's experience above shows how much depends on infrastructure.
- **Links:** [Kimi Linear: An Expressive, Efficient Attention Architecture (arXiv 2510.26692)](https://arxiv.org/abs/2510.26692)
- **Related lessons:** Gen AI › Architectures › [State space models and hybrids](../02-architectures/08_state_space_models_and_hybrids.ipynb); [Attention variants and efficiency](../02-architectures/06_attention_variants_and_efficiency.ipynb) (MLA).

### Scaling embeddings instead of experts — N-gram embeddings as a sparsity axis

- **Paper date:** 2026-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meituan LongCat team (Liu et al.)
- **Problem:** MoE has become the standard way to add parameters without adding compute, but adding ever more experts gives **diminishing returns** and system bottlenecks (routing, all-to-all communication).
- **Idea, in plain words:** put the extra parameters into huge **N-gram embedding tables** instead. These are looked up, not computed, much like DeepSeek's Engram ([DeepSeek digest](deepseek.md#engram--conditional-memory-as-a-new-axis-of-sparsity)). A lookup is nearly free in FLOPs, so a model can grow in total parameters while its active compute stays small. The paper maps when this beats adding experts, including how the budget interacts with model width and depth, and adds system optimisations and speculative decoding to turn the sparsity into real speed.
- **Why it matters:** together with Engram, it makes "memory vs computation" a design axis next to MoE. Interviewers increasingly ask where parameters should go, not just how many.
- **Reported results (authors' claims):** LongCat-Flash-Lite has 68.5B parameters, about 3B active, trained from scratch, with over 30B parameters in embeddings. It beats parameter-equivalent MoE baselines and is competitive with similar-scale models, especially on agentic and coding tasks. The advantage appears in specific regimes, mainly at high sparsity.
- **Caveats:** the authors identify regimes where expert scaling still wins, mainly at lower sparsity. Evidence comes from one lab's models so far.
- **Links:** [Scaling Embeddings Outperforms Scaling Experts in Language Models (arXiv 2601.21204)](https://arxiv.org/abs/2601.21204)
- **Related lessons:** Gen AI › Architectures › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb); Foundations › [Embeddings and vector spaces](../01-llm-foundations/03_embeddings_and_vector_spaces.ipynb).

## What to take away (as of December 2026)

- **Hybrids are the default for efficient long context.** About three linear-time layers (Mamba-2, Gated DeltaNet, KDA) per full-attention layer is the common recipe (Qwen3-Next and Qwen3.5, Kimi Linear, Nemotron 3), not a universal one (MiniMax-M2 returned to full attention).
- **Two families compete for long context.** Linear and recurrent layers shrink the state to a fixed size. Sparse and compressed attention (DeepSeek) keeps exact access but reads less.
- **MoE keeps getting sparser,** with 3–5 % of parameters active, and the bottleneck moves to memory and communication. Embedding and memory sparsity (Engram, N-gram embeddings) is the 2026 challenger.
- **Advertised context is not effective context.** Check RULER-style results, not only needle tests.

## How to keep this digest current

1. Watch the technical reports of open-weight families (Qwen, DeepSeek, Kimi, NVIDIA Nemotron, MiniMax) and arXiv cs.CL and cs.LG for "linear attention", "hybrid", "state space" and "mixture of experts".
2. Append new entries at the bottom using the [entry template](../../tools/templates/frontier_entry.md), quoting numbers only from the paper or model card.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
