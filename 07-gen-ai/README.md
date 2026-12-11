# 07 · Generative AI

> **Status: complete (2026-12-11).** All 55 lessons, the interview bank (71 questions) and nine dated frontier digests are written and checked; every notebook follows the [lesson format](../README.md#how-lessons-work), links to the next one, and runs on a CPU in under two minutes with offline data (no model downloads, no API keys; real framework and API code appears in labelled non-run blocks). **What's dated:** model, benchmark, API and framework facts carry "as of" dates in the lessons (verified November–December 2026); the [frontier log](10-frontier/README.md) records when each entry was added and last verified (snapshot 2026-12-11).

Generative AI from mechanics to the frontier: tokenization, sampling and a tiny GPT; BERT/GPT/MoE/state-space architectures; training, alignment and RL for reasoning; inference optimization; prompting and evaluation; RAG; agents; image generation; multimodal and world models (incl. VL-JEPA); and a dated log of frontier papers (DeepSeek, NCM, …) with links.

**Prerequisites:** [Deep learning](../06-deep-learning/README.md), especially attention and transformers.
**Format:** Notebooks for mechanics (from scratch, CPU-only); markdown for paper digests. Time-sensitive content is dated.

## Curriculum

### 01-llm-foundations

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [What is generative AI](01-llm-foundations/01_what_is_generative_ai.ipynb) | Core | notebook | generative vs discriminative; timeline from n-grams → RNN LMs → attention → transformers → GPT-3 → ChatGPT → reasoning models; capabilities and limits | ready |
| 02 | [Tokenization](01-llm-foundations/02_tokenization.ipynb) | Core | notebook | char/word/subword; BPE from scratch (merge-step visual); WordPiece; Unigram/SentencePiece; byte-level BPE; quirks (numbers, whitespace, multilingual cost) | ready |
| 03 | [Embeddings and vector spaces](01-llm-foundations/03_embeddings_and_vector_spaces.ipynb) | Core | notebook | token and positional embeddings; similarity; analogies; PCA/t-SNE views; sentence embeddings preview | ready |
| 04 | [Language modeling objective](01-llm-foundations/04_language_modeling_objective.ipynb) | Core | notebook | n-gram LM from scratch; bigram → MLP (makemore-style); next-token loss; perplexity; teacher forcing | ready |
| 05 | [Decoding and sampling](01-llm-foundations/05_decoding_and_sampling.ipynb) | Core | notebook | greedy; beam; temperature/top-k/top-p/min-p (distribution plots); repetition penalties; constrained/structured decoding | ready |
| 06 | [Scaling laws and emergence](01-llm-foundations/06_scaling_laws_and_emergence.ipynb) | Core | notebook | Kaplan vs Chinchilla (plots); compute-optimal training; data limits; emergence debate; inference-time scaling | ready |

### 02-architectures

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Modern decoder transformer](02-architectures/01_modern_decoder_transformer.ipynb) | Core | notebook | residual-stream view; pre-LN; RMSNorm; SwiGLU; parameter-count calculator; a nanoGPT-style tiny GPT trained on CPU | ready |
| 02 | [BERT and encoder models](02-architectures/02_bert_and_encoder_models.ipynb) | Core | notebook | MLM/NSP; [CLS] heads; RoBERTa/DistilBERT/DeBERTa/ModernBERT; retrieval embeddings; BERT vs GPT | ready |
| 03 | [GPT family and decoder only models](02-architectures/03_gpt_family_and_decoder_only_models.ipynb) | Core | notebook | causal mask (visual); GPT-1→4 evolution; chat models; open-weight families (Llama, Qwen, Mistral, DeepSeek, gpt-oss, …) in a dated table | ready |
| 04 | [Encoder decoder models](02-architectures/04_encoder_decoder_models.ipynb) | Core | notebook | T5, BART; where encoder-decoder still wins (translation, ASR/Whisper) | ready |
| 05 | [Positional encodings and long context](02-architectures/05_positional_encodings_and_long_context.ipynb) | Core | notebook | sinusoidal; learned; RoPE (rotation visual); ALiBi; PI/NTK/YaRN; needle-in-a-haystack; lost-in-the-middle | ready |
| 06 | [Attention variants and efficiency](02-architectures/06_attention_variants_and_efficiency.ipynb) | Core | notebook | MHA vs MQA vs GQA vs MLA (KV-cache size plot); sliding window; sparse attention (NSA, DeepSeek Sparse Attention); linear attention; FlashAttention's IO idea | ready |
| 07 | [Mixture of experts](02-architectures/07_mixture_of_experts.ipynb) | Core | notebook | top-k router from scratch (toy MoE); load-balancing losses vs aux-loss-free balancing; fine-grained + shared experts (DeepSeekMoE); capacity; expert parallelism; Switch → Mixtral → DeepSeek-V3 → Qwen3-MoE → gpt-oss | ready |
| 08 | [State space models and hybrids](02-architectures/08_state_space_models_and_hybrids.ipynb) | Stretch | notebook | S4 → Mamba → Mamba-2; RWKV; DeltaNet; hybrids (Jamba, Nemotron-H/3, Qwen3-Next, Kimi Linear), dated | ready |

