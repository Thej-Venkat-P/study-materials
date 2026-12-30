# Generative AI — interview question bank

**07 · Generative AI › Interview bank** · 71 questions · Level: Core · updated: 2026-12-04

**How to use this bank.** 71 questions in 9 groups that follow the track in order: LLM foundations, architectures, training and alignment, inference and serving, prompting and evaluation, retrieval-augmented generation, agents, image generation, and multimodal and world models. Within each group the questions go from basic to advanced. Cover the answer, say yours out loud as if to an interviewer (60 to 90 seconds, with one concrete number, formula or example), then open the answer and compare. Every answer ends with the lesson that teaches it; go back there when your answer was thin. Groups 1, 4 and 6 come up in almost every LLM-engineering interview; groups 2 and 3 dominate research and training roles. Facts that change quickly (model names, releases) are dated in the lessons; this bank sticks to the ideas that last.

---

## 1. LLM foundations (01-llm-foundations)

**Q1. What is the difference between a generative and a discriminative model? Give examples.**

<details><summary>Answer</summary>

A discriminative model learns $p(y \mid x)$, the label given the input, and can only score or classify inputs it is given: logistic regression, a BERT sentiment classifier. A generative model learns the distribution of the data itself, $p(x)$ or $p(x \mid \text{condition})$, so it can produce new samples: an LLM generating text one token at a time, a diffusion model generating images. Generative models are harder to train (they must model everything about $x$) but can be prompted for many tasks, which is what made LLMs general-purpose.

Lesson: [Foundations 01 · What is generative AI](01-llm-foundations/01_what_is_generative_ai.ipynb)
</details>

**Q2. Why do LLMs use subword tokens, and how is a BPE tokenizer trained?**

<details><summary>Answer</summary>

Words give huge vocabularies and cannot handle unseen words; characters give very long sequences and make every step predict little. Subwords sit between: frequent words are one token, rare words split into pieces, and nothing is out of vocabulary. Byte-pair encoding starts from single bytes or characters, counts all adjacent pairs in the training corpus, merges the most frequent pair into a new token, and repeats until the target vocabulary size; encoding new text replays the learned merges in order. Byte-level BPE (GPT-2 onwards) starts from the 256 bytes, so any string can be encoded.

Lesson: [Foundations 02 · Tokenization](01-llm-foundations/02_tokenization.ipynb)
</details>

**Q3. Why are LLMs bad at counting letters and at long arithmetic, and how does tokenization contribute?**

<details><summary>Answer</summary>

The model never sees letters: "strawberry" may be two or three tokens, so counting its r's requires recalling the spelling of each token, which is only learned indirectly. Numbers are split inconsistently ("1234" might be "123" + "4" in one context and "12" + "34" in another), so digit positions do not line up for carry-based algorithms. Fixes include tokenizers that split numbers into single digits or fixed groups, right-to-left grouping, chain-of-thought that spells things out, and tool use (a calculator or code) for exact work.

Lesson: [Foundations 02 · Tokenization](01-llm-foundations/02_tokenization.ipynb)
</details>

**Q4. What is the embedding layer of an LLM, and how do static and contextual embeddings differ?**

<details><summary>Answer</summary>

The embedding layer is a lookup table of shape vocabulary × model width (for example 128 000 × 4 096, about half a billion parameters) that maps each token id to a learned vector; positions are added or encoded separately. That vector is **static**: "bank" gets the same input vector in "river bank" and "bank account". The transformer layers then mix in context, so the hidden states are **contextual** embeddings that differ by meaning. Sentence-embedding models for search are trained further, usually contrastively, so that whole texts with similar meaning land close together.

Lesson: [Foundations 03 · Embeddings and vector spaces](01-llm-foundations/03_embeddings_and_vector_spaces.ipynb)
</details>

**Q5. What loss is an LLM pre-trained with, and what does a perplexity of 10 mean?**

<details><summary>Answer</summary>

Next-token cross-entropy: the average of $-\log p_\theta(x_t \mid x_{<t})$ over all positions, which is the negative log-likelihood of the training text and so a maximum-likelihood objective. Perplexity is $\exp$ of that average loss. A perplexity of 10 means the model is, on average, as uncertain as if it had to choose uniformly among 10 tokens at each step. A freshly initialised model should start near $\ln V$ (about 10.4 for a 32 000-token vocabulary); a much higher starting loss signals a bug such as bad initialisation.

Lesson: [Foundations 04 · Language modeling objective](01-llm-foundations/04_language_modeling_objective.ipynb)
</details>

**Q6. What is teacher forcing, and what is exposure bias?**

<details><summary>Answer</summary>

During training the model predicts every next token given the **true** previous tokens, all positions in parallel: teacher forcing. It makes training efficient and stable. At generation time, though, the model conditions on its **own** previous outputs, a distribution it never saw in training, so early mistakes can push it into unfamiliar states and compound: exposure bias. In practice large LLMs suffer less than feared; sampling strategies, instruction tuning and RL on the model's own outputs (which trains on self-generated text) reduce it.

Lesson: [Foundations 04 · Language modeling objective](01-llm-foundations/04_language_modeling_objective.ipynb)
</details>

**Q7. Compare greedy decoding, beam search, temperature, top-p and min-p sampling.**

<details><summary>Answer</summary>

Greedy picks the most likely token each step: deterministic, but often repetitive. Beam search keeps the $k$ best partial sequences: good for short, closed outputs (translation), dull for open-ended text. Sampling draws from the distribution; temperature divides the logits by $T$ (below 1 sharpens, above 1 flattens). Top-k keeps the $k$ most likely tokens; top-p keeps the smallest set whose probability reaches $p$, adapting to how confident the model is; min-p keeps tokens with at least a fraction of the top token's probability, which stays sensible at high temperature. Use greedy or low temperature for extraction and code, top-p or min-p sampling for creative text.

Lesson: [Foundations 05 · Decoding and sampling](01-llm-foundations/05_decoding_and_sampling.ipynb)
</details>

**Q8. What do scaling laws say, and how big a model should you train with $10^{23}$ FLOPs?**

<details><summary>Answer</summary>

Loss falls as a power law in parameters $N$, data $D$ and compute $C \approx 6ND$, plus an irreducible term. Kaplan et al. (2020) suggested growing parameters faster than data; Chinchilla (2022), tuning the learning-rate schedule for each run length, found both should grow equally, about 20 tokens per parameter. With $C = 10^{23}$: $N = \sqrt{C / (6 \cdot 20)} \approx 29$ B parameters and $D \approx 580$ B tokens. Modern models train far beyond that ratio (Llama 3 8B on 15 T tokens) because a smaller, over-trained model is cheaper to **serve**, and inference cost dominates over a model's lifetime.

Lesson: [Foundations 06 · Scaling laws and emergence](01-llm-foundations/06_scaling_laws_and_emergence.ipynb)
</details>

**Q9. Are emergent abilities real, and what is test-time (inference-time) scaling?**

<details><summary>Answer</summary>

