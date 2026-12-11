# Training and optimizers — a dated digest of optimizers, low-precision training, data curation and schedules, 2017–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every entry checked against its arXiv abstract, official post or technical report) · Index: [frontier log](README.md)

Pretraining a frontier model costs tens of millions of GPU-hours, so any trick that reaches the same loss with less compute is worth a great deal. This digest follows four levers:
- **The optimizer:** the rule that turns gradients into weight updates. AdamW has been the default since 2017; Muon is its most serious challenger.
- **Number formats:** from BF16 to FP8 to 4-bit floating point. Fewer bits mean faster matrix multiplications and less memory, if training stays stable.
- **Data:** better filtering, mixing and rephrasing of web text. Often the cheapest gain of all.
- **Schedules and scaling laws:** how the learning rate should change over a run, and how to split compute between model size, data and precision.

Each entry gives the problem, the idea in plain words, why it matters, the authors' own numbers (reported, not independently verified) and links. Oldest entries come first. The lesson [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) builds the data pipeline and number formats from scratch, and the deep-learning lesson [Optimizers](../../06-deep-learning/05_optimizers.ipynb) builds SGD, momentum and Adam.

## Timeline

```mermaid
timeline
    title Training and optimizer milestones
    2017-11 : AdamW - decoupled weight decay
    2023-02 : Lion - an optimizer found by program search
    2023-05 : DoReMi - learned data mixtures : Data-constrained scaling laws
    2023-06 : phi-1 - textbook-quality and synthetic data
    2024-01 : WRAP - rephrasing the web
    2024-04 : Warmup-stable-decay schedule
    2024-06 : DCLM : FineWeb and FineWeb-Edu
    2024-09 : SOAP - Shampoo with Adam
    2024-12 : Muon : DeepSeek-V3 trains in FP8
    2025-02 : Moonlight - Muon at scale : MXFP4 training
    2025-07 : Kimi K2 - MuonClip, 15.5T tokens without loss spikes
    2025-09 : NVFP4 pretraining : Optimizer benchmark - smaller gains at scale
    2026-06 : Nemotron 3 Ultra - 20T tokens in NVFP4
    2026-11 : Muon versus AdamW after fine-tuning
```

How the number formats used for the bulk of training arithmetic have shrunk:

```mermaid
flowchart LR
    A["FP32<br/>early deep learning"] --> B["FP16 and BF16 mixed precision<br/>standard by 2020"]
    B --> C["FP8 with fine-grained scaling<br/>DeepSeek-V3, Nemotron-H (2024-2025)"]
    C --> D["4-bit block formats MXFP4 and NVFP4<br/>research 2025, production runs 2026"]
```

## Entries

### AdamW — the baseline everything is compared with