### 03-training-and-alignment

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Pretraining at scale](03-training-and-alignment/01_pretraining_at_scale.ipynb) | Core | notebook | data pipelines (crawl, filter, dedupe, mixtures); parallelism (data/tensor/pipeline/expert; ZeRO/FSDP); BF16/FP8; loss spikes; the 6ND compute calculator | ready |
| 02 | [Supervised fine tuning](03-training-and-alignment/02_supervised_fine_tuning.ipynb) | Core | notebook | instruction tuning; chat templates; data quality; forgetting; full fine-tuning vs PEFT | ready |
| 03 | [PEFT LoRA QLoRA](03-training-and-alignment/03_peft_lora_qlora.ipynb) | Core | notebook | LoRA math (low-rank update visual, parameter savings); LoRA from scratch on a tiny model; QLoRA (NF4); adapters/prefix/prompt tuning; DoRA | ready |
| 04 | [RLHF](03-training-and-alignment/04_rlhf.ipynb) | Core | notebook | preference data; Bradley–Terry reward model; the PPO loop (diagram); KL penalty; reward hacking | ready |
| 05 | [Preference optimization](03-training-and-alignment/05_preference_optimization.ipynb) | Core | notebook | DPO idea; IPO/KTO/ORPO/SimPO; online vs offline | ready |
| 06 | [RL for reasoning](03-training-and-alignment/06_rl_for_reasoning.ipynb) | Core | notebook | o1 and R1; GRPO (group-relative advantage visual); RLVR; R1-Zero; DAPO/Dr.GRPO/GSPO; test-time compute; process vs outcome rewards | ready |
| 07 | [Distillation and compression](03-training-and-alignment/07_distillation_and_compression.ipynb) | Stretch | notebook | knowledge distillation; reasoning distillation; pruning; small language models | ready |

### 04-inference-and-serving

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Inference fundamentals](04-inference-and-serving/01_inference_fundamentals.ipynb) | Core | notebook | prefill vs decode; KV cache (memory calculator + plot); TTFT/TPOT/throughput; memory-bound vs compute-bound (roofline idea) | ready |
| 02 | [Quantization](04-inference-and-serving/02_quantization.ipynb) | Core | notebook | FP32/BF16/FP8/INT8/INT4/FP4/MXFP4; quantisation-error visual; GPTQ/AWQ/SmoothQuant; QAT; GGUF/llama.cpp; KV-cache quantisation | ready |
| 03 | [Serving systems](04-inference-and-serving/03_serving_systems.ipynb) | Core | notebook | continuous batching (visual); PagedAttention/vLLM; prefix caching; SGLang; TensorRT-LLM; disaggregated prefill/decode | ready |
| 04 | [Speculative decoding](04-inference-and-serving/04_speculative_decoding.ipynb) | Core | notebook | draft-and-verify (visual); acceptance-rate math; Medusa; EAGLE; multi-token prediction | ready |
| 05 | [Cost and latency engineering](04-inference-and-serving/05_cost_and_latency_engineering.ipynb) | Core | notebook | routing and cascades; semantic and prompt caching; batch APIs; model-size choice | ready |