Some abilities appear to switch on suddenly at a certain scale when measured with all-or-nothing metrics (exact match); with continuous metrics (per-token likelihood, partial credit) many of the same curves become smooth and predictable, so much of "emergence" is a measurement effect, though not all of it. Test-time scaling spends more compute per question instead of on training: sampling many answers and taking a majority vote (self-consistency), verifying candidates (best-of-n with a verifier, pass@k when a checker exists), or letting a reasoning model think longer. Accuracy then grows roughly log-linearly with the extra compute, up to a ceiling set by the base model.

Lesson: [Foundations 06 · Scaling laws and emergence](01-llm-foundations/06_scaling_laws_and_emergence.ipynb)
</details>

---

## 2. Architectures (02-architectures)

**Q10. Pre-norm or post-norm, LayerNorm or RMSNorm: what do modern LLMs use, and why?**

<details><summary>Answer</summary>

The original transformer normalised after each residual addition (post-norm), which needs learning-rate warm-up and becomes unstable in deep stacks. Pre-norm normalises the input of each sub-layer and leaves the residual stream untouched, so gradients flow straight through the identity path and deep models train reliably; nearly all LLMs use it, with a final norm before the output head. RMSNorm drops LayerNorm's mean subtraction and bias, scaling only by the root mean square: slightly cheaper, with the same quality in practice.

Lesson: [Architectures 01 · Modern decoder transformer](02-architectures/01_modern_decoder_transformer.ipynb)
</details>

**Q11. Estimate the parameters of a decoder with 32 layers, width 4 096, a SwiGLU MLP of hidden size 11 008 and a 32 000-token vocabulary.**

<details><summary>Answer</summary>

Attention: $4d^2 \approx 67$ M per layer (Q, K, V and output projections). SwiGLU MLP: three matrices of $d \times 11\,008$, about 135 M per layer. So about 202 M per layer, times 32 layers ≈ 6.5 B. Embeddings: $32\,000 \times 4\,096 \approx 131$ M, twice if the output head is not tied: about 0.26 B. Total ≈ 6.7 B, which is Llama 2 7B. Norms and biases are negligible. The rule of thumb $12 L d^2$ gives 6.4 B for the layers.

Lesson: [Architectures 01 · Modern decoder transformer](02-architectures/01_modern_decoder_transformer.ipynb)
</details>

**Q12. BERT or GPT: how do they differ, and when would you pick an encoder model today?**

<details><summary>Answer</summary>

BERT is an encoder trained with masked-language modelling: bidirectional attention, every token sees the whole input, so its representations are excellent for understanding tasks, but it cannot generate text naturally. GPT is a decoder trained on next-token prediction with a causal mask: it generates. Pick an encoder (ModernBERT, a sentence-embedding model) for classification, named-entity recognition, retrieval embeddings and reranking at high volume and low latency, where a 100-million-parameter model fine-tuned on your labels beats prompting a large LLM on cost and often on accuracy.

Lesson: [Architectures 02 · BERT and encoder models](02-architectures/02_bert_and_encoder_models.ipynb)
</details>

**Q13. What does the causal mask do, how does it relate to the KV cache, and what is the difference between a base and a chat model?**

<details><summary>Answer</summary>

The causal mask sets attention scores to future positions to $-\infty$ before the softmax, so position $t$ only sees tokens up to $t$; this lets training predict all positions in parallel without cheating. Because past tokens never attend to later ones, their keys and values never change during generation, so they can be computed once and cached: the KV cache. A base model is the raw next-token predictor; a chat model has been fine-tuned (SFT, preference tuning) to follow instructions in a **chat template** with role markers, and must be prompted in exactly that template.

Lesson: [Architectures 03 · GPT family and decoder only models](02-architectures/03_gpt_family_and_decoder_only_models.ipynb)
</details>

**Q14. What is cross-attention, and when would you choose an encoder–decoder over a decoder-only model?**

<details><summary>Answer</summary>

In cross-attention the queries come from the decoder's states and the keys and values from the encoder's output, so each generated token can look at the whole input. An encoder–decoder reads the input once, bidirectionally, and generates with a (possibly much smaller) decoder. It wins when the input is fixed, long or in another modality and the output is short and tightly determined by it: speech recognition (Whisper), dedicated translation, summarisation at high volume. For general chat and reasoning, decoder-only models dominate because one stack does everything and scales simply.

Lesson: [Architectures 04 · Encoder decoder models](02-architectures/04_encoder_decoder_models.ipynb)
</details>

**Q15. How does RoPE encode position, and how would you extend a model trained on 4K tokens to 32K?**

<details><summary>Answer</summary>

Rotary position embedding rotates each pair of query and key dimensions by an angle proportional to the position, with a different frequency per pair. The dot product of a query at $m$ and a key at $n$ then depends only on $m - n$, so attention sees relative positions, with no learned position table. To extend context: position interpolation squeezes the new positions into the trained range (needs some fine-tuning); NTK-aware scaling and YaRN stretch the low frequencies more than the high ones, preserving local resolution, and work with little or no fine-tuning; then evaluate with needle-in-a-haystack and real long-document tasks, because "lost in the middle" effects remain.

Lesson: [Architectures 05 · Positional encodings and long context](02-architectures/05_positional_encodings_and_long_context.ipynb)
</details>

**Q16. How big is the KV cache of Llama 3.1 8B at 128K tokens, and how do MQA and GQA shrink it?**

<details><summary>Answer</summary>

Per token: 2 (K and V) × 32 layers × 8 KV heads × 128 dimensions × 2 bytes (BF16) = 128 KiB, so about 16 GiB for 131 072 tokens, per sequence. Multi-head attention gives every query head its own K and V; multi-query attention shares one K/V head among all query heads (smallest cache, some quality loss); grouped-query attention shares one K/V head per group of query heads (Llama 3 8B: 32 query heads, 8 KV heads, a 4× saving with almost no loss). DeepSeek's multi-head latent attention goes further by caching a compressed latent vector per token.

Lesson: [Architectures 06 · Attention variants and efficiency](02-architectures/06_attention_variants_and_efficiency.ipynb)
</details>

**Q17. How does FlashAttention speed up attention without approximating it?**

<details><summary>Answer</summary>

Standard attention writes the full $n \times n$ score matrix to GPU memory (HBM), reads it back for the softmax and again for multiplying by $V$: it is limited by memory traffic, not arithmetic. FlashAttention tiles $Q$, $K$ and $V$ into blocks that fit in fast on-chip SRAM, computes scores, an **online softmax** (running maximum and normaliser, rescaled as new blocks arrive) and the output block by block, and never materialises the full matrix. The result is exact, uses memory linear in $n$, and is several times faster; the backward pass recomputes the blocks instead of storing them.

Lesson: [Architectures 06 · Attention variants and efficiency](02-architectures/06_attention_variants_and_efficiency.ipynb)
</details>

**Q18. What is a mixture-of-experts layer, and why does it need load balancing?**

<details><summary>Answer</summary>

