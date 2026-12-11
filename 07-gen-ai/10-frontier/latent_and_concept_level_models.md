# Latent and concept-level models — a dated digest of generating above the token level, 2024–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every paper checked against its arXiv abstract, product entries against the official page) · Index: [frontier log](README.md)

A standard language model works on **tokens**, a few characters at a time. It predicts one token, appends it to the text, and repeats ([language-modelling objective](../01-llm-foundations/04_language_modeling_objective.ipynb)). Its "thinking" is visible only as more tokens, for example a chain of thought. That design is simple and scales well, but it has three costs that the works in this digest attack:
- **Small units.** Every step produces only a few characters, so long answers need many sequential steps. A token is also a poor stand-in for an idea: "Paris is the capital of France" is one fact but seven or eight tokens.
- **Thinking through the bottleneck of words.** The model's hidden state is a rich vector of thousands of numbers, yet each step squeezes it into one chosen token before the next step can use it.
- **Strictly left to right.** Token *i* must wait for token *i − 1*, so generation can't be parallel, and early mistakes can't be revised.

The answers fall into four families:
- **Bigger units:** whole sentences (Large Concept Models), byte patches (Byte Latent Transformer) or chunks of tokens squeezed into one vector (CALM).
- **Reasoning in hidden states:** feed vectors back instead of words (Coconut), loop a block of layers (recurrent depth), mix "concepts" into the hidden state (CoCoMix), or use small recursive networks (HRM, TRM).
- **Parallel generation by denoising:** diffusion language models (LLaDA, Gemini Diffusion, Mercury, LLaDA2.0, DiffusionGemma).
- **Coarse to fine:** generate a rough version of the whole text first, then refine it level by level (NCM).

**As of December 2026** the flagship models whose architecture is published are still token-by-token transformers. Most of these works are research directions; a few (Mercury, DiffusionGemma) ship as products. Each entry gives the problem, the idea in plain words, why it matters, the authors' own headline numbers (reported, not independently verified unless stated) and links. Entries are oldest first; new ones are appended at the bottom.

## Timeline

```mermaid
timeline
    title Generating and reasoning above the token level
    2024-12 : Coconut - reasoning with continuous thoughts : Large Concept Models - one sentence embedding per step : Byte Latent Transformer - entropy-sized byte patches
    2025-02 : Recurrent depth - latent reasoning by looping layers : CoCoMix - continuous concepts in pre-training : LLaDA - a diffusion LLM trained from scratch
    2025-05 : Gemini Diffusion - experimental text diffusion demo
    2025-06 : Mercury - commercial diffusion LLMs : HRM - a two-speed recurrent reasoner
    2025-10 : TRM - a 7M-parameter recursive model : CALM - next-vector prediction
    2025-12 : LLaDA2.0 - diffusion LLMs converted from autoregressive models
    2026-06 : DiffusionGemma - open 26B diffusion model
    2026-10 : NCM - coarse-to-fine parallel text generation
```

One question ties the digest together — **what is the unit the model produces at each step?**

```mermaid
flowchart LR
    A["Next token<br/>one subword per step"] --> B["Byte patches (BLT, 2024)<br/>unit size follows predictability"]
    A --> C["Sentence embedding (LCM, 2024)<br/>one idea per step"]
    A --> D["Vector of K tokens (CALM, 2025)<br/>K tokens per step"]
    A --> E["Denoised block (diffusion LMs, 2025-26)<br/>many tokens per step, revisable"]
    E --> F["Next level (NCM, 2026)<br/>whole text coarse to fine"]
```

## Entries

### Coconut — reasoning in continuous thought instead of words

