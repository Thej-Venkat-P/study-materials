# Frontier log — dated digests of important papers and models

**Snapshot as of 2026-11-10.** Generative AI moves fast, so this folder is an **append-only, dated log**. Each entry records when the work appeared, when it was added here and when its facts were last checked against the primary source. Older entries are kept, not rewritten: they're the history that explains today's models.

Each digest gives:
- the problem the work attacks;
- the idea, in plain words;
- why it matters;
- the authors' headline numbers, clearly attributed (not independently verified);
- caveats;
- links to the paper, code and weights.

Use the digests to get the gist quickly, and follow the links when you need the details. The lessons in the other `07-gen-ai` sections teach the underlying techniques (MoE, attention variants, RL for reasoning…) from scratch.

## Digests

| Digest | Covers | Status |
|---|---|---|
| [DeepSeek](deepseek.md) | DeepSeekMoE, GRPO, MLA, V3, R1, NSA, OCR, Math-V2, V3.2, mHC, Engram, V4, V4.1-Flash | ready (2026-11-10) |
| Latent and concept-level models | Large Concept Models, Coconut, CALM, **NCM**, diffusion LLMs, … | planned (Gen AI track build) |
| World models and JEPA | I-JEPA → V-JEPA 2 → **VL-JEPA** → LeJEPA, world models | planned |
| Reasoning and test-time compute | o1, R1, RLVR, GRPO variants, process rewards | planned |
| Efficient architectures | SSMs, linear/hybrid/sparse attention, MoE trends | planned |
| Image and video generation | diffusion → flow matching → autoregressive; video models | planned |
| Training and optimizers | Muon, FP8/FP4 training, data curation | planned |
| Agents and tooling | MCP, computer use, coding agents | planned |
| Open models timeline | dated table of major open-weight releases | planned |

## Index (newest first)

| Date | Work | Who | One line | Primary source | Digest |
|---|---|---|---|---|---|
| 2026-10 | Next-Concept Modeling (NCM) | Stanford Hazy Research, Together AI | generates text coarse-to-fine, all tokens of a level in parallel (inspired by VAR image generation) | [arXiv 2610.14162](https://arxiv.org/abs/2610.14162) | planned (latent and concept-level models) |
| 2026-09 | DeepSeek-V4.1-Flash | DeepSeek | 890-byte-per-token KV cache via cross-layer reuse and FP4 | [arXiv 2609.19969](https://arxiv.org/abs/2609.19969) | [DeepSeek](deepseek.md) |
| 2026 | DeepSeek-V4 (preview) | DeepSeek | 1M-token context with compressed and sparse hybrid attention, mHC, Muon | [arXiv 2606.19348](https://arxiv.org/abs/2606.19348) | [DeepSeek](deepseek.md) |
| 2026-01 | Engram | DeepSeek, Peking University | O(1) N-gram memory lookup as a sparsity axis next to MoE | [arXiv 2601.07372](https://arxiv.org/abs/2601.07372) | [DeepSeek](deepseek.md) |
| 2025-12 | mHC | DeepSeek | hyper-connections constrained to a manifold for stable training | [arXiv 2512.24880](https://arxiv.org/abs/2512.24880) | [DeepSeek](deepseek.md) |
| 2025-12 | VL-JEPA | Meta FAIR, HKUST, Sorbonne, NYU | vision-language model that predicts text *embeddings* instead of tokens | [arXiv 2512.10942](https://arxiv.org/abs/2512.10942) | planned (world models and JEPA) |
| 2025-12 | DeepSeek-V3.2 | DeepSeek | DeepSeek Sparse Attention plus scaled RL and agentic data | [arXiv 2512.02556](https://arxiv.org/abs/2512.02556) | [DeepSeek](deepseek.md) |
| 2025-11 | DeepSeekMath-V2 | DeepSeek | proof generator trained against an LLM proof verifier | [arXiv 2511.22570](https://arxiv.org/abs/2511.22570) | [DeepSeek](deepseek.md) |
| 2025-10 | DeepSeek-OCR | DeepSeek | long text compressed into vision tokens (~97 % precision at < 10×) | [arXiv 2510.18234](https://arxiv.org/abs/2510.18234) | [DeepSeek](deepseek.md) |
| 2025-02 | Native Sparse Attention | DeepSeek and academic collaborators | trainable, hardware-aligned sparse attention | [arXiv 2502.11089](https://arxiv.org/abs/2502.11089) | [DeepSeek](deepseek.md) |
| 2025-01 | DeepSeek-R1 | DeepSeek | reasoning from RL with verifiable rewards (GRPO) | [arXiv 2501.12948](https://arxiv.org/abs/2501.12948) | [DeepSeek](deepseek.md) |
| 2024-12 | DeepSeek-V3 | DeepSeek | 671B MoE: aux-loss-free balancing, multi-token prediction, FP8 | [arXiv 2412.19437](https://arxiv.org/abs/2412.19437) | [DeepSeek](deepseek.md) |
| 2024-05 | DeepSeek-V2 | DeepSeek | Multi-head Latent Attention cuts the KV cache by 93 % | [arXiv 2405.04434](https://arxiv.org/abs/2405.04434) | [DeepSeek](deepseek.md) |
| 2024-02 | DeepSeekMath | DeepSeek | introduces GRPO | [arXiv 2402.03300](https://arxiv.org/abs/2402.03300) | [DeepSeek](deepseek.md) |
| 2024-01 | DeepSeekMoE | DeepSeek | fine-grained and shared experts | [arXiv 2401.06066](https://arxiv.org/abs/2401.06066) | [DeepSeek](deepseek.md) |

## How to add an entry

1. Read the **primary source** — the paper on arXiv, an official blog or model card — not just news coverage. Pre-release articles are often wrong.
2. Copy the [entry template](../../tools/templates/frontier_entry.md) into the right digest, newest last. Fill in the dates (paper date, added, last verified), and attribute every number to its authors.
3. Add a row to the index above (newest first) and update the snapshot date at the top.
4. Verify the links: `python tools/check_links.py 07-gen-ai/10-frontier --online`. It looks every arXiv ID up and flags a link whose text doesn't match the paper's title.