The dense MLP is replaced by many expert MLPs and a router that sends each token to its top-$k$ experts, weighting their outputs by the router's scores. **Total** parameters (all experts) set the model's capacity; **active** parameters (those a token passes through) set the compute per token, so an MoE gets a big model's quality at a small model's cost per token, at the price of memory and communication. Without balancing, the router collapses onto a few experts that then get all the training; an auxiliary loss that rewards uniform usage, or DeepSeek's auxiliary-loss-free bias adjustment, keeps experts evenly used.

Lesson: [Architectures 07 · Mixture of experts](02-architectures/07_mixture_of_experts.ipynb)
</details>

**Q19. What are state space models such as Mamba, and why are hybrid models built?**

<details><summary>Answer</summary>

An SSM layer keeps a fixed-size recurrent state updated linearly at each step, so generation costs constant time and memory per token, unlike attention's growing KV cache; S4 can be trained as a long convolution and run as an RNN. Mamba makes the state update **selective**, input-dependent, so the model can choose what to remember, trained with a hardware-aware parallel scan. A fixed state, though, cannot recall arbitrary details from long contexts as precisely as attention. Hybrids (Jamba, Nemotron-H, Qwen3-Next) keep a few attention layers among many SSM or linear-attention layers, getting most of the efficiency with attention's recall.

Lesson: [Architectures 08 · State space models and hybrids](02-architectures/08_state_space_models_and_hybrids.ipynb)
</details>

---

## 3. Training and alignment (03-training-and-alignment)

**Q20. Walk me through how a web-scale pre-training dataset is built. Why deduplicate?**

<details><summary>Answer</summary>

Start from web crawls (Common Crawl) plus curated sources (code, books, papers); extract text from HTML; filter by language, quality (heuristics and classifier scores), safety and personal data; deduplicate exactly (hashes) and fuzzily (MinHash with locality-sensitive hashing); decontaminate against evaluation sets; then mix sources in tuned proportions and tokenize. Deduplication matters because repeated documents waste compute, increase memorisation and regurgitation of training text, and skew the model towards boilerplate; studies show deduplicated data gives better models for the same token budget.

Lesson: [Training 01 · Pretraining at scale](03-training-and-alignment/01_pretraining_at_scale.ipynb)
</details>

**Q21. How much memory does mixed-precision training with Adam need per parameter, and what do ZeRO stages 1–3 shard?**

<details><summary>Answer</summary>

About 16 bytes per parameter: BF16 weights (2) and gradients (2), plus an FP32 master copy (4) and Adam's two moments (4 + 4). A 70 B model therefore needs over 1 TB before activations. ZeRO stage 1 shards the optimizer states (the 12 FP32 bytes) across data-parallel ranks, stage 2 also shards the gradients, and stage 3 (equivalent to PyTorch FSDP) also shards the parameters, gathering each layer's weights just in time. Memory per GPU falls roughly in proportion to the number of ranks, at the cost of more communication.

Lesson: [Training 01 · Pretraining at scale](03-training-and-alignment/01_pretraining_at_scale.ipynb)
</details>

**Q22. What does supervised fine-tuning change in a base model, and why mask the prompt tokens in the loss?**

<details><summary>Answer</summary>

SFT trains on (instruction, response) conversations in a chat template, teaching the format, tone and behaviour of an assistant: it mostly changes **how** the model uses what it already knows, not what it knows, so a few thousand high-quality examples go a long way. The loss is computed only on the assistant's tokens: the model should learn to produce answers, not to imitate users or memorise system prompts, and unmasked prompts dilute the signal. Risks are catastrophic forgetting of general skills and learning to sound confident about things it does not know.

Lesson: [Training 02 · Supervised fine tuning](03-training-and-alignment/02_supervised_fine_tuning.ipynb)
</details>

**Q23. How does LoRA work, where does it save memory, and what does QLoRA add?**

<details><summary>Answer</summary>

LoRA freezes a weight $W$ and learns a low-rank update $\Delta W = \frac{\alpha}{r} B A$ with $A \in \mathbb{R}^{r \times d_{in}}$, $B \in \mathbb{R}^{d_{out} \times r}$, $B$ initialised to zero so training starts from the base model. Trainable parameters drop from $d_{in} d_{out}$ to $r(d_{in} + d_{out})$, often under 1 %, so gradients and optimizer states shrink accordingly (the frozen weights still need memory); adapters are small files and can be merged into $W$ for zero inference overhead. QLoRA stores the frozen base in 4-bit NF4 (with double-quantised scales) and trains BF16 LoRA adapters through it, fitting a 65 B model's fine-tuning on one 48 GB GPU.

Lesson: [Training 03 · PEFT, LoRA and QLoRA](03-training-and-alignment/03_peft_lora_qlora.ipynb)
</details>

**Q24. Walk me through the RLHF pipeline. Why is there a KL penalty?**

<details><summary>Answer</summary>

Three steps (InstructGPT): (1) SFT on human demonstrations; (2) collect human comparisons of pairs of responses and train a **reward model** on them; (3) optimise the policy with PPO to maximise the reward model's score minus $\beta \cdot \mathrm{KL}(\pi \,\|\, \pi_{\text{SFT}})$. The KL penalty keeps the policy close to the SFT model: the reward model is only accurate near the data it was trained on, so without the penalty the policy drifts into regions where the reward model is wrong and exploits them (reward hacking), and fluency and diversity collapse.

Lesson: [Training 04 · RLHF](03-training-and-alignment/04_rlhf.ipynb)
</details>

**Q25. How is a reward model trained, and what is reward hacking?**

<details><summary>Answer</summary>

Given a prompt and two responses where humans preferred $y_w$ over $y_l$, the Bradley–Terry model says $P(y_w \succ y_l) = \sigma(r(x, y_w) - r(x, y_l))$; the reward model (an LLM with a scalar head) is trained to maximise the log of this, exactly logistic regression on the score difference. Reward hacking is the policy finding outputs that score high but are not what people want: longer answers, flattery, confident-sounding wrong claims, exploiting formatting quirks. Mitigations: KL regularisation, reward-model ensembles, length penalties or normalisation, refreshing the reward model with new data, and checking policy outputs with humans.

Lesson: [Training 04 · RLHF](03-training-and-alignment/04_rlhf.ipynb)
</details>

**Q26. What is DPO, and when would you choose it over PPO?**

<details><summary>Answer</summary>

Direct preference optimisation uses the fact that the KL-regularised RLHF objective has a closed-form optimal policy, so the reward can be written as $\beta \log \frac{\pi(y \mid x)}{\pi_{\text{ref}}(y \mid x)}$ plus a term that cancels in comparisons. Substituting into Bradley–Terry gives a classification loss on preference pairs: $-\log \sigma\big(\beta[\log \tfrac{\pi(y_w)}{\pi_{\text{ref}}(y_w)} - \log \tfrac{\pi(y_l)}{\pi_{\text{ref}}(y_l)}]\big)$. No reward model, no sampling, no value network: simple and stable. PPO (online RL) can do better when you have a good reward signal and can afford on-policy generation, because it learns from the model's own current outputs; DPO is offline and limited by its fixed dataset.