- **Paper date:** 2017-11 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** University of Freiburg (Loshchilov and Hutter)
- **Problem:** with plain SGD, L2 regularisation and weight decay are the same thing. With adaptive optimizers like Adam, they are not: the L2 gradient gets divided by Adam's per-parameter scale, so heavily updated weights are barely regularised.
- **Idea, in plain words:** **decouple** weight decay from the gradient step. Take the Adam step on the loss, then shrink every weight by a small fixed fraction, separately. The decay then does what its name says, and its best value no longer depends on the learning rate.
- **Why it matters:** AdamW became the default optimizer for transformers: almost every LLM from GPT-3 to Llama trains with it. Every new optimizer claim is a claim against a well-tuned AdamW.
- **Reported results (authors' claims):** decoupling makes the best weight decay independent of the learning rate, for both SGD and Adam. It substantially improves Adam's generalisation, letting it compete with SGD with momentum on image classification.
- **Caveats:** AdamW stores two extra numbers per parameter (first and second moments), a large memory cost at LLM scale. That cost motivates Lion, Adafactor and Muon.
- **Links:** [Decoupled Weight Decay Regularization (arXiv 1711.05101)](https://arxiv.org/abs/1711.05101)
- **Related lessons:** Deep learning › [Optimizers](../../06-deep-learning/05_optimizers.ipynb); [Regularization and normalization](../../06-deep-learning/07_regularization_and_normalization.ipynb).

### Lion — an optimizer discovered by program search

- **Paper date:** 2023-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google and UCLA (Chen et al.)
- **Problem:** optimizers are designed by hand. Could a search over *programs* find a better one?
- **Idea, in plain words:** search a space of small update programs, then simplify the winner. The result, **Lion** (EvoLved Sign Momentum), keeps only a momentum vector and moves every parameter by the same step size in the direction of the **sign** of an interpolated momentum. Because only the sign is used, every update has the same magnitude per parameter, and there is no second-moment buffer.
- **Why it matters:** half of Adam's optimizer-state memory, and a widely tried alternative. It also showed that sign-based updates, which ignore gradient magnitudes, can work at scale.
- **Reported results (authors' claims):** up to +2 % ImageNet accuracy for ViT, and up to 5× less pre-training compute on JFT. 88.3 % zero-shot ImageNet accuracy in vision-language contrastive learning. Gains on diffusion models, with similar or better results on language modelling.
- **Caveats:** Lion needs a smaller learning rate and larger weight decay than AdamW, and its language-model gains were modest. It did not displace AdamW for LLM pretraining.
- **Links:** [Symbolic Discovery of Optimization Algorithms (arXiv 2302.06675)](https://arxiv.org/abs/2302.06675)
- **Related lessons:** Deep learning › [Optimizers](../../06-deep-learning/05_optimizers.ipynb).

### DoReMi and RegMix — choosing the data mixture with small models

- **Paper date:** 2023-05 (DoReMi); 2024-07 (RegMix) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google and Stanford (Xie et al., DoReMi); Sea AI Lab and collaborators (Liu et al., RegMix)
- **Problem:** a pretraining corpus mixes sources: web, books, code, Wikipedia, papers. The proportions matter a lot, but trying mixtures on the full-size model is unaffordable, so they were set by hand.
- **Idea, in plain words:** decide the recipe on small models, then cook the big batch.
  - **DoReMi** trains a small proxy model with a robust objective that up-weights the domains where it lags a reference model most, and uses the resulting domain weights for the large model.
  - **RegMix** trains hundreds of *tiny* models on random mixtures, fits a regression from mixture to performance, and picks the mixture the regression predicts is best.
- **Why it matters:** data mixing became an optimisation problem instead of guesswork, and "decide on small proxies, train once at scale" is now standard practice.
- **Reported results (authors' claims):**
  - **DoReMi:** a 280M proxy sets the weights for an 8B model. On The Pile it improves perplexity in every domain and raises average few-shot accuracy by 6.5 points, reaching baseline accuracy with 2.6× fewer steps.
  - **RegMix:** 512 models of 1M parameters choose the mixture for a 1B model trained on 25B tokens, which ranks best among 64 candidate mixtures. It matches or beats DoReMi with 10 % of the compute.
- **Caveats:** a mixture that is best for small models is not guaranteed to be best at scale or for a specific downstream use. Domain labels themselves are coarse.
- **Links:** [DoReMi: Optimizing Data Mixtures Speeds Up Language Model Pretraining (arXiv 2305.10429)](https://arxiv.org/abs/2305.10429) · [RegMix: Data Mixture as Regression for Language Model Pre-training (arXiv 2407.01492)](https://arxiv.org/abs/2407.01492)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) (mixture weights and epochs per source).

### Scaling-law updates — repeated data, over-training and precision

- **Paper date:** 2023-05 (data-constrained); 2024-11 (precision) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Hugging Face, Harvard and collaborators (Muennighoff et al.); Harvard, Stanford, MIT, Databricks and CMU (Kumar et al.)
- **Problem:** the Chinchilla rule (about 20 training tokens per parameter) assumes unlimited unique data, ignores inference cost and ignores number formats. All three assumptions have broken.
- **Idea, in plain words:**
  - **Repeated data (Muennighoff et al.):** when unique text runs out, how much is a second, third or fifth pass over the same data worth? The authors fit a scaling law in which repeated tokens are worth progressively less.
  - **Over-training:** because a model is trained once but served billions of times, labs train *smaller* models on *far more* tokens than Chinchilla suggests. Llama 3's 8B model, for example, was trained on about 15T tokens.
  - **Precision (Kumar et al.):** training in lower precision behaves like having fewer "effective parameters". The authors fold bit width into the scaling law.
- **Why it matters:** these updates explain three 2024–2026 facts. Labs reuse their best data for several epochs. Small models are trained on trillions of tokens. And heavily over-trained models suffer more from post-training quantisation.
- **Reported results (authors' claims):**
  - Up to about **4 epochs** of repeated data give negligible change in loss compared with unique data; beyond that, the value of more compute decays towards zero.
  - Post-training quantisation degrades a model **more the more data it was trained on**, to the point where more pretraining data can become harmful if the model will be quantised. Training larger models in lower precision may be compute-optimal.
- **Caveats:** the precision laws were fitted on models up to 1.7B parameters and 26B tokens. Extrapolating to frontier scale is an assumption.
- **Links:** [Scaling Data-Constrained Language Models (arXiv 2305.16264)](https://arxiv.org/abs/2305.16264) · [Scaling Laws for Precision (arXiv 2411.04330)](https://arxiv.org/abs/2411.04330) · [The Llama 3 Herd of Models (arXiv 2407.21783)](https://arxiv.org/abs/2407.21783)
- **Related lessons:** Gen AI › Foundations › [Scaling laws and emergence](../01-llm-foundations/06_scaling_laws_and_emergence.ipynb); Inference › [Quantization](../04-inference-and-serving/02_quantization.ipynb).

### phi-1 → WRAP → Nemotron-CC — synthetic and rephrased training data

- **Paper date:** 2023-06 (phi-1); 2024-01 (WRAP); 2024-12 (Nemotron-CC) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Microsoft Research (phi-1); Apple and CMU (WRAP); NVIDIA (Nemotron-CC)
- **Problem:** web text is noisy, and high-quality text is running out. Aggressive quality filters keep only about a tenth of the web, too little for 15T-token training runs.
- **Idea, in plain words:**
  - **phi-1:** train a small code model on "textbook-quality" web data plus **synthetic textbooks and exercises** written by GPT-3.5.
  - **WRAP:** take ordinary web documents and have an instruction-tuned model **rephrase** them, "like Wikipedia" or as question–answer pairs. Train on real and rephrased text together. It's the same knowledge, presented in a cleaner form.
  - **Nemotron-CC:** combine classifier ensembles, synthetic rephrasing and fewer heuristic filters, so the corpus stays both good *and* large.
- **Why it matters:** synthetic and rephrased data is now a standard part of pretraining mixtures, not just of fine-tuning. "Data quality beats data quantity" became an industry slogan.
- **Reported results (authors' claims):**
  - **phi-1:** 1.3B parameters, 7B tokens of data, trained in 4 days on 8 A100s; 50.6 % pass@1 on HumanEval.
  - **WRAP:** about 3× faster pre-training on C4, and more than 10 % better perplexity at equal compute.
  - **Nemotron-CC:** an 8B model trained for 15T tokens (7.2T from this dataset) beats Llama 3.1 8B by 5 points on MMLU.
- **Caveats:** synthetic data inherits the generator's errors and biases. Benchmark-like problems can leak into generated "textbooks"; the phi-1 authors ran extra checks for overlap between their synthetic exercises and HumanEval. Rephrasing costs inference compute.
- **Links:** [Textbooks Are All You Need (arXiv 2306.11644)](https://arxiv.org/abs/2306.11644) · [Rephrasing the Web: A Recipe for Compute and Data-Efficient Language Modeling (arXiv 2401.16380)](https://arxiv.org/abs/2401.16380) · [Nemotron-CC: Transforming Common Crawl into a Refined Long-Horizon Pretraining Dataset (arXiv 2412.02595)](https://arxiv.org/abs/2412.02595)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb); [Distillation and compression](../03-training-and-alignment/07_distillation_and_compression.ipynb).

### Warmup-stable-decay (WSD) — learning-rate schedules without a fixed end date

- **Paper date:** 2024-04 (MiniCPM); 2024-05 (Hägele et al.) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Tsinghua University and ModelBest (MiniCPM); EPFL and Hugging Face (Hägele et al.)
- **Problem:** the standard **cosine** schedule lowers the learning rate along a curve that must know the total training length in advance. To compare training lengths, or to keep training later, you must restart from scratch.
- **Idea, in plain words:** three phases.
  1. **Warm up** briefly.
  2. Hold the learning rate **constant** for most of training.
  3. **Decay** ("cool down", "anneal") quickly over the last stretch, often 10–20 % of the run.

  You can branch a cooldown off any checkpoint of the constant phase, so one long run yields models for many training lengths. Labs often switch to their highest-quality data during the decay phase.
- **Why it matters:** scaling-law studies become much cheaper, and continued pretraining becomes simple. WSD is now common in open technical reports; for example, NVIDIA's Nemotron 3 Ultra report describes a warmup-stable-decay schedule.
- **Reported results (authors' claims):** MiniCPM's 1.2B and 2.4B models perform on par with 7B–13B models, and WSD lets the authors study data–model scaling without retraining along both axes. Hägele et al. find constant learning rate plus cooldown scales as predictably as cosine, and that weight averaging improves models along the way at no extra cost.
- **Caveats:** the length and shape of the cooldown matter, and the loss drops sharply during it, so comparisons must use cooled-down checkpoints.
- **Links:** [MiniCPM: Unveiling the Potential of Small Language Models with Scalable Training Strategies (arXiv 2404.06395)](https://arxiv.org/abs/2404.06395) · [Scaling Laws and Compute-Optimal Training Beyond Fixed Training Durations (arXiv 2405.18392)](https://arxiv.org/abs/2405.18392)
- **Related lessons:** Deep learning › [Training dynamics](../../06-deep-learning/06_training_dynamics.ipynb) (learning-rate schedules); Gen AI › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb).

### DCLM — a controlled benchmark for training data

- **Paper date:** 2024-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** a large collaboration including the University of Washington, Apple, Toyota Research Institute and others (Li et al.)
- **Problem:** data curation papers each used different models, budgets and evaluations, so nobody could tell which filtering ideas actually help.
- **Idea, in plain words:** fix the model, the training recipe and 53 evaluations, and let participants compete *only* on the data. It's a benchmark where the dataset is the entry. The organisers provide a 240T-token Common Crawl pool and scales from 412M to 7B parameters.
- **Why it matters:** its main finding is that **model-based filtering** (a small classifier that scores how "high quality" each document looks) is the key ingredient. Its DCLM-Baseline became a standard open pretraining set.
- **Reported results (authors' claims):** a 7B model trained from scratch on 2.6T tokens of DCLM-Baseline reaches 64 % 5-shot on MMLU. That is 6.6 points above MAP-Neo, the previous best open-data model, with 40 % less compute.
- **Caveats:** aggressive filtering discards about 90 % of the data, which is a problem for very long training runs (Nemotron-CC's motivation above). Filtering towards benchmark-like text risks optimising for the benchmarks.
- **Links:** [DataComp-LM: In search of the next generation of training sets for language models (arXiv 2406.11794)](https://arxiv.org/abs/2406.11794)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) (heuristic quality filters).

### FineWeb and FineWeb-Edu — an open, documented 15T-token web corpus

- **Paper date:** 2024-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Hugging Face (Penedo et al.)
- **Problem:** the pretraining sets of leading open models (Llama 3, Mixtral) were not public, and very little was known about how they were built.
- **Idea, in plain words:** build a 15T-token dataset from 96 Common Crawl snapshots, and **ablate every design choice** (text extraction, filtering, deduplication) by training small models. **FineWeb-Edu** then keeps only documents that a classifier, trained on LLM-generated "educational value" ratings, scores highly.
- **Why it matters:** it is the default open pretraining corpus for research and many small models. It also showed that per-snapshot deduplication can beat global deduplication, and that an LLM-labelled quality classifier is a cheap, strong filter.
- **Reported results (authors' claims):** models trained on FineWeb outperform those trained on other open pretraining datasets. FineWeb-Edu (1.3T tokens) gives dramatically better results on knowledge- and reasoning-heavy benchmarks such as MMLU and ARC.
- **Caveats:** educational filtering helps knowledge benchmarks most, and may under-represent other useful text (conversation, fiction, code). English only in the original release.
- **Links:** [The FineWeb Datasets: Decanting the Web for the Finest Text Data at Scale (arXiv 2406.17557)](https://arxiv.org/abs/2406.17557) · [FineWeb dataset card](https://huggingface.co/datasets/HuggingFaceFW/fineweb)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) (MinHash deduplication).

### Shampoo and SOAP — matrix preconditioning becomes practical

- **Paper date:** 2024-09 (SOAP); 2025-02 (AlgoPerf analysis) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Harvard and collaborators (Vyas et al., SOAP); MLCommons AlgoPerf working group (competition analysis)
- **Problem:** Adam scales each parameter separately (a diagonal preconditioner) and ignores how parameters in a weight matrix interact. **Shampoo** uses full matrix preconditioners for each layer's rows and columns, which is more powerful but expensive and has more hyper-parameters.
- **Idea, in plain words:** the SOAP authors prove Shampoo is equivalent to running Adafactor (a memory-light Adam) in a **rotated coordinate system**, the eigenbasis of Shampoo's preconditioner. So run **Adam in that rotated basis**, and update the rotation only occasionally. It's Adam with one extra hyper-parameter (how often to update the rotation).
- **Why it matters:** non-diagonal ("matrix") optimizers proved they can win on wall-clock time, not just per step. In the first **AlgoPerf** training-algorithms competition, a Distributed Shampoo submission won the external-tuning track.
- **Reported results (authors' claims):** on 360M and 660M language models with large batches, SOAP needs over 40 % fewer iterations and over 35 % less wall-clock time than AdamW, about 20 % better than Shampoo on both.
- **Caveats:** results are at small model scale, and the extra matrix operations are harder to distribute. See the optimizer reality check below.
- **Links:** [SOAP: Improving and Stabilizing Shampoo using Adam (arXiv 2409.11321)](https://arxiv.org/abs/2409.11321) · [Accelerating Neural Network Training: An Analysis of the AlgoPerf Competition (arXiv 2502.15015)](https://arxiv.org/abs/2502.15015)
- **Related lessons:** Deep learning › [Optimizers](../../06-deep-learning/05_optimizers.ipynb).

### Muon — orthogonalised momentum for weight matrices

- **Date:** 2024-12 (blog post, 2024-12-08) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Keller Jordan and collaborators (the NanoGPT "speedrun" community)
- **Problem:** for a weight *matrix*, SGD-momentum and Adam updates tend to be dominated by a few directions; most directions in the matrix barely change.
- **Idea, in plain words:** compute the usual momentum update for each 2-D weight matrix, then **orthogonalise** it with a few cheap Newton–Schulz iterations. Roughly, keep the update's directions but set all of its singular values to about 1, so every direction moves by a similar amount. Embeddings, output layers and scalar or vector parameters (norm gains, biases) still use AdamW.
- **Why it matters:** it began as a speedrun trick and within a year became the first optimizer since AdamW used to pretrain frontier models (next entry).
- **Reported results (author's claims):** a CIFAR-10 speed record (94 % accuracy in 2.6 A100-seconds, down from 3.3), and a 1.35× speedup on the NanoGPT speedrun to 3.28 validation loss on FineWeb. The FLOP overhead is estimated below 1 % for typical language-model training.
- **Caveats:** the primary source is a blog post, not a peer-reviewed paper. Early results were at small scale. Distributed training needs the full momentum matrix for orthogonalisation, which adds communication.
- **Links:** [Muon: An optimizer for hidden layers in neural networks (Keller Jordan's blog)](https://kellerjordan.github.io/posts/muon/)
- **Related lessons:** Deep learning › [Optimizers](../../06-deep-learning/05_optimizers.ipynb).

### Low-precision training — FP8 in production, then 4-bit (MXFP4, NVFP4)

- **Paper date:** 2024-12 (FP8 in DeepSeek-V3); 2025-02 (MXFP4); 2025-05 (Quartet); 2025-09 (NVFP4); 2026-04 and 2026-06 (NVFP4 production runs) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** DeepSeek (FP8); Amazon and Cornell (MXFP4); ISTA and collaborators (Quartet); NVIDIA (NVFP4, Nemotron 3)
- **Problem:** matrix multiplications dominate training cost, and each halving of the bit width roughly doubles hardware throughput. But fewer bits mean larger rounding errors, and **outliers** (a few huge values) blow up the error of a shared scale.
- **Idea, in plain words:**
  - **FP8:** DeepSeek-V3 used fine-grained, block-wise scaling factors with higher-precision accumulation (details in the [DeepSeek digest](deepseek.md#deepseek-v3--frontier-quality-at-a-fraction-of-the-training-cost)). Nemotron-H also used an FP8 recipe.
  - **4-bit block formats:** MXFP4 and NVFP4 store a shared scale for each small block of values. Three tricks make training work:
    1. **Random Hadamard transforms** spread outliers across a block before quantising.
    2. **Stochastic rounding** makes gradient estimates unbiased: round up or down at random, in proportion to the distance.
    3. A few sensitive layers stay in higher precision.
- **Why it matters:** FP8 is now standard for large runs. In 2026, 4-bit pretraining moved from research to production: NVIDIA trained Nemotron 3 Super (25T tokens) and Nemotron 3 Ultra (20T tokens) in NVFP4.
- **Reported results (authors' claims):**
  - **MXFP4 (Amazon and Cornell):** near-lossless training of GPT models up to 6.7B parameters, with an estimated speedup of more than 1.3× over FP8 in backpropagation.
  - **Quartet:** fully FP4 linear layers are a competitive alternative to FP16 and FP8, with a low-precision scaling law to quantify the trade-off.
  - **NVFP4 (NVIDIA):** a 12B model trained on 10T tokens, the longest documented 4-bit run at the time, matching an FP8 baseline's loss and downstream accuracy.
- **Caveats:** the 4-bit results depend on new hardware (NVIDIA Blackwell) and careful recipes. The precision scaling laws above warn that low-precision effects grow with the number of training tokens.
- **Links:** [Training LLMs with MXFP4 (arXiv 2502.20586)](https://arxiv.org/abs/2502.20586) · [Quartet: Native FP4 Training Can Be Optimal for Large Language Models (arXiv 2505.14669)](https://arxiv.org/abs/2505.14669) · [Pretraining Large Language Models with NVFP4 (arXiv 2509.25149)](https://arxiv.org/abs/2509.25149) · [Nemotron 3 Super: Open, Efficient Mixture-of-Experts Hybrid Mamba-Transformer Model for Agentic Reasoning (arXiv 2604.12374)](https://arxiv.org/abs/2604.12374)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) (BF16 and FP8 bit layouts); Inference › [Quantization](../04-inference-and-serving/02_quantization.ipynb) (MXFP4 and NVFP4 formats).

### Muon at scale — Moonlight, Kimi K2's MuonClip, DeepSeek-V4

- **Paper date:** 2025-02 (Moonlight); 2025-07 (Kimi K2); 2026 (DeepSeek-V4) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Moonshot AI (Moonlight, Kimi K2); DeepSeek (V4)
- **Problem:** Muon's early wins were on small models. Does it scale to trillions of tokens, and does it stay stable?
- **Idea, in plain words:**
  - **Moonlight** adds two fixes: **weight decay** (the original Muon had none) and a per-parameter **update scale** that makes Muon's update size match AdamW's, so AdamW's learning rates and weight decay carry over without re-tuning.
  - **Kimi K2's MuonClip** adds **QK-clip**. When the attention logits (query·key scores) of a head grow beyond a threshold, it rescales that head's query and key weights. This stops the exploding attention logits that caused loss spikes.
  - **DeepSeek-V4** lists Muon among its core components (see the [DeepSeek digest](deepseek.md#deepseek-v4--million-token-context-made-routine)).
- **Why it matters:** two of the strongest open-weight model families now pretrain with Muon. That makes it the first credible successor to AdamW at frontier scale, and a likely interview question.
- **Reported results (authors' claims):**
  - **Moonlight:** scaling-law experiments show about **2× computational efficiency** compared with AdamW under compute-optimal training. Moonlight itself is a 3B-active, 16B-total MoE trained on 5.7T tokens.
  - **Kimi K2:** 1T total, 32B active parameters, pre-trained on **15.5T tokens with zero loss spikes** using MuonClip.
- **Caveats:** the 2× figure is the authors' own comparison. Independent benchmarks find smaller gains at larger scales, and a November 2026 study finds that AdamW can overtake Muon *after fine-tuning* when pretraining data is plentiful (next entry).
- **Links:** [Muon is Scalable for LLM Training (arXiv 2502.16982)](https://arxiv.org/abs/2502.16982) · [Kimi K2: Open Agentic Intelligence (arXiv 2507.20534)](https://arxiv.org/abs/2507.20534)
- **Related lessons:** Gen AI › Training › [Pretraining at scale](../03-training-and-alignment/01_pretraining_at_scale.ipynb) (loss spikes and their fixes); Architectures › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb).

### Optimizer reality checks — smaller speed-ups at scale, and a fine-tuning reversal

- **Paper date:** 2025-09 (Wen et al.); 2026-11 (fine-tuning gap) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Stanford University (Wen, Hall, Ma and Liang); the authors of "Pretraining Data Scale Reverses the Muon-AdamW Fine-Tuning Gap" (2026)
- **Problem:** new optimizers routinely claim 1.4–2× speed-ups over AdamW. Many comparisons tune the new method carefully and the baseline less, or compare checkpoints before training ends.
- **Idea, in plain words:**
  - **Wen et al.** benchmark ten optimizers fairly: each is tuned separately, at four model scales (0.1B–1.2B) and at 1–8× the Chinchilla data ratio, judged at the end of training.
  - **The 2026 study** asks a different question: after *fine-tuning*, which pretrained model is better? It finds that the answer depends on how much data was used in pretraining.
- **Why it matters:** a useful habit for reading optimizer papers, and for interviews. Ask whether the baseline was tuned, how large the models were, and whether the comparison was made at the end of training and after fine-tuning.
- **Reported results (authors' claims):**
  - **Wen et al.:** the fastest optimizers (Muon, SOAP) all use **matrix** preconditioners, but their speed-up over a well-tuned AdamW shrinks from about 1.4× at 0.1B parameters to about **1.1× at 1.2B**. Rankings can flip during training because of learning-rate decay.
  - **Fine-tuning gap (2026):** beyond a large enough pretraining data budget, **AdamW outperforms Muon after fine-tuning**, even though Muon reaches lower pretraining loss. The crossover comes at smaller token-to-parameter ratios as models grow.
- **Caveats:** both studies use models far smaller than frontier runs, which use Muon successfully at 1T parameters. The 2026 result is recent (November 2026) and not yet replicated.
- **Links:** [Fantastic Pretraining Optimizers and Where to Find Them (arXiv 2509.02046)](https://arxiv.org/abs/2509.02046) · [Pretraining Data Scale Reverses the Muon-AdamW Fine-Tuning Gap (arXiv 2611.03633)](https://arxiv.org/abs/2611.03633)
- **Related lessons:** Deep learning › [Optimizers](../../06-deep-learning/05_optimizers.ipynb); Gen AI › Training › [Supervised fine-tuning](../03-training-and-alignment/02_supervised_fine_tuning.ipynb).

## What to take away (as of December 2026)

- **AdamW is still the default; Muon is the main challenger.** Muon is used at frontier scale by Moonshot (Kimi K2) and DeepSeek (V4), but fair benchmarks show smaller gains than first claimed.
- **Number formats keep shrinking.** FP8 is standard, and NVFP4 pretraining reached 20–25T-token production runs in 2026, thanks to Hadamard transforms, stochastic rounding and block scales.
- **Data work is the cheapest win.** Model-based filtering (DCLM, FineWeb-Edu), learned mixtures (DoReMi, RegMix) and rephrasing (WRAP, Nemotron-CC) each beat many architecture changes.
- **Schedules:** warmup-stable-decay makes training length flexible, and the decay phase is where the best data goes.
- **Scaling laws now include repetition, inference demand and precision,** not just parameters and tokens.

## How to keep this digest current

1. Read the "training" sections of new open-model technical reports (DeepSeek, Qwen, Kimi, NVIDIA Nemotron, Llama, OLMo), which state the optimizer, precision, schedule and data recipe. Search arXiv for "optimizer", "FP4 training" and "pretraining data".
2. Append new entries at the bottom using the [entry template](../../tools/templates/frontier_entry.md), quoting numbers only from the paper or report.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