### 05-prompting-and-evaluation

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Prompt engineering](05-prompting-and-evaluation/01_prompt_engineering.ipynb) | Core | notebook | instructions; few-shot; chain-of-thought; self-consistency; decomposition; JSON-schema outputs; prompt-injection awareness | ready |
| 02 | [Evaluating LLMs](05-prompting-and-evaluation/02_evaluating_llms.ipynb) | Core | notebook | benchmark landscape (dated); contamination; LLM-as-judge and its biases; human evaluation; BLEU/ROUGE/BERTScore; building an eval set and harness | ready |
| 03 | [Hallucinations safety and guardrails](05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb) | Core | notebook | causes; mitigations (grounding, citations, abstention, verification); jailbreaks; guardrails; red teaming | ready |

### 06-rag

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Why RAG](06-rag/01_why_rag.ipynb) | Core | notebook | RAG vs fine-tuning vs long context; pipeline diagram | ready |
| 02 | [Chunking and embeddings](06-rag/02_chunking_and_embeddings.ipynb) | Core | notebook | chunking strategies (visual); embedding models; cosine similarity; normalisation | ready |
| 03 | [Vector search and ANN](06-rag/03_vector_search_and_ann.ipynb) | Core | notebook | exact vs approximate search; HNSW (graph visual); IVF; product quantisation; vector DB landscape (dated) | ready |
| 04 | [Sparse retrieval BM25](06-rag/04_sparse_retrieval_bm25.ipynb) | Core | notebook | TF-IDF → BM25 from scratch; when lexical search wins | ready |
| 05 | [Hybrid search and fusion](06-rag/05_hybrid_search_and_fusion.ipynb) | Core | notebook | RRF; score normalisation (DBSF); weighting; evaluation | ready |
| 06 | [Reranking and generation](06-rag/06_reranking_and_generation.ipynb) | Core | notebook | bi- vs cross-encoders; rerankers; context assembly; citations | ready |
| 07 | [RAG evaluation and failure modes](06-rag/07_rag_evaluation_and_failure_modes.ipynb) | Core | notebook | recall@k/MRR/nDCG; faithfulness and answer relevance; failure taxonomy; debugging | ready |
| 08 | [Advanced RAG](06-rag/08_advanced_rag.ipynb) | Core | notebook | query rewriting; HyDE; multi-query; hierarchical retrieval; GraphRAG; agentic RAG | ready |

### 07-agents

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [What are agents](07-agents/01_what_are_agents.ipynb) | Core | notebook | the ReAct loop from scratch with a scripted fake LLM (deterministic); agent vs workflow | ready |
| 02 | [Tool use and function calling](07-agents/02_tool_use_and_function_calling.ipynb) | Core | notebook | tool schemas; tool selection; parallel calls; error handling | ready |
| 03 | [Memory planning and reflection](07-agents/03_memory_planning_and_reflection.ipynb) | Core | notebook | memory types; plan-and-execute; reflection; context engineering | ready |
| 04 | [LangChain building blocks](07-agents/04_langchain_building_blocks.ipynb) | Stretch | notebook | prompts, models, tools, LCEL | ready |
| 05 | [LangGraph orchestration](07-agents/05_langgraph_orchestration.ipynb) | Stretch | notebook | state graphs; checkpoints; human-in-the-loop | ready |
| 06 | [Multi agent systems](07-agents/06_multi_agent_systems.ipynb) | Core | notebook | supervisor/hierarchical/debate patterns; failure modes | ready |
| 07 | [Protocols MCP and A2A](07-agents/07_protocols_mcp_and_a2a.ipynb) | Core | notebook | MCP servers, tools and resources; A2A; interoperability (dated) | ready |
| 08 | [Agent evaluation and safety](07-agents/08_agent_evaluation_and_safety.ipynb) | Core | notebook | task and trajectory evals; sandboxing; permissions; prompt injection; cost control | ready |