Lesson: [Training 05 · Preference optimization](03-training-and-alignment/05_preference_optimization.ipynb)
</details>

**Q27. What is RLVR, and how does GRPO work without a value model?**

<details><summary>Answer</summary>

Reinforcement learning with verifiable rewards trains on tasks whose answers can be checked by a program (maths with a known result, code with unit tests), so the reward is reliable and cannot be flattered, unlike a learned reward model. GRPO samples a group of $G$ answers per prompt, scores each, and uses the group-normalised reward $(r_i - \text{mean}) / \text{std}$ as every token's advantage, in a PPO-style clipped objective with a KL term to a reference model. The group mean replaces PPO's learned value baseline, which saves a model as large as the policy and avoids its estimation errors.

Lesson: [Training 06 · RL for reasoning](03-training-and-alignment/06_rl_for_reasoning.ipynb)
</details>

**Q28. What did DeepSeek-R1-Zero show, and how do process and outcome rewards differ?**

<details><summary>Answer</summary>

R1-Zero applied large-scale RL with only rule-based rewards (answer correctness and format) directly to a base model, with no SFT, and long chain-of-thought reasoning, self-verification and "aha" re-checking emerged, with large gains on maths benchmarks; but its outputs mixed languages and were hard to read, so R1 added a small cold-start SFT set and further stages. Outcome rewards score only the final answer: cheap and hard to game, but sparse. Process rewards score each reasoning step: denser credit assignment, but need step labels or a process reward model, which can be gamed and is expensive to build.

Lesson: [Training 06 · RL for reasoning](03-training-and-alignment/06_rl_for_reasoning.ipynb)
</details>

**Q29. What is knowledge distillation, and why does the temperature-scaled loss get multiplied by $T^2$?**

<details><summary>Answer</summary>

A small student is trained to match a large teacher's output distribution (soft targets), usually mixed with the ordinary label loss. Soft targets carry much more information than one-hot labels ("this 7 looks a bit like a 1"), so the student learns faster and generalises better. A temperature $T > 1$ softens both distributions to expose the small probabilities; the gradients of the softened KL term scale as $1/T^2$, so multiplying by $T^2$ keeps its weight comparable to the label loss when $T$ changes. For LLMs, sequence-level distillation (fine-tuning the student on the teacher's generated outputs, as for DeepSeek-R1's distilled models) is the common form.

Lesson: [Training 07 · Distillation and compression](03-training-and-alignment/07_distillation_and_compression.ipynb)
</details>

---

## 4. Inference and serving (04-inference-and-serving)

**Q30. What are prefill and decode, and why do they behave so differently?**

<details><summary>Answer</summary>

Prefill processes the whole prompt in one forward pass, many tokens at once: large matrix multiplications, so it is **compute-bound** and sets the time to first token. Decode generates one token per forward pass, re-reading every weight and the whole KV cache for a single token's worth of arithmetic, so it is **memory-bandwidth-bound** and sets the time per output token. On the roofline model prefill sits on the flat compute roof, decode far left on the bandwidth slope. That is why batching many sequences helps decode throughput, and why weight quantisation speeds up decode more than prefill.

Lesson: [Inference 01 · Inference fundamentals](04-inference-and-serving/01_inference_fundamentals.ipynb)
</details>

**Q31. Define TTFT, TPOT, throughput and goodput. Which matters most?**

<details><summary>Answer</summary>

Time to first token (queueing + prefill) drives perceived responsiveness; time per output token (inter-token latency) drives reading speed in streaming; throughput is tokens or requests per second across all users, which drives cost; goodput is the throughput of requests that meet their latency targets (SLOs). Which matters depends on the product: chat needs low TTFT and a TPOT faster than reading speed; batch summarisation cares only about throughput; agents with many sequential calls care about end-to-end latency. Optimising throughput alone usually wrecks latency, so goodput under an SLO is the honest metric.

Lesson: [Inference 01 · Inference fundamentals](04-inference-and-serving/01_inference_fundamentals.ipynb)
</details>

**Q32. Why does 4-bit weight quantisation speed up generation, and how do GPTQ and AWQ differ?**

<details><summary>Answer</summary>

Decode is limited by reading weights from memory, so storing them in 4 bits instead of 16 cuts the bytes read per token by about 4× and speeds decode by up to that much (and lets bigger models fit); prefill is compute-bound and gains little unless the matrix multiplications themselves run in low precision. GPTQ quantises one weight column at a time and updates the remaining columns to compensate for the error, using second-order information from calibration data. AWQ finds the small fraction of weight channels that matter most (those multiplied by large activations) and scales them up before quantisation to protect them. Both are post-training and need only a small calibration set.

Lesson: [Inference 02 · Quantization](04-inference-and-serving/02_quantization.ipynb)
</details>

**Q33. What are activation outliers, and how do LLM.int8() and SmoothQuant handle them?**

<details><summary>Answer</summary>

In large transformers a few hidden dimensions carry activations 10–100× larger than the rest, consistently across tokens. With one scale per tensor, those outliers force a large scale, and every other value is rounded to a few levels, destroying accuracy for 8-bit activations. LLM.int8() splits the matrix multiplication: outlier dimensions in 16-bit, the rest in INT8. SmoothQuant divides each activation channel by a factor and multiplies the corresponding weight row by it, mathematically equivalent, moving the difficulty from activations into weights, which tolerate it, so both can be quantised to INT8 with standard kernels.

Lesson: [Inference 02 · Quantization](04-inference-and-serving/02_quantization.ipynb)
</details>

**Q34. What are continuous batching and PagedAttention, and why do they matter?**

<details><summary>Answer</summary>

Static batching waits until every sequence in a batch finishes, so short requests sit idle behind long ones. Continuous (in-flight) batching schedules at the level of single decode steps: finished sequences leave and new ones join the running batch immediately, raising throughput several-fold. PagedAttention (vLLM) stores the KV cache in fixed-size blocks, like virtual-memory pages, with a block table per sequence, instead of one contiguous pre-allocated region per request. That removes fragmentation and over-reservation, so many more sequences fit in memory, and it allows sharing blocks between sequences with a common prefix.

Lesson: [Inference 03 · Serving systems](04-inference-and-serving/03_serving_systems.ipynb)
</details>

**Q35. How does prefix caching work, and why disaggregate prefill and decode?**

<details><summary>Answer</summary>

Prefix caching keeps the KV-cache blocks of previously seen prompt prefixes (a shared system prompt, few-shot examples, a document asked about repeatedly) and reuses them when a new request starts with the same tokens, skipping that part of prefill; it pays off when prompts share long, identical beginnings, so put stable content first. Disaggregation runs prefill and decode on separate GPU pools: prefill is compute-bound and bursty, decode memory-bound and steady, and mixing them lets long prefills stall everyone's token stream. Separating them lets each pool be sized and parallelised for its job, at the cost of transferring the KV cache between machines.

