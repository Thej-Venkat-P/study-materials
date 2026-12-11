# Open models timeline — a dated table of major open-weight releases, 2023–2026

**07 · Gen AI › Frontier** · as of: 2026-12-11 · last verified: 2026-12-11 (every row checked against its paper, model card or official announcement; arXiv IDs checked against their titles) · Index: [frontier log](README.md)

An **open-weight** model is one whose trained parameters you can download and run yourself. That is less than **open source**: most releases don't include the training data or the full training code, and the **licence** decides what you may do with the weights. A **fully open** model (such as OLMo) also releases data, code and intermediate checkpoints. The [GPT family lesson](../02-architectures/03_gpt_family_and_decoder_only_models.ipynb) explains the vocabulary and has a shorter dated table; this page is the longer reference.

How to read the tables:
- **Size** is the total number of parameters. For a **mixture of experts** (MoE, see the [MoE lesson](../02-architectures/07_mixture_of_experts.ipynb)) it is written "total / active", for example 671B / 37B: the model stores 671 billion parameters but uses only 37 billion for each token. Active parameters set the compute per token; total parameters set the memory you need.
- **Licence** runs from permissive (Apache 2.0, MIT: use, change and sell freely) through custom "community" licences (free for most users, with conditions such as a cap on monthly users or a "Built with …" label) to research-only.
- **Context** is the maximum input length in tokens, as the primary source states it. "native → extended" means the model was trained at the first length and can be stretched to the second (for example with YaRN; see the [long-context lesson](../02-architectures/05_positional_encodings_and_long_context.ipynb)). "—" means the source doesn't state it.
- **Date** is the month the weights were first released. Technical reports often appear later, and the source column links the most authoritative one.

Everything here is the developer's own description. Benchmark claims are the developers' own, not independent results. DeepSeek's releases are covered in depth in the [DeepSeek digest](deepseek.md), and the architectures behind several 2025–2026 models (hybrid linear attention, sparse attention) in the [efficient architectures digest](efficient_architectures.md).

## Timeline of the biggest milestones

```mermaid
timeline
    title Open-weight language models, 2023-2026
    2023-02 : LLaMA - strong small models, weights for researchers
    2023-07 : Llama 2 - commercial use allowed
    2023-09 : Mistral 7B - Apache 2.0, beats Llama 2 13B
    2023-12 : Mixtral 8x7B - an open sparse mixture of experts
    2024-02 : OLMo - fully open, data and code included
    2024-07 : Llama 3.1 405B - a frontier-scale dense open model
    2024-12 : DeepSeek-V3 - 671B MoE at a reported 2.8M GPU-hours
    2025-01 : DeepSeek-R1 - an open reasoning model under MIT
    2025-04 : Llama 4 and Qwen3 - MoE becomes the default
    2025-08 : gpt-oss - OpenAI returns to open weights
    2026-02 : GLM-5 and Qwen3.5 - sparse and hybrid attention at scale
    2026-04 : Gemma 4 and DeepSeek-V4 - Apache 2.0 Gemma, 1M-token DeepSeek
    2026-07 : Kimi K3 - 2.8T parameters, 4-bit weights
    2026-10 : Muse Spark Open and Mistral Large 4 - trillion-scale Western open models
```

How a typical flagship open release changed from year to year:

```mermaid
flowchart LR
    A["2023<br/>dense, 2K-32K context,<br/>mostly custom licences"] --> B["2024<br/>dense up to 405B, first large MoEs,<br/>128K context"]
    B --> C["2025<br/>MoE by default, reasoning modes,<br/>more MIT and Apache 2.0"]
    C --> D["2026<br/>trillion-parameter MoE, hybrid attention,<br/>1M context, native multimodality"]
```

## Releases by year

### 2023 — the open wave starts