### 08-image-generation

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Generative model families](08-image-generation/01_generative_model_families.ipynb) | Core | notebook | autoregressive, VAE, GAN, flows, diffusion, flow matching: comparison table and timeline | ready |
| 02 | [Diffusion from scratch](08-image-generation/02_diffusion_from_scratch.ipynb) | Core | notebook | forward noising (visual); reverse process; DDPM noise-prediction loss; DDIM; a toy 2-D diffusion trained on CPU (denoising-trajectory plot) | ready |
| 03 | [Latent diffusion and stable diffusion](08-image-generation/03_latent_diffusion_and_stable_diffusion.ipynb) | Core | notebook | VAE latents; U-Net; CLIP text conditioning via cross-attention; classifier-free guidance (guidance-scale visual); schedulers | ready |
| 04 | [Diffusion transformers and flow matching](08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb) | Core | notebook | DiT; rectified flow / flow matching (straight-path visual); SD3 (MMDiT); FLUX; consistency models and latent consistency models; score-based models (NCSN/SDE) | ready |
| 05 | [Autoregressive and unified image generation](08-image-generation/05_autoregressive_and_unified_image_generation.ipynb) | Core | notebook | DALL·E 1; Parti; MaskGIT/MUSE; **VAR (next-scale prediction)**, which NCM builds on; native image generation in LLMs; Janus/Transfusion | ready |
| 06 | [Control editing and video](08-image-generation/06_control_editing_and_video.ipynb) | Stretch | notebook | ControlNet; IP-Adapter; LoRA/DreamBooth; InstructPix2Pix; video models (Sora, Veo, Wan), dated | ready |

### 09-multimodal-and-world-models

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Vision transformers and CLIP](09-multimodal-and-world-models/01_vision_transformers_and_clip.ipynb) | Core | notebook | ViT patches (visual); CLIP contrastive similarity matrix; zero-shot classification; SigLIP | ready |
| 02 | [Vision language models](09-multimodal-and-world-models/02_vision_language_models.ipynb) | Core | notebook | LLaVA-style encoder + projector + LLM; Qwen-VL/InternVL; visual instruction tuning; OCR-free documents (DeepSeek-OCR, dated) | ready |
| 03 | [JEPA and world models](09-multimodal-and-world-models/03_jepa_and_world_models.ipynb) | Core | notebook | predicting in embedding space vs pixel space (visual); I-JEPA → V-JEPA → V-JEPA 2 → **VL-JEPA** (arXiv 2512.10942) → LeJEPA; world models for planning (dated) | ready |
| 04 | [Speech and audio](09-multimodal-and-world-models/04_speech_and_audio.ipynb) | Stretch | notebook | Whisper; TTS; speech-to-speech; audio tokenizers | ready |

### 10-frontier

Dated, append-only log of important papers — start at the [frontier index](10-frontier/README.md) (snapshot 2026-12-11).

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| — | [DeepSeek](10-frontier/deepseek.md) | Core | markdown | DeepSeek's innovations 2024–2026 (MoE, MLA, GRPO, MTP, FP8, R1, sparse attention, OCR, mHC, Engram, V4), dated, with paper links | ready |
| — | [Latent and concept level models](10-frontier/latent_and_concept_level_models.md) | Core | markdown | Large Concept Models (Meta), Coconut, CoCoMix, Byte Latent Transformer, HRM, TRM, CALM, **NCM — Next-Concept Modeling** (Hazy Research / Together AI, arXiv Oct 2026), diffusion LLMs (LLaDA, Mercury, Gemini Diffusion) | ready |
| — | [Reasoning and test time compute](10-frontier/reasoning_and_test_time_compute.md) | Core | markdown | o1, R1, s1, RLVR, GRPO variants, process reward models, thinking budgets | ready |
| — | [Efficient architectures](10-frontier/efficient_architectures.md) | Core | markdown | SSM/hybrid/linear/sparse attention, MoE trends, mHC/hyper-connections, "scaling embeddings vs experts" (2026) | ready |
| — | [World models and JEPA](10-frontier/world_models_and_jepa.md) | Core | markdown | the JEPA lineage + world models (Genie etc.) | ready |
| — | [Image and video generation](10-frontier/image_and_video_generation.md) | Core | markdown | milestone digest | ready |
| — | [Training and optimizers](10-frontier/training_and_optimizers.md) | Core | markdown | Muon, FP8/FP4 training, data curation | ready |
| — | [Agents and tooling](10-frontier/agents_and_tooling.md) | Core | markdown | MCP, computer use, coding agents, agent benchmarks | ready |
| — | [Open models timeline](10-frontier/open_models_timeline.md) | Core | markdown | dated table of major model releases 2023–2026 | ready |

## Track files

- [Interview question bank](interview.md) — 71 questions with collapsible answers, grouped by section (LLM foundations → multimodal and world models), each linked to the lesson that teaches it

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
- [Next-Concept Modeling: Fast, Parallel Coarse-to-Fine Text Generation (arXiv 2610.14162)](https://arxiv.org/abs/2610.14162)
- [DeepSeek GitHub org](https://github.com/deepseek-ai)