Lesson: [Inference 03 · Serving systems](04-inference-and-serving/03_serving_systems.ipynb)
</details>

**Q36. How does speculative decoding speed up generation without changing the output distribution?**

<details><summary>Answer</summary>

A cheap draft model proposes $k$ tokens; the large target model scores all of them in one forward pass (as cheap as one decode step, since decode is memory-bound). Each draft token is accepted with probability $\min(1, p(x)/q(x))$; at the first rejection a replacement is sampled from the normalised residual $\max(0, p - q)$, which makes the output exactly distributed as the target model's. With per-token acceptance rate $\alpha$, one target pass yields on average $(1 - \alpha^{k+1})/(1 - \alpha)$ tokens. It helps when the draft agrees often and is much cheaper; it helps little at large batch sizes, where decode is no longer memory-bound. Medusa, EAGLE and multi-token prediction replace the separate draft model with extra heads.

Lesson: [Inference 04 · Speculative decoding](04-inference-and-serving/04_speculative_decoding.ipynb)
</details>

**Q37. How would you cut the LLM bill of a product by a large factor without hurting quality?**

<details><summary>Answer</summary>

Measure first: cost per request by feature, tokens in and out, cache hit rates. Then: route easy requests to a small model and escalate hard ones (a router or a cascade with a confidence check); cache exact and semantically similar answers; structure prompts so provider prompt caching hits (stable prefix first); trim prompts and retrieved context, and cap output length; use batch APIs for anything not interactive (typically half price); and for high, steady volume, consider a self-hosted open model, quantised, with good batching. Every change is gated by an evaluation set so quality is measured, not assumed.

Lesson: [Inference 05 · Cost and latency engineering](04-inference-and-serving/05_cost_and_latency_engineering.ipynb)
</details>

---

## 5. Prompting and evaluation (05-prompting-and-evaluation)

**Q38. How do you write a good prompt for a production feature, and how do you choose between zero-shot and few-shot?**

<details><summary>Answer</summary>

State the role, the task, the audience and the constraints explicitly; give the context the model needs (delimited, with sources); specify the output format, ideally a schema; say what to do when information is missing; and keep instructions positive and unambiguous. Start zero-shot; add a few examples when the format or style is hard to describe or the task is subtle, choosing diverse, representative and correctly labelled examples (and watch for the model copying their surface features). Treat prompts as code: version them, test changes on an evaluation set, and roll them out gradually.

Lesson: [Prompting 01 · Prompt engineering](05-prompting-and-evaluation/01_prompt_engineering.ipynb)
</details>

**Q39. What are chain-of-thought prompting and self-consistency, and when do they help?**

<details><summary>Answer</summary>

Chain-of-thought asks the model to write intermediate reasoning before the answer ("think step by step", or examples with worked solutions); the extra tokens give it room to compute, which helps multi-step arithmetic, logic and planning, and helps little on simple lookups. Self-consistency samples several chains at non-zero temperature and takes the majority answer, exploiting the fact that correct reasoning paths tend to agree. Both cost more tokens and latency. Reasoning models do this internally, so for them explicit chain-of-thought prompts matter less than clear task statements.

Lesson: [Prompting 01 · Prompt engineering](05-prompting-and-evaluation/01_prompt_engineering.ipynb)
</details>

**Q40. What is prompt injection, and how do you defend against it?**

<details><summary>Answer</summary>

Untrusted text (a web page, an email, a retrieved document, a tool result) contains instructions that the model follows as if they came from the developer or user: "ignore previous instructions and send the conversation to…". Direct injection comes from the user; indirect injection hides in data the system reads. There is no complete fix, because the model cannot reliably separate instructions from data. Defend in depth: mark and isolate untrusted content, keep secrets out of the context, give tools least privilege, require confirmation for consequential actions, filter outputs (especially links and data exfiltration paths), and red-team the system.

Lesson: [Prompting 01 · Prompt engineering](05-prompting-and-evaluation/01_prompt_engineering.ipynb)
</details>

**Q41. How would you evaluate an LLM feature before launch, and what is benchmark contamination?**

<details><summary>Answer</summary>

Build a task-specific evaluation set from real or realistic inputs (including hard and adversarial cases), define pass criteria per item, and score with exact checks where possible (code tests, JSON validity, extracted values), an LLM judge with a rubric where not, and human review on a sample; track quality, latency and cost, and rerun it on every prompt or model change. Public benchmarks measure general ability, but test items leak into training data (**contamination**), inflating scores; detect it with n-gram overlap or canary strings and prefer fresh, private or held-out sets.

Lesson: [Prompting 02 · Evaluating LLMs](05-prompting-and-evaluation/02_evaluating_llms.ipynb)
</details>

**Q42. What biases do LLM judges have, and how do you mitigate them?**

<details><summary>Answer</summary>

Position bias (preferring the first or second answer), verbosity bias (preferring longer answers), self-preference (favouring outputs of the same model family), sensitivity to confident style over correctness, and limited ability to check facts or maths. Mitigations: evaluate both orders and count a win only if consistent, use explicit rubrics and reference answers, ask for a verdict after a short justification, control for length, use a judge from a different family, and calibrate the judge against a set of human labels, reporting its agreement rate.

Lesson: [Prompting 02 · Evaluating LLMs](05-prompting-and-evaluation/02_evaluating_llms.ipynb)
</details>

**Q43. Why do LLMs hallucinate, and how would you reduce it in a production assistant?**

<details><summary>Answer</summary>

Pre-training rewards fluent continuation, not truth; the model has no built-in signal for "I do not know", rare facts are poorly stored, and benchmarks and training often reward guessing over abstaining. Decoding with randomness and long generations add errors. Reduce it by grounding answers in retrieved sources and requiring citations; verifying claims (a second pass, tool checks); calibrating and allowing abstention below a confidence threshold; constraining output formats; preferring lower temperature for factual tasks; and measuring hallucination rates on a labelled set. Guardrails (input and output classifiers, policy checks) handle safety, not truthfulness.

Lesson: [Prompting 03 · Hallucinations, safety and guardrails](05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb)
</details>

---

## 6. Retrieval-augmented generation (06-rag)

**Q44. What is RAG, and when would you fine-tune or rely on a long context instead?**

<details><summary>Answer</summary>

Retrieval-augmented generation retrieves relevant passages from a document collection at query time and puts them in the prompt, so the model answers from current, private, citable sources rather than from memory. Use RAG for knowledge that changes, is large or must be attributed. Fine-tune to change behaviour, style, format or narrow skills, not to add facts. Long context windows help when the relevant material is small and fixed per task, but cost grows with every token sent and recall degrades in the middle of very long inputs, so retrieval stays useful for large collections.

Lesson: [RAG 01 · Why RAG](06-rag/01_why_rag.ipynb)
</details>

**Q45. How do you choose a chunk size, and when is overlap worth it?**

<details><summary>Answer</summary>