- **Paper date:** 2024-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** FAIR at Meta and UC San Diego.
- **Problem:** in chain-of-thought (CoT) reasoning, most generated words exist only to keep the text fluent, while a few critical steps need planning. Forcing every intermediate step into words may be a poor medium for reasoning.
- **Idea, in plain words:** in "latent mode", take the model's **last hidden state** (the vector it would normally turn into a token) and feed it straight back in as the next input embedding. These **continuous thoughts** never become words. The model is trained in stages: start from CoT data and replace the first written reasoning steps with continuous thoughts, a few more at each stage. Because a vector isn't forced to commit to one word, the authors find that one thought can hold **several candidate next steps at once**, so the model explores like a breadth-first search instead of committing early to one path.
- **Why it matters:** it made "latent reasoning" a concrete, trainable recipe and a reference point for later work on reasoning without visible tokens.
- **Reported results:** with a GPT-2 base model, on the logic task ProsQA, Coconut reaches **97.0 %** versus 77.5 % for CoT, using about 14 generated tokens instead of 49. On ProntoQA it scores 99.8 % (CoT 98.8 %).
- **Caveats:** small models and synthetic logic tasks. On GSM8k maths problems the paper's own table shows Coconut behind CoT (34.1 % vs 42.9 %). Continuous thoughts can't be read, which costs the transparency that visible chains of thought give.
- **Links:** [Training Large Language Models to Reason in a Continuous Latent Space (arXiv 2412.06769)](https://arxiv.org/abs/2412.06769) · [code](https://github.com/facebookresearch/coconut)
- **Related lessons:** Gen AI › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); [Prompt engineering (chain of thought)](../05-prompting-and-evaluation/01_prompt_engineering.ipynb); frontier digest [Reasoning and test-time compute](reasoning_and_test_time_compute.md).

### Large Concept Models — predicting the next sentence embedding