| Date | Model | Organisation | Size | Licence | Context | Why it matters | Source |
|---|---|---|---|---|---|---|---|
| 2023-02 | LLaMA (7B, 13B, 33B, 65B) | Meta | 7B–65B dense | non-commercial research licence | 2K | trained on public data only; the authors report LLaMA-13B beats GPT-3 (175B) on most benchmarks. Its release started the open-model wave | [LLaMA: Open and Efficient Foundation Language Models (arXiv 2302.13971)](https://arxiv.org/abs/2302.13971) |
| 2023-05 | Falcon 40B | Technology Innovation Institute (Abu Dhabi) | 40B dense | Apache 2.0 | 2K | trained on 1T tokens, mostly the filtered web data set RefinedWeb; one of the first strong models under a permissive licence | [model card](https://huggingface.co/tiiuae/falcon-40b) |
| 2023-07 | Llama 2 (7B, 13B, 70B) | Meta | 7B–70B dense | Llama 2 Community License | 4K | the first Llama allowed for commercial use; chat versions tuned with RLHF | [Llama 2: Open Foundation and Fine-Tuned Chat Models (arXiv 2307.09288)](https://arxiv.org/abs/2307.09288) |
| 2023-09 | Mistral 7B | Mistral AI | 7.3B dense | Apache 2.0 | 8K (4K sliding window) | grouped-query and sliding-window attention; the authors report it beats Llama 2 13B on every benchmark they evaluated | [Mistral 7B (arXiv 2310.06825)](https://arxiv.org/abs/2310.06825) |
| 2023-12 | Mixtral 8x7B | Mistral AI | 47B / 13B | Apache 2.0 | 32K | a sparse MoE (2 of 8 experts per token) under Apache 2.0; the authors report it matches or beats Llama 2 70B and GPT-3.5 | [Mixtral of Experts (arXiv 2401.04088)](https://arxiv.org/abs/2401.04088) |

### 2024 — bigger dense models, the first strong open MoEs

| Date | Model | Organisation | Size | Licence | Context | Why it matters | Source |
|---|---|---|---|---|---|---|---|
| 2024-02 | OLMo (1B, 7B) | Allen Institute for AI (Ai2) | 7B dense | Apache 2.0 | 2K | **fully open**: training data (Dolma), code, logs and intermediate checkpoints, so others can study the whole process | [OLMo: Accelerating the Science of Language Models (arXiv 2402.00838)](https://arxiv.org/abs/2402.00838) |
| 2024-02 | Gemma (2B, 7B) | Google DeepMind | 2B, 7B dense | Gemma Terms of Use | 8K | Google's first open-weight LLMs, built from Gemini research | [Gemma: Open Models Based on Gemini Research and Technology (arXiv 2403.08295)](https://arxiv.org/abs/2403.08295) |
| 2024-04 | Llama 3 (8B, 70B) | Meta | 8B, 70B dense | Meta Llama 3 License | 8K | pre-trained on over 15T tokens; small models trained far beyond "compute-optimal" | [Meta blog](https://ai.meta.com/blog/meta-llama-3/) |
| 2024-04 | Phi-3 (mini 3.8B, plus 7B and 14B) | Microsoft | 3.8B dense (mini) | MIT | 4K and 128K variants | a phone-sized model; the authors report 69 % on MMLU, rivalling Mixtral 8x7B and GPT-3.5 | [Phi-3 Technical Report: A Highly Capable Language Model Locally on Your Phone (arXiv 2404.14219)](https://arxiv.org/abs/2404.14219) |
| 2024-05 | DeepSeek-V2 | DeepSeek | 236B / 21B | DeepSeek Model License (code MIT) | 128K | Multi-head Latent Attention cuts the KV cache by 93 % (authors' figure) | [DeepSeek-V2: A Strong, Economical, and Efficient Mixture-of-Experts Language Model (arXiv 2405.04434)](https://arxiv.org/abs/2405.04434) |
| 2024-07 | Llama 3.1 (8B, 70B, 405B) | Meta | up to 405B dense | Llama 3.1 Community License | 128K | the largest dense open model, which Meta described as frontier-level | [The Llama 3 Herd of Models (arXiv 2407.21783)](https://arxiv.org/abs/2407.21783) |
| 2024-09 | Qwen2.5 (0.5B–72B) | Alibaba (Qwen team) | 0.5B–72B dense | Apache 2.0 (3B and 72B under Qwen licences) | 128K | pre-training data grew from 7T to 18T tokens; the base of four of DeepSeek-R1's six distilled models | [Qwen2.5 Technical Report (arXiv 2412.15115)](https://arxiv.org/abs/2412.15115) |
| 2024-12 | Phi-4 | Microsoft | 14B dense | MIT | 16K | synthetic data at the core of training; the authors report it surpasses its teacher GPT-4 on STEM question answering | [Phi-4 Technical Report (arXiv 2412.08905)](https://arxiv.org/abs/2412.08905) |
| 2024-12 | DeepSeek-V3 | DeepSeek | 671B / 37B | DeepSeek Model License (code MIT) | 128K | 14.8T tokens for a reported 2.788M H800 GPU-hours (final run only) | [DeepSeek-V3 Technical Report (arXiv 2412.19437)](https://arxiv.org/abs/2412.19437) |

### 2025 — reasoning, MoE everywhere, and permissive licences

| Date | Model | Organisation | Size | Licence | Context | Why it matters | Source |
|---|---|---|---|---|---|---|---|
| 2025-01 | DeepSeek-R1 (+ distilled 1.5B–70B) | DeepSeek | 671B / 37B | MIT | 128K | an open reasoning model trained with RL on verifiable rewards; the authors report performance comparable to OpenAI-o1 | [DeepSeek-R1: Incentivizing Reasoning Capability in LLMs via Reinforcement Learning (arXiv 2501.12948)](https://arxiv.org/abs/2501.12948) |
| 2025-03 | Gemma 3 (1B, 4B, 12B, 27B) | Google DeepMind | 1B–27B dense | Gemma Terms of Use | 128K (1B: 32K) | image input for the 4B and larger models; long context in small models | [Gemma 3 Technical Report (arXiv 2503.19786)](https://arxiv.org/abs/2503.19786) |
| 2025-04 | Llama 4 Scout, Maverick | Meta | 109B / 17B; 400B / 17B | Llama 4 Community License | Scout 10M; Maverick 1M | Meta's first MoE and natively multimodal Llamas | [Meta blog](https://ai.meta.com/blog/llama-4-multimodal-intelligence/) |
| 2025-04 | Qwen3 (0.6B–32B dense, 30B-A3B, 235B-A22B) | Alibaba (Qwen team) | up to 235B / 22B | Apache 2.0 | 32K → 128K | thinking and non-thinking modes in one model; 36T training tokens | [Qwen3 Technical Report (arXiv 2505.09388)](https://arxiv.org/abs/2505.09388) |
| 2025-07 | Kimi K2 | Moonshot AI | 1T / 32B | Modified MIT | 128K | a trillion-parameter MoE trained with the MuonClip optimizer and tuned for agentic tool use | [Kimi K2: Open Agentic Intelligence (arXiv 2507.20534)](https://arxiv.org/abs/2507.20534) |
| 2025-07 | GLM-4.5 (and 4.5-Air) | Zhipu AI (Z.ai) | 355B / 32B; 106B / 12B | MIT | 128K | one model for agentic, reasoning and coding work, under MIT | [GLM-4.5: Agentic, Reasoning, and Coding (ARC) Foundation Models (arXiv 2508.06471)](https://arxiv.org/abs/2508.06471) |
| 2025-08 | gpt-oss-120b, gpt-oss-20b | OpenAI | 117B / 5.1B; 21B / 3.6B | Apache 2.0 | 128K | OpenAI's first open-weight language models since GPT-2; MoE weights in 4-bit MXFP4, so the 120b fits on one 80 GB GPU | [OpenAI announcement](https://openai.com/index/introducing-gpt-oss/) |
| 2025-09 | Qwen3-Next-80B-A3B | Alibaba (Qwen team) | 80B / 3B | Apache 2.0 | 262K | hybrid of Gated DeltaNet linear attention and gated attention, with a very sparse MoE | [model card](https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct) |
| 2025-11 | OLMo 3 (7B, 32B; Base, Instruct, Think) | Allen Institute for AI (Ai2) | 7B, 32B dense | Apache 2.0 | 65K | fully open again, now including reasoning ("Think") models; Dolma 3 data and intermediate checkpoints | [model card](https://huggingface.co/allenai/Olmo-3-1125-32B) |
| 2025-12 | Mistral Large 3 (+ Ministral 3 3B, 8B, 14B) | Mistral AI | 675B / 41B | Apache 2.0 | — | a Western frontier-scale MoE under Apache 2.0, with image understanding | [Mistral announcement](https://mistral.ai/news/mistral-3) |

### 2026 — trillion-parameter MoEs, hybrid attention and 1M-token contexts

| Date | Model | Organisation | Size | Licence | Context | Why it matters | Source |
|---|---|---|---|---|---|---|---|
| 2026-01 | Kimi K2.5 | Moonshot AI | 1T / 32B | Modified MIT | 256K | natively multimodal (400M-parameter vision encoder) with an "agent swarm" mode that splits tasks across parallel sub-agents | [model card](https://huggingface.co/moonshotai/Kimi-K2.5) |
| 2026-02 | GLM-5 | Zhipu AI (Z.ai) | 744B / 40B | MIT | about 200K | adopts DeepSeek Sparse Attention; 28.5T pre-training tokens; aimed at long-horizon agentic work | [model card](https://huggingface.co/zai-org/GLM-5) |
| 2026-02 | Qwen3.5-397B-A17B | Alibaba (Qwen team) | 397B / 17B | Apache 2.0 | 262K → about 1M | Qwen3-Next's hybrid attention at flagship scale (512 experts), with native image and video input | [Alibaba Cloud blog](https://www.alibabacloud.com/blog/qwen3-5-towards-native-multimodal-agents_602894) |
| 2026-04 | Gemma 4 (E2B, E4B, 26B A4B, 31B) | Google DeepMind | up to 31B dense; 26B / 3.8B | Apache 2.0 | 128K (E2B, E4B); 256K (larger) | the first Gemma under Apache 2.0 (earlier ones used the Gemma Terms of Use); image and video input, audio on the edge models | [Google blog](https://blog.google/innovation-and-ai/technology/developers-tools/gemma-4/) |
| 2026-04 | DeepSeek-V4 Pro, Flash (preview) | DeepSeek | 1.6T / 49B; 284B / 13B | MIT | 1M | compressed plus sparse hybrid attention makes 1M tokens the default; updated checkpoints followed through August | [DeepSeek announcement](https://api-docs.deepseek.com/news/news260424/) · [DeepSeek-V4: Towards Highly Efficient Million-Token Context Intelligence (arXiv 2606.19348)](https://arxiv.org/abs/2606.19348) |
| 2026-07 | Kimi K3 | Moonshot AI | 2.8T / 104B | Kimi K3 License (custom) | 1M | the largest model in this table; Kimi Delta Attention hybrid; weights trained quantisation-aware in 4-bit MXFP4 | [model card](https://huggingface.co/moonshotai/Kimi-K3) |
| 2026-08 | Muse Glimmer 30B | Meta | 29.6B dense | Apache 2.0 | 131K | Meta's on-device agentic model: text and image input, text output | [model card](https://huggingface.co/meta-models/Muse-Glimmer-30B) · [Muse Glimmer 30B: An On-Device Agentic Model (arXiv 2610.24628)](https://arxiv.org/abs/2610.24628) |
| 2026-08 | Qwen3.8-27B, Qwen3.8-2.4T-A95B | Alibaba (Qwen team) | 27B dense; 2.4T / 95B | 27B: Apache 2.0; flagship: custom "qwen3.8-max" licence | 262K → about 1M | the first Qwen-Max-class model with open weights; the flagship mixes Gated DeltaNet and gated attention layers with 512 experts | [Alibaba Cloud blog](https://www.alibabacloud.com/blog/603463) · [model card](https://huggingface.co/Qwen/Qwen3.8-2.4T-A95B) |
| 2026-09 | DeepSeek-V4.1-Flash | DeepSeek | 552B backbone; 16B active when decoding | MIT | 1M | an 890-byte-per-token KV cache via cross-layer reuse and FP4 | [DeepSeek-V4.1-Flash: Pushing the Limits of KV Cache Compression (arXiv 2609.19969)](https://arxiv.org/abs/2609.19969) |
| 2026-10 | Muse Spark Open | Meta | 816B / 42B | Muse Model License (custom) | 1M | which Meta calls "the most capable US open-weight model to date"; aimed at coding and agentic work | [Meta blog](https://research.meta.ai/blog/muse-spark-open-weights) |
| 2026-10 | Mistral Large 4 | Mistral AI | about 1T / 49B (52B with embeddings) | Mistral Ecosystem Open-Weight License (modified MIT; model-as-a-service businesses need a separate licence) | 1M | Mistral's flagship released as a preview, then as weights; text and image input | [Mistral announcement](https://mistral.ai/news/mistral-large-4-oss/) · [model card](https://huggingface.co/mistralai/Mistral-Large-4-1T-A52B) |

## Patterns worth knowing for interviews

- **Dense to sparse.** In 2023 every major open model was dense except Mixtral. By 2026 every flagship in the table is an MoE, with active parameters of 3–104B behind totals of up to 2.8T. The [MoE lesson](../02-architectures/07_mixture_of_experts.ipynb) explains why: total parameters add knowledge, while active parameters set the cost per token.
- **Context grew about 500-fold**, from 2K (LLaMA, 2023) to 1M as the norm for 2026 flagships (DeepSeek-V4, Kimi K3, Muse Spark Open, Mistral Large 4). Llama 4 Scout already advertised 10M in 2025. Getting there needed new attention designs: MLA, sparse attention, hybrid linear attention (see the [efficient architectures digest](efficient_architectures.md)) and smaller KV caches.
- **Licences diverged.** Permissive licences spread in 2025 (DeepSeek-R1 under MIT, gpt-oss and Qwen3 under Apache 2.0, Gemma 4 moving to Apache 2.0 in 2026). Meanwhile several of the largest 2026 releases (Kimi K3, Muse Spark Open, the Qwen3.8 flagship, Mistral Large 4) use custom licences that restrict large commercial services. Always read the licence before building on a model.
- **Low precision ships with the weights.** gpt-oss (2025) shipped MoE weights in 4-bit MXFP4, and Kimi K3 (2026) was trained quantisation-aware in MXFP4. The released checkpoint is increasingly the quantised one (see the [quantization lesson](../04-inference-and-serving/02_quantization.ipynb)).
- **Native multimodality.** Most 2026 releases accept images (and often video) as input, where 2023–2024 releases were text-only.
- **Who leads.** In 2023 and most of 2024 the most-used open models came from Meta and Mistral. From late 2024 (DeepSeek-V3), Chinese labs (DeepSeek, Alibaba, Moonshot, Zhipu) released most of the largest open models in this table. Meta and Mistral answered with trillion-scale releases in late 2026.

## Caveats

- **Dates** are the month the weights appeared. Where only press coverage gives the exact day (for example Kimi K3's weights, 2026-07-27, and Mistral Large 4's weights, 2026-10-29), the table shows only the month, which the primary source supports.
- **Benchmark claims** in the "Why it matters" column are the developers' own. Compare models on a shared, independent benchmark before choosing one (see [Evaluating LLMs](../05-prompting-and-evaluation/02_evaluating_llms.ipynb)).
- **Licences change.** Check the licence file in the model repository at the time you use a model; summaries here are short and not legal advice.

## How to keep this timeline current

1. Watch the Hugging Face organisation pages of the labs above, and their official blogs. Add a release only when it has a model card or an official announcement.
2. Add a row to the right year's table (oldest first within a year), with the size as "total / active", the licence name exactly as the model card gives it, and the context as the model card states it.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