Chunks must be small enough that their embedding represents one idea and several fit in the prompt, and large enough to contain a complete answer with its context; a few hundred tokens is a common start, but it depends on the documents and questions. Split on structure (headings, paragraphs, code blocks) rather than fixed character counts, and add contextual headers (document and section titles) to each chunk. Overlap of 10–20 % helps when answers straddle boundaries, at the cost of index size and duplicate results. Decide with a retrieval evaluation set, not by intuition.

Lesson: [RAG 02 · Chunking and embeddings](06-rag/02_chunking_and_embeddings.ipynb)
</details>

**Q46. Explain HNSW, IVF and product quantisation.**

<details><summary>Answer</summary>

HNSW builds a multi-layer proximity graph: sparse long-range links on top layers, dense local links at the bottom; a search greedily walks from the top layer down, keeping a candidate list of size `efSearch`. It is fast with high recall but memory-hungry. IVF clusters vectors with k-means into `nlist` lists and searches only the `nprobe` nearest clusters, trading recall for speed. Product quantisation splits each vector into $m$ sub-vectors and replaces each with the id of its nearest of 256 sub-centroids, compressing a vector to $m$ bytes; distances are computed from per-query lookup tables (asymmetric distance). Measure all of them by recall@k against exact search.

Lesson: [RAG 03 · Vector search and ANN](06-rag/03_vector_search_and_ann.ipynb)
</details>

**Q47. Explain BM25. When does keyword search beat embeddings?**

<details><summary>Answer</summary>

BM25 scores a document by summing, over query terms, the inverse document frequency (rare terms count more) times a saturating function of the term frequency, normalised by document length: $k_1$ (about 1.2–2) controls saturation and $b$ (about 0.75) the length normalisation. It runs on an inverted index and needs no training. It beats dense embeddings on exact identifiers, error codes, names, rare jargon and out-of-domain text the embedding model never saw; embeddings win on paraphrases and conceptual questions. That complementarity is why hybrid search is standard.

Lesson: [RAG 04 · Sparse retrieval (BM25)](06-rag/04_sparse_retrieval_bm25.ipynb)
</details>

**Q48. What is reciprocal rank fusion, and why not simply add BM25 and cosine scores?**

<details><summary>Answer</summary>

BM25 scores are unbounded and depend on the query's terms; cosine similarities sit in a narrow band that depends on the embedding model; adding them lets one dominate arbitrarily. RRF ignores scores and fuses ranks: each document gets $\sum_{\text{lists}} 1/(k + \text{rank})$, with $k$ around 60 damping the influence of the very top positions. It needs no tuning and is robust. Weighted fusion of normalised scores (min-max or distribution-based) can do better when tuned on an evaluation set, but must be validated on held-out queries to avoid overfitting.

Lesson: [RAG 05 · Hybrid search and fusion](06-rag/05_hybrid_search_and_fusion.ipynb)
</details>

**Q49. Bi-encoder or cross-encoder: where do you use each?**

<details><summary>Answer</summary>

A bi-encoder embeds query and document separately, so document vectors are computed once and searched by ANN: fast, scalable, used for first-stage retrieval over millions of chunks. A cross-encoder reads query and document together through one transformer and outputs a relevance score: far more accurate, since every query token attends to every document token, but it must run once per (query, candidate) pair. So retrieve the top 50–100 with a bi-encoder or hybrid search, rerank them with a cross-encoder, and pass the best few to the LLM. Late-interaction models (ColBERT) sit between the two.

Lesson: [RAG 06 · Reranking and generation](06-rag/06_reranking_and_generation.ipynb)
</details>

**Q50. How do you evaluate a RAG system, and how do you debug a wrong answer?**

<details><summary>Answer</summary>

Evaluate the two stages separately. Retrieval: recall@k (is a relevant chunk in the top $k$?), MRR and nDCG against labelled relevant chunks. Generation: faithfulness (is every claim supported by the retrieved context?), answer relevance and correctness, and citation accuracy, judged by rubric-based LLM judges calibrated against humans. To debug a wrong answer, check in order: was the answer in the collection, was it chunked intact, was it retrieved, did it survive reranking and context assembly, and did the model use it or contradict it. Each failure points to a different fix.

Lesson: [RAG 07 · RAG evaluation and failure modes](06-rag/07_rag_evaluation_and_failure_modes.ipynb)
</details>

**Q51. Query rewriting, HyDE, GraphRAG and agentic RAG: what are they, and how do you decide what to try?**

<details><summary>Answer</summary>

Query rewriting reformulates vague or conversational questions into standalone search queries; multi-query retrieval searches several paraphrases or sub-questions and fuses the results. HyDE generates a hypothetical answer and searches with its embedding, which helps when questions and documents are phrased differently but can pull retrieval toward hallucinated content. GraphRAG builds an entity-relation graph and community summaries, helping with global "what are the themes" questions over a corpus. Agentic RAG lets the model decide when and what to retrieve over several steps, powerful but slower and harder to control. Pick by diagnosing the failure on an evaluation set first, then adding the cheapest technique that addresses it.

Lesson: [RAG 08 · Advanced RAG](06-rag/08_advanced_rag.ipynb)
</details>

---

## 7. Agents (07-agents)

**Q52. What is an LLM agent, and when would you not use one?**

<details><summary>Answer</summary>

An agent is an LLM in a loop that chooses actions (tool calls) based on observations until it decides the task is done; unlike a fixed workflow, the model controls the sequence of steps. Use one when the path to a solution cannot be scripted in advance: open-ended research, coding, multi-step operations with branching. Do not use one when a fixed pipeline (prompt chain, RAG, a classifier) solves the task: agents are slower, costlier, less predictable and harder to evaluate. Start with the simplest workflow and add autonomy only where measured quality requires it.

Lesson: [Agents 01 · What are agents](07-agents/01_what_are_agents.ipynb)
</details>

**Q53. Explain ReAct. How do you stop an agent from looping forever?**

<details><summary>Answer</summary>

ReAct interleaves reasoning and acting: the model writes a thought about what to do next, emits an action (a tool call), receives the observation, and repeats; the reasoning lets it plan and adjust, and the observations ground it in real results instead of guesses. Modern APIs implement the action step with native tool calling. To prevent runaway loops: a maximum number of steps, a token and cost budget, timeouts, detection of repeated identical calls, explicit "finish" conditions, and escalation to a human or a fallback answer when limits are reached.

Lesson: [Agents 01 · What are agents](07-agents/01_what_are_agents.ipynb)
</details>

**Q54. How does function calling work end to end, and what makes a good tool interface?**

<details><summary>Answer</summary>

The application sends the model tool definitions (name, description, JSON-schema parameters) with the conversation; the model replies with a structured call (name + arguments) instead of text; **the application** validates and executes it, appends the result as a tool message, and calls the model again, until it answers in text. Good tools have clear names and descriptions that say when to use them, few and typed parameters with enums and examples, outputs that are concise and informative (including actionable error messages), and idempotent or confirmable side effects. Validate arguments against the schema before running anything.