- **Paper date:** 2024-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR (the "LCM team").
- **Problem:** people plan at the level of ideas and sentences, not words, and the same idea can be said in any language. A token-level model learns language and reasoning entangled with one tokenizer and one surface form.
- **Idea, in plain words:** treat **one sentence as one "concept"** and represent it by a fixed sentence embedding from Meta's **SONAR** encoder, which supports up to 200 languages in text and speech. The Large Concept Model (LCM) is a transformer that reads the sequence of sentence embeddings and **predicts the next embedding**; SONAR's decoder turns it back into a sentence in any supported language. The authors compare three ways to predict a continuous vector: plain regression (mean squared error), diffusion in embedding space, and a quantised (discrete) SONAR space.
- **Why it matters:** it is the clearest test of "reason in a language-independent idea space, then write in any language". It's the text cousin of the JEPA idea of predicting embeddings rather than raw data (see the world-models digest).
- **Reported results:** 1.6B-parameter models trained on about 1.3T tokens for the comparisons, then one design scaled to 7B parameters and about 2.7T tokens. On summarisation and a new "summary expansion" task, the authors report strong **zero-shot generalisation to many languages**, better than existing LLMs of the same size.
- **Caveats:** the model is only as good as the frozen sentence embedding space. The paper itself compares mainly on summarisation-style tasks, not on general chat or reasoning benchmarks.
- **Links:** [Large Concept Models: Language Modeling in a Sentence Representation Space (arXiv 2412.08821)](https://arxiv.org/abs/2412.08821) · [code](https://github.com/facebookresearch/large_concept_model)
- **Related lessons:** Gen AI › [Embeddings and vector spaces](../01-llm-foundations/03_embeddings_and_vector_spaces.ipynb); [JEPA and world models](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### Byte Latent Transformer (BLT) — patches of bytes instead of a tokenizer

- **Paper date:** 2024-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR with academic co-authors.
- **Problem:** a fixed tokenizer decides in advance how text is cut up. It spends as much compute on an easy, predictable token as on a hard one, and it is brittle to typos, rare words and some languages ([tokenization](../01-llm-foundations/02_tokenization.ipynb)). Pure byte-level models avoid the tokenizer but need far more steps.
- **Idea, in plain words:** read raw **bytes**, but group them into **patches of variable length**. A small byte-level model measures how surprising (high-entropy) the next byte is. Where text is predictable, for example the rest of a common word, the patch grows long; where it gets hard, a new patch starts. A small local encoder turns each patch into a vector, a large "latent" transformer works on the patch vectors, and a small decoder turns them back into bytes. Compute is spent where the data is hard.
- **Why it matters:** the first byte-level architecture reported to **match tokenizer-based LLMs at scale**. It opens a second scaling knob: patch size can grow along with model size at a fixed inference budget.
- **Reported results:** a FLOP-controlled scaling study up to **8B parameters and 4T training bytes**. The authors report matching tokenizer-based models with better inference efficiency and robustness, and for fixed inference cost better scaling than tokenizer-based models.
- **Caveats:** the comparison is at research scale (8B). Existing serving software is built around tokens, so the efficiency gains need new kernels and tooling to show up in practice.
- **Links:** [Byte Latent Transformer: Patches Scale Better Than Tokens (arXiv 2412.09871)](https://arxiv.org/abs/2412.09871) · [code](https://github.com/facebookresearch/blt)
- **Related lessons:** Gen AI › [Tokenization](../01-llm-foundations/02_tokenization.ipynb).

### Recurrent depth ("Huginn") — thinking longer by looping layers

- **Paper date:** 2025-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Jonas Geiping and colleagues (ELLIS Institute Tübingen, University of Maryland and others).
- **Problem:** reasoning models spend extra test-time compute by writing more tokens, which needs special training data and a long context.
- **Idea, in plain words:** build the model as a prelude, a **recurrent block** and a coda. At test time the block is applied as many times as you like, so the model can "think" for more iterations inside its hidden state before it writes each token. It's like re-reading your notes several times in your head before saying anything.
- **Why it matters:** it decouples test-time compute from output length, and it needs no chain-of-thought training data.
- **Reported results:** a 3.5B-parameter proof-of-concept trained on 800B tokens improves on reasoning benchmarks, sometimes dramatically, as iterations increase, up to compute equivalent to a **50B-parameter** model.
- **Caveats:** one proof-of-concept model. Recurrent depth makes each token slower, and hidden-state reasoning can't be inspected.
- **Links:** [Scaling up Test-Time Compute with Latent Reasoning: A Recurrent Depth Approach (arXiv 2502.05171)](https://arxiv.org/abs/2502.05171)
- **Related lessons:** Gen AI › [Scaling laws (inference-time scaling)](../01-llm-foundations/06_scaling_laws_and_emergence.ipynb); frontier digest [Reasoning and test-time compute](reasoning_and_test_time_compute.md).

### CoCoMix — mixing continuous concepts into pre-training

- **Paper date:** 2025-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR and academic collaborators.
- **Problem:** next-token prediction teaches high-level ideas only indirectly, through token-level perplexity.
- **Idea, in plain words:** take a **sparse autoencoder** (a tool from interpretability research that splits a model's hidden states into many mostly-inactive "concept" features) trained on a pre-trained model. While a new model is being pre-trained, it must also **predict which concepts are active**. The predicted concept vector is then **mixed into the hidden state**, interleaved with the token representations. Next-token prediction stays; concepts are an extra signal.
- **Why it matters:** a middle road between token and concept models. It also gives a handle for steering: you can inspect or edit the predicted concepts.
- **Reported results:** across language-modelling and downstream reasoning benchmarks, the authors report **better sample efficiency** than standard next-token prediction, knowledge distillation and inserting "pause tokens". They also report that concept prediction and interleaving both matter.
- **Caveats:** results are at research scale and depend on the quality of the sparse autoencoder's concepts.
- **Links:** [LLM Pretraining with Continuous Concepts (arXiv 2502.08524)](https://arxiv.org/abs/2502.08524)
- **Related lessons:** Gen AI › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb).

### LLaDA — a large language model built on diffusion

- **Paper date:** 2025-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Renmin University of China (Gaoling School of AI) and Ant Group.
- **Problem:** is autoregression really necessary for LLM abilities such as in-context learning and instruction following?
- **Idea, in plain words:** **masked diffusion** for text. In training, hide a random fraction of the tokens (anywhere from none to all) and train a transformer **without a causal mask** to fill them all in. To generate, start from a fully masked answer and unmask it over several steps, re-masking the least confident guesses. It's the text version of the "denoise step by step" idea from image diffusion ([diffusion from scratch](../08-image-generation/02_diffusion_from_scratch.ipynb)), and of MaskGIT's parallel unmasking ([autoregressive and unified image generation](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb)).
- **Why it matters:** the first diffusion LM trained from scratch at 8B scale with the standard pre-training and SFT recipe. It made "diffusion LLM" a serious alternative rather than a curiosity.
- **Reported results:** LLaDA 8B is **competitive with LLaMA3 8B** at in-context learning, follows instructions after SFT, and beats GPT-4o on a "reversal" poem-completion task (completing the previous line given the next). The authors' own autoregressive baselines perform comparably.
- **Caveats:** sampling quality falls as the number of denoising steps drops, and each step processes the whole sequence, so speed gains are not automatic. Later open models such as [Dream 7B: Diffusion Large Language Models (arXiv 2508.15487)](https://arxiv.org/abs/2508.15487) start from an autoregressive model's weights instead of from scratch.
- **Links:** [Large Language Diffusion Models (arXiv 2502.09992)](https://arxiv.org/abs/2502.09992) · [project page](https://ml-gsai.github.io/LLaDA-demo/)
- **Related lessons:** Gen AI › [Diffusion from scratch](../08-image-generation/02_diffusion_from_scratch.ipynb); [BERT and encoder models (masked language modelling)](../02-architectures/02_bert_and_encoder_models.ipynb).

### Gemini Diffusion — a frontier lab's experimental text diffusion model

- **Date:** 2025-05 (announced at Google I/O) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** autoregressive decoding sets a hard limit on latency. Can diffusion make a production-quality model much faster?
- **Idea, in plain words:** generate **whole blocks of tokens at once** from noise, refining them over a few steps. Because earlier tokens aren't frozen, the model can correct its own mistakes along the way, which Google presents as useful for editing, maths and code.
- **Why it matters:** the first diffusion LM from a frontier lab, and the research line behind DiffusionGemma (2026).
- **Reported results (Google's page):** about **1,479 tokens/s** sampling speed, excluding an average 0.84 s overhead. Compared with Gemini 2.0 Flash-Lite: HumanEval 89.6 % vs 90.2 %, LiveCodeBench v6 30.9 % vs 28.5 %, but GPQA Diamond 40.4 % vs 56.5 % and Global MMLU (Lite) 69.1 % vs 79.0 %.
- **Caveats:** an experimental demo, not a released model. On knowledge and science questions it trails the small autoregressive model it is compared with.
- **Links:** [announcement](https://blog.google/technology/google-deepmind/gemini-diffusion/) · [model page](https://deepmind.google/models/gemini-diffusion/)
- **Related lessons:** Gen AI › [Inference fundamentals (why decoding is slow)](../04-inference-and-serving/01_inference_fundamentals.ipynb).

### Mercury — diffusion language models as a commercial product

- **Paper date:** 2025-06 (technical report) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Inception Labs, a start-up; the senior authors are the diffusion researchers Stefano Ermon, Aditya Grover and Volodymyr Kuleshov.
- **Problem:** coding assistants and voice agents need answers in well under a second, and autoregressive decoding is memory-bound and sequential.
- **Idea, in plain words:** a transformer trained to **predict many tokens in parallel** with a diffusion objective, then refined over a few steps. The first models, **Mercury Coder Mini and Small**, target code.
- **Why it matters:** the first diffusion LLMs sold through an API at commercial scale, which made diffusion decoding a practical option.
- **Reported results:** **1,109 and 737 tokens/s** on NVIDIA H100 GPUs for Mercury Coder Mini and Small; Inception cites these as measured by Artificial Analysis. The authors report up to 10× higher throughput than speed-optimised frontier models on average at comparable quality, and second place for quality on Copilot Arena at the time. Rival results followed: ByteDance's [Seed Diffusion: A Large-Scale Diffusion Language Model with High-Speed Inference (arXiv 2508.02193)](https://arxiv.org/abs/2508.02193) reports 2,146 tokens/s on H20 GPUs on code benchmarks.
- **Later releases:** **Mercury 2**, a reasoning diffusion model with a 128K context. Inception reports 1,009 tokens/s on NVIDIA Blackwell GPUs and "competitive" quality, without naming benchmarks. Its launch date, February 2026, is reported by press coverage; Inception's page shows only a later site date. By November 2026 Inception's site lists **Mercury 3** as its newest model, with no release details.
- **Caveats:** vendor numbers. Speed comparisons depend on hardware, batch size and which "speed-optimised" models are chosen, and the closed models' architecture details are not published.
- **Links:** [Mercury: Ultra-Fast Language Models Based on Diffusion (arXiv 2506.17298)](https://arxiv.org/abs/2506.17298) · [Introducing Mercury 2](https://www.inceptionlabs.ai/blog/introducing-mercury-2)
- **Related lessons:** Gen AI › [Speculative decoding (other routes to parallel decoding)](../04-inference-and-serving/04_speculative_decoding.ipynb).

### HRM (Hierarchical Reasoning Model) — a small two-speed recurrent reasoner

- **Paper date:** 2025-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Sapient Intelligence, with academic co-authors.
- **Problem:** chain-of-thought reasoning in LLMs needs huge models, lots of data and long, slow outputs. Some puzzles need deep computation but no language at all.
- **Idea, in plain words:** two small recurrent modules inspired by the brain's different timescales. A **slow high-level module** plans; a **fast low-level module** does detailed work for several steps under each plan step. The whole loop runs inside one forward pass, with no chain of thought, no pre-training and only about 1,000 training examples per task.
- **Why it matters:** it showed that tiny, task-trained recurrent models can solve puzzles (Sudoku, mazes, ARC) where large LLMs fail, and it sparked a wave of follow-up work, including TRM below.
- **Reported results:** **27M parameters**; near-perfect accuracy on hard Sudoku puzzles and optimal paths in large mazes; better than much larger models on ARC-AGI. Independent check: the ARC Prize team verified **32 % on ARC-AGI-1** (semi-private set, against the paper's 41 % on the public evaluation set) and 2 % on ARC-AGI-2.
- **Caveats:** the ARC Prize ablations found that the **hierarchical architecture mattered little**: a plain transformer of similar size came within about 5 points. The **outer refinement loop** and heavy data augmentation drove most of the gains. These are puzzle-specific models, not language models.
- **Links:** [Hierarchical Reasoning Model (arXiv 2506.21734)](https://arxiv.org/abs/2506.21734) · [code](https://github.com/sapientinc/HRM) · [ARC Prize analysis](https://arcprize.org/blog/hrm-analysis)
- **Related lessons:** Deep learning › [Recurrent neural networks](../../06-deep-learning/12_recurrent_neural_networks.ipynb); frontier digest [Reasoning and test-time compute](reasoning_and_test_time_compute.md).

### TRM (Tiny Recursive Model) — less is more for recursive reasoning

- **Paper date:** 2025-10 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Alexia Jolicoeur-Martineau (Samsung SAIL Montréal).
- **Problem:** HRM works, but it is complicated (two networks, a biological story, a fixed-point gradient approximation), and it's unclear which parts matter.
- **Idea, in plain words:** keep only **one tiny network with two layers**. It repeatedly updates a latent "scratchpad" from the question and its current answer, then improves the answer from the scratchpad, many times over. Every improvement step gets supervision, so the model learns to fix its own previous answer.
- **Why it matters:** a much simpler recipe that generalises better than HRM. It's a strong data point that *recursion depth*, not parameter count, can carry hard reasoning on small structured problems.
- **Reported results:** with **7M parameters**, 45 % test accuracy on ARC-AGI-1 and 8 % on ARC-AGI-2. The author reports this is higher than most LLMs (e.g. DeepSeek-R1, o3-mini, Gemini 2.5 Pro) with under 0.01 % of their parameters.
- **Caveats:** trained per task on small puzzle data sets with heavy augmentation. The ARC numbers are the author's evaluation, and the LLM comparisons are taken from other sources, not run in the same setting.
- **Links:** [Less is More: Recursive Reasoning with Tiny Networks (arXiv 2510.04871)](https://arxiv.org/abs/2510.04871) · [code](https://github.com/SamsungSAILMontreal/TinyRecursiveModels)
- **Related lessons:** frontier digest [Reasoning and test-time compute](reasoning_and_test_time_compute.md).

### CALM (Continuous Autoregressive Language Models) — next-vector prediction

- **Paper date:** 2025-10 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** WeChat AI (Tencent) and Tsinghua University.
- **Problem:** each generation step carries only one token's worth of information. The authors argue the next scaling axis is the **"semantic bandwidth"** of each step.
- **Idea, in plain words:**
  - An **autoencoder** compresses a chunk of **K tokens into one continuous vector** and reconstructs the tokens from it almost perfectly.
  - A transformer then predicts the **next vector** instead of the next token, so it needs K times fewer steps.
  - Without a vocabulary there are no probabilities to read off, so the paper builds a **likelihood-free toolkit**: an energy-based generative head, a new metric (**BrierLM**, estimated from samples instead of perplexity), and temperature sampling done by rejection sampling.
- **Why it matters:** it turns "bigger units" into a general method for any text rather than sentence-specific embeddings (as in LCM), and it's a clean bridge between language modelling and continuous generative modelling.
- **Reported results:** with K = 4, the autoencoder reconstructs tokens with over 99.9 % accuracy. **CALM-M (371M parameters)** reaches a BrierLM score comparable to a 281M-parameter Transformer baseline (5.72 vs 6.05) with about **44 % fewer training FLOPs and 34 % fewer inference FLOPs**, autoencoder included.
- **Caveats:** small models (up to 1.8B) and a new metric, so results are hard to compare with standard benchmarks. At equal parameter count a standard transformer is still better; the gain is in compute.
- **Links:** [Continuous Autoregressive Language Models (arXiv 2510.27688)](https://arxiv.org/abs/2510.27688) · [code](https://github.com/shaochenze/calm)
- **Related lessons:** Deep learning › [Autoencoders and VAEs](../../06-deep-learning/17_autoencoders_and_vaes.ipynb); Gen AI › [Decoding and sampling](../01-llm-foundations/05_decoding_and_sampling.ipynb).

### LLaDA2.0 — diffusion LLMs converted from autoregressive models, up to 100B

- **Paper date:** 2025-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Ant Group (inclusionAI) and academic collaborators.
- **Problem:** training a large diffusion LM from scratch is expensive and throws away everything existing autoregressive models already know.
- **Idea, in plain words:** **convert** a pre-trained autoregressive model into a diffusion model in three phases:
  1. **Warm-up:** block diffusion with blocks that grow step by step. Block diffusion generates the text block by block, left to right, and denoises the tokens *inside* each block in parallel.
  2. **Stable:** large-scale diffusion over the full sequence.
  3. **Decay:** back to small blocks, which keeps the KV cache usable and generation fast.

  SFT and DPO post-training follow. The block idea comes from [Block Diffusion: Interpolating Between Autoregressive and Diffusion Language Models (arXiv 2503.09573)](https://arxiv.org/abs/2503.09573).
- **Why it matters:** "convert, don't retrain" makes diffusion LMs cheap to build from strong open models, and block-wise generation is the design later used by DiffusionGemma.
- **Reported results:** two open instruction-tuned MoE models: **LLaDA2.0-mini (16B)** and **LLaDA2.0-flash (100B total, 6.1B active per its model card)**, released under Apache 2.0. The authors report strong performance and efficiency at this scale.
- **Caveats:** the comparisons are the authors' own benchmark tables.
- **Links:** [LLaDA2.0: Scaling Up Diffusion Language Models to 100B (arXiv 2512.15745)](https://arxiv.org/abs/2512.15745) · [model card](https://huggingface.co/inclusionAI/LLaDA2.0-flash)
- **Related lessons:** Gen AI › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb); [Inference fundamentals (KV cache)](../04-inference-and-serving/01_inference_fundamentals.ipynb).

### DiffusionGemma — an open diffusion model from a frontier lab

- **Date:** 2026-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** local and on-device use (one GPU, one user) is where token-by-token decoding wastes most hardware: the GPU waits on memory for every single token.
- **Idea, in plain words:** build on the Gemma 4 mixture-of-experts architecture and the Gemini Diffusion research. Generate **blocks of 256 tokens** in parallel with **bidirectional attention**. Start from a "canvas" of placeholder tokens, refine it over several passes, lock in confident tokens and use them as context for the rest.
- **Why it matters:** the first open-weight diffusion LM from a frontier lab, released with standard tooling (Hugging Face Transformers, vLLM, MLX).
- **Reported results (Google's announcement):** 26B total parameters, **3.8B active**, Apache 2.0. Up to **4× faster** token output on dedicated GPUs: over 1,000 tokens/s on one H100 and over 700 tokens/s on an RTX 5090. The gain is largest at low-to-medium batch sizes.
- **Caveats:** Google says output quality is **lower than standard Gemma 4** and recommends Gemma 4 where quality matters most. It also notes that diffusion brings diminishing returns, and can raise costs, in high-throughput cloud serving, where batching already keeps GPUs busy. The post doesn't state the baseline behind the "4×".
- **Links:** [DiffusionGemma: 4x faster text generation](https://blog.google/innovation-and-ai/technology/developers-tools/diffusion-gemma-faster-text-generation/) · [model card](https://ai.google.dev/gemma/docs/diffusiongemma/model_card)
- **Related lessons:** Gen AI › [Serving systems (batching)](../04-inference-and-serving/03_serving_systems.ipynb).

### NCM (Next-Concept Modeling) — coarse-to-fine text generation, all codes of a level at once

- **Paper date:** 2026-10 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Stanford University (Christopher Ré's Hazy Research group; code under HazyResearch) and Together AI.
- **Problem:** diffusion LMs promise parallel generation, but they degrade quickly with fewer sampling steps, process the full sequence at every step, and need many passes over the data set to train well.
- **Idea, in plain words:** borrow **next-scale prediction** from image generation (VAR, which draws a 1×1 image, then 2×2, then 4×4 and so on).
  1. **Tokenizer:** a **multi-scale residual VQ-VAE** encodes a text into a hierarchy of discrete codes. The first level is a short, coarse summary; each later level is longer and encodes what the previous levels missed (the residual). The last level has the text's full length.
  2. **Generator:** a transformer generates **one level at a time**, predicting **all codes within a level in parallel**, conditioned on everything coarser. Generation therefore takes K steps (the number of levels, e.g. 12) instead of one per token or one full-sequence pass per denoising step.

  Text has no natural "downsampling" (unlike shrinking an image), so the coarse levels have to be learned.
- **Why it matters:** it carries the most successful idea of autoregressive *image* generation back to text, and it competes with diffusion LMs on their main selling point, speed.
- **Reported results (generators of about 100M parameters):**
  - **LM1B:** better generative perplexity than the strongest diffusion baseline while running about **21× faster** (end to end on one H100).
  - **OpenWebText:** competitive with the strongest diffusion LM at about **10× faster**.
  - **XSum summarisation:** matches its ROUGE-L at about **31× faster**.
  - **Sudoku:** beats autoregressive and diffusion baselines at every difficulty with fewer function evaluations (99.5 / 96.5 / 86.1 % solved on easy / medium / hard).
- **Caveats (the authors'):**
  - Small scale (main generators about 100M parameters, a scaling study up to 725M).
  - A fixed hierarchy, so even short outputs go through every level.
  - A separately trained tokenizer that doesn't reconstruct text perfectly.
  - Occasional artefacts at the transitions between levels.

  A preprint, not yet peer-reviewed as of December 2026.
- **Links:** [Next-Concept Modeling: Fast, Parallel Coarse-to-Fine Text Generation (arXiv 2610.14162)](https://arxiv.org/abs/2610.14162) · [code](https://github.com/HazyResearch/ncm)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (VAR, section 4)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb); Speech and audio › [residual vector quantisation](../09-multimodal-and-world-models/04_speech_and_audio.ipynb).

## How to keep this digest current

1. Watch for new diffusion and latent-reasoning LMs on arXiv (e.g. search `"diffusion language model"` or `"latent reasoning"`), and check the official pages of the labs above (Google DeepMind, Inception, inclusionAI on Hugging Face, Meta FAIR).
2. Append a new entry at the bottom using the [entry template](../../tools/templates/frontier_entry.md). Quote numbers only from the paper, model card or official announcement, and mark dates that only press coverage reports.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`. The link checker confirms every arXiv ID matches its title.