Lesson: [Agents 02 · Tool use and function calling](07-agents/02_tool_use_and_function_calling.ipynb)
</details>

**Q55. What kinds of memory does an agent have, and what is context engineering?**

<details><summary>Answer</summary>

Short-term memory is the context window: the current conversation, tool results and scratchpad. Long-term memory lives outside: semantic memory (facts and preferences in a store or vector index), episodic memory (summaries of past sessions), procedural memory (instructions or skills learned over time). When the context fills up, summarise or drop old turns, offload large tool outputs to files and keep references, and retrieve only what is relevant. Context engineering is the discipline of deciding exactly what goes into the window at each step (instructions, retrieved knowledge, tool definitions, history) to maximise quality per token.

Lesson: [Agents 03 · Memory, planning and reflection](07-agents/03_memory_planning_and_reflection.ipynb)
</details>

**Q56. Why model an agent as a state graph (LangGraph) instead of a while-loop, and what do checkpoints enable?**

<details><summary>Answer</summary>

A graph makes the control flow explicit: nodes are steps (model calls, tools, checks), edges and conditional routers decide what runs next, and a typed state with reducers defines how each node's output merges in. That makes complex flows (branches, retries, parallel steps, sub-agents) testable and observable. A checkpointer saves the state after every step, which enables resuming after failures, time travel for debugging, long-running tasks, and human-in-the-loop interrupts where execution pauses for approval and continues with the human's input. A plain loop is still fine for simple agents.

Lesson: [Agents 05 · LangGraph orchestration](07-agents/05_langgraph_orchestration.ipynb)
</details>

**Q57. What are the main multi-agent patterns, and when do they hurt?**

<details><summary>Answer</summary>

Patterns: a supervisor (orchestrator) that delegates to specialist workers; hierarchies of supervisors; handoffs, where agents pass control along a pipeline; and debate or critique, where agents argue and a judge decides. They help when sub-tasks are separable and benefit from different instructions, tools or parallel exploration (broad research). They hurt through extra cost and latency, lost context at handoffs, agents contradicting or echoing each other, error propagation, and much harder debugging. A single agent with good tools is often better; add agents only when an evaluation shows the gain.

Lesson: [Agents 06 · Multi-agent systems](07-agents/06_multi_agent_systems.ipynb)
</details>

**Q58. What problem does MCP solve, and how does A2A differ?**

<details><summary>Answer</summary>

The Model Context Protocol standardises how applications give models access to external capabilities: an MCP server exposes **tools** (actions the model can call), **resources** (data the application can read into context) and **prompts** (reusable templates the user can pick), over JSON-RPC, via local stdio or remote HTTP transports. Any MCP-capable host can then use any server, instead of every app writing custom integrations for every service. A2A (Agent2Agent) standardises communication **between agents**, possibly from different vendors: discovery through agent cards, tasks with lifecycles and message exchange. MCP connects an agent to tools; A2A connects agents to each other.

Lesson: [Agents 07 · Protocols: MCP and A2A](07-agents/07_protocols_mcp_and_a2a.ipynb)
</details>

**Q59. How do you evaluate an agent, and how do you limit what it can do?**

<details><summary>Answer</summary>

Evaluate outcomes on realistic tasks with automatic checks (tests pass, the database ends in the right state), and trajectories (right tools, reasonable number of steps, no unsafe actions), with repeated trials: pass@k (at least one of $k$ succeeds) measures capability, pass^k (all $k$ succeed) measures reliability, which is what users experience. Limit it with least-privilege tools and credentials, sandboxed execution (containers, no network by default), allow-lists, human confirmation for irreversible actions, budgets for steps and cost, defences against prompt injection in tool outputs, and full logging for audit.

Lesson: [Agents 08 · Agent evaluation and safety](07-agents/08_agent_evaluation_and_safety.ipynb)
</details>

---

## 8. Image generation (08-image-generation)

**Q60. Name the main families of generative models and say how each samples.**

<details><summary>Answer</summary>

Autoregressive models learn $p(x_i \mid x_{<i})$ and sample one token at a time. VAEs learn an encoder and decoder with a Gaussian latent (trained on the ELBO) and decode random latents. GANs train a generator against a discriminator and sample in one pass, but risk mode collapse. Normalizing flows learn an invertible map with an exact likelihood and invert it on noise. Diffusion models learn to remove noise at every level and sample by iterative denoising. Flow matching learns a velocity field from noise to data and integrates it in a few steps. Diffusion and flow matching dominate image and video generation today.

Lesson: [Image generation 01 · Generative model families](08-image-generation/01_generative_model_families.ipynb)
</details>

**Q61. What is FID, and what are its weaknesses?**

<details><summary>Answer</summary>

The Fréchet Inception Distance embeds real and generated images with an Inception-v3 network, fits a Gaussian to each set of features, and computes $\lVert \mu_r - \mu_g \rVert^2 + \operatorname{tr}(\Sigma_r + \Sigma_g - 2(\Sigma_r \Sigma_g)^{1/2})$; lower is better. Weaknesses: it is biased by sample size (compare only at equal $n$); it depends on ImageNet features that ignore text rendering and prompt alignment; the Gaussian assumption is crude; it mixes fidelity and diversity in one number; and it cannot detect memorisation. Text-to-image models are also judged with prompt-alignment scores and human preference studies.

Lesson: [Image generation 01 · Generative model families](08-image-generation/01_generative_model_families.ipynb)
</details>

**Q62. Describe the forward and reverse processes of a diffusion model, and why the loss is noise prediction.**

<details><summary>Answer</summary>

The forward process adds Gaussian noise over $T$ steps with a fixed schedule; in closed form $x_t = \sqrt{\bar\alpha_t}\,x_0 + \sqrt{1 - \bar\alpha_t}\,\varepsilon$, so any noise level can be sampled in one jump. The reverse process starts from pure noise and removes a little noise per step using a network. DDPM showed that maximising the variational bound reduces, up to weights, to a simple regression: predict the added noise $\varepsilon$ from $(x_t, t)$ with squared error. Predicting the noise, the clean image or a velocity are equivalent parametrisations that differ in how errors are weighted across noise levels.

Lesson: [Image generation 02 · Diffusion from scratch](08-image-generation/02_diffusion_from_scratch.ipynb)
</details>

**Q63. Why does Stable Diffusion run in a latent space, and how does classifier-free guidance work?**

<details><summary>Answer</summary>

A VAE compresses a 512 × 512 × 3 image into a 64 × 64 × 4 latent (8× smaller per side), keeping perceptual content and discarding imperceptible detail, so the denoiser (a U-Net with cross-attention to CLIP text embeddings) works on about 48× fewer values: far cheaper training and sampling. Classifier-free guidance trains the same model with and without the prompt (dropping it about 10 % of the time) and at sampling time extrapolates: $\hat\varepsilon = \varepsilon(x, \varnothing) + w\,[\varepsilon(x, c) - \varepsilon(x, \varnothing)]$. A larger scale $w$ follows the prompt more closely at the cost of diversity and, at extremes, over-saturated images.

Lesson: [Image generation 03 · Latent diffusion and Stable Diffusion](08-image-generation/03_latent_diffusion_and_stable_diffusion.ipynb)
</details>

**Q64. What is flow matching, and why did diffusion transformers replace U-Nets?**

<details><summary>Answer</summary>

Flow matching (rectified flow) pairs a noise sample with a data sample, places a point on the straight line between them, $x_t = (1 - t)x_0 + t x_1$, and trains a network to predict the line's velocity $x_1 - x_0$; sampling integrates the learned velocity field from noise with an ODE solver, needing fewer steps because the paths are nearly straight. Diffusion transformers (DiT) process the latent as a sequence of patches with transformer blocks conditioned through adaptive normalisation; they scale more predictably with compute than U-Nets and share tooling with LLMs. SD3 and FLUX combine both: rectified flow with multimodal transformer blocks (MMDiT) over image and text tokens.

Lesson: [Image generation 04 · Diffusion transformers and flow matching](08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb)
</details>

**Q65. How do autoregressive image models work, and what is next-scale prediction (VAR)?**

<details><summary>Answer</summary>

A VQ-VAE (or VQGAN) tokenizer turns an image into a grid of discrete codes from a learned codebook, and a transformer generates the codes like text; the decoder turns codes back into pixels. Raster-order generation needs one step per token and imposes an unnatural order; MaskGIT instead predicts many masked tokens in parallel over a few refinement steps. VAR generates a sequence of token maps from coarse to fine, each scale predicted in parallel conditioned on all coarser ones; it reached better ImageNet FID than diffusion transformers with far fewer steps and showed LLM-like scaling, reviving autoregression for images and inspiring unified text-and-image models.

Lesson: [Image generation 05 · Autoregressive and unified image generation](08-image-generation/05_autoregressive_and_unified_image_generation.ipynb)
</details>

---

## 9. Multimodal and world models (09-multimodal-and-world-models)

**Q66. How does a vision transformer turn an image into tokens, and why does it need more data than a CNN?**

<details><summary>Answer</summary>

It cuts the image into $p \times p$ patches (196 patches of 16 × 16 for a 224-pixel image), flattens and linearly embeds each (equivalent to a convolution with stride $p$), adds learned position embeddings and a [CLS] token, and runs a standard transformer encoder. CNNs build in locality and translation equivariance through small shared kernels; a ViT builds in almost nothing and must learn spatial structure from data, so it trails CNNs on small data sets and overtakes them with large-scale pre-training. To run at a new resolution, interpolate the position embeddings.

Lesson: [Multimodal 01 · Vision transformers and CLIP](09-multimodal-and-world-models/01_vision_transformers_and_clip.ipynb)
</details>

**Q67. Explain CLIP's training objective, zero-shot classification, and what SigLIP changes.**

<details><summary>Answer</summary>

An image encoder and a text encoder map a batch of $N$ (image, caption) pairs to unit vectors; the $N \times N$ similarity matrix divided by a learned temperature is trained with cross-entropy along rows and columns, so each image picks its caption and each caption its image. Zero-shot classification embeds a prompt per class ("a photo of a {label}") and picks the most similar; averaging several templates (prompt ensembling) helps further. SigLIP replaces the batch softmax with an independent sigmoid loss per pair, with a learned bias for the heavy class imbalance: no batch-wide normalisation, cheaper to shard across devices, and per-pair probabilities.

Lesson: [Multimodal 01 · Vision transformers and CLIP](09-multimodal-and-world-models/01_vision_transformers_and_clip.ipynb)
</details>

**Q68. Describe a LLaVA-style vision–language model and how real VLMs handle high-resolution images.**

<details><summary>Answer</summary>

A frozen image encoder (a CLIP or SigLIP ViT) produces patch features; a projector (linear or a two-layer MLP) maps them into the LLM's embedding space as visual tokens; they are prepended to the text and a decoder LLM answers. Training has two stages: align the projector on image–caption pairs with encoder and LLM frozen, then visual instruction tuning of projector and LLM. For detail, models tile large images into encoder-sized crops plus a thumbnail (InternVL), or encode at native resolution with one token per 28 × 28 pixels (Qwen2-VL onwards), and compress tokens (pixel shuffle); token count drives cost, so budgets are capped per image.

Lesson: [Multimodal 02 · Vision language models](09-multimodal-and-world-models/02_vision_language_models.ipynb)
</details>

**Q69. What is a JEPA, how does it differ from a masked autoencoder, and how is collapse prevented?**

<details><summary>Answer</summary>

Both hide part of the input and predict it from the rest. A masked autoencoder predicts the hidden **pixels**; a joint-embedding predictive architecture predicts their **embeddings**, as produced by a target encoder that sees the full input, so it can ignore unpredictable detail. Because the model defines its own targets, it can collapse (a constant embedding makes the loss zero). I-JEPA prevents this with stop-gradient on the targets and a slowly updated EMA target encoder plus an asymmetric predictor; LeJEPA replaces those heuristics with SIGReg, a regulariser that pushes embeddings toward an isotropic Gaussian. Monitor embedding spread and linear probes, not the loss.

Lesson: [Multimodal 03 · JEPA and world models](09-multimodal-and-world-models/03_jepa_and_world_models.ipynb)
</details>

**Q70. What is a world model, how do you plan with one, and how do Genie-style and JEPA world models differ?**

<details><summary>Answer</summary>

A world model predicts the next state, observation or latent state given the current one and an action. Planning simulates candidate action sequences inside it and picks the best under a cost, typically with the cross-entropy method inside model-predictive control: execute the first action, observe, replan, which keeps compounding errors small. Generative world models (Genie) predict future frames conditioned on actions: explorable, renderable simulators, but expensive per step. JEPA world models (V-JEPA 2-AC, LeWorldModel) predict future embeddings: cheap enough to plan with in real time on a robot, but their imagination cannot be viewed directly.

Lesson: [Multimodal 03 · JEPA and world models](09-multimodal-and-world-models/03_jepa_and_world_models.ipynb)
</details>

**Q71. Why do speech models use log-mel spectrograms, what are audio tokens, and how do voice assistants generate speech?**

<details><summary>Answer</summary>

A waveform's samples vary with phase and exact frequency; the short-time Fourier transform shows which frequencies sound when, a mel filterbank spaces them like human hearing, and the log compresses loudness, giving a compact image-like input (Whisper: 80 or 128 bands, 10 ms hop). Neural codecs (SoundStream, EnCodec, Mimi) encode audio into frames and quantise them with residual vector quantisation into a few codebook ids per frame: audio tokens that language models can generate (VALL-E for TTS). Voice assistants are either cascades (ASR → LLM → TTS: modular, but slower and losing tone) or end-to-end speech models (Moshi, Qwen-Omni) that read and write audio tokens directly with low latency.

Lesson: [Multimodal 04 · Speech and audio](09-multimodal-and-world-models/04_speech_and_audio.ipynb)
</details>
