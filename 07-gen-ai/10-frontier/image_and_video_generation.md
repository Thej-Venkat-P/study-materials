# Image and video generation — a dated digest of the milestones, 2020–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (papers checked against their arXiv abstracts, products against the official announcement, model card or model page) · Index: [frontier log](README.md)

In six years image generation went from blurry 32×32 thumbnails to photorealistic pictures, legible text, conversational editing and minute-long videos with sound. The [image generation section](../08-image-generation/01_generative_model_families.ipynb) of this track teaches the mechanics from scratch. This digest is the dated map of the milestones behind them, along three threads:
- **Denoising.** Diffusion models learn to remove noise step by step. Moving them into a compressed **latent space** made them cheap (Stable Diffusion); a **transformer** backbone (DiT) and a **straight-path objective** (rectified flow and flow matching) made them scale (SD3, FLUX); **distillation** made them fast (consistency models).
- **Prediction.** Treat an image as a sequence of discrete **tokens** and predict it like text: one token at a time (Parti), many at once (MUSE) or one resolution at a time (VAR). The same idea lets one multimodal LLM both read and draw images (Transfusion, Janus, GPT-4o, Nano Banana).
- **Time.** Video models apply the denoising recipe to "spacetime patches" (Sora, Movie Gen, HunyuanVideo, Wan). Since 2025 they generate sound too (Veo 3, Sora 2), and by 2026 they're merging into general multimodal models (Gemini Omni).

Each entry gives the problem, the idea in plain words, why it matters, the authors' or vendor's headline numbers (reported, not independently verified) and links. Closed products publish little: where the architecture is not disclosed, this digest says so rather than guessing. Entries are oldest first; new ones are appended at the bottom.

## Timeline

```mermaid
timeline
    title Image and video generation milestones
    2020-06 : DDPM - diffusion becomes competitive
    2021-12 : Latent diffusion - denoise in a compressed latent space
    2022-06 : Parti - 20B autoregressive text-to-image
    2022-08 : Stable Diffusion - open weights for everyone
    2022-12 : DiT - transformers replace the U-Net
    2023-01 : MUSE - parallel masked token decoding
    2023-03 : Consistency models - one- to few-step generation
    2024-02 : Sora - video as spacetime patches
    2024-03 : Stable Diffusion 3 - rectified-flow transformer, MMDiT
    2024-04 : VAR - next-scale prediction
    2024-08 : FLUX.1 - 12B rectified-flow transformer : Transfusion - next token plus diffusion in one model
    2024-10 : Movie Gen - 30B video model with audio : Janus - unified understanding and generation
    2025-02 : Wan 2.1 - open video models
    2025-03 : GPT-4o image generation - drawing inside the chat model
    2025-05 : Veo 3 - video with native sound
    2025-09 : Sora 2 - video with synchronised audio
    2025-11 : FLUX.2 - 32B open-weight model : Nano Banana Pro - grounded image generation
    2026-04 : ChatGPT Images 2.0 - thinking before drawing
    2026-05 : Gemini Omni - any input to video
    2026-08 : Wan 3.0 - 30-second clips from many inputs
```

How the standard text-to-image recipe changed, part by part:

```mermaid
flowchart LR
    A["DDPM (2020)<br/>pixels, U-Net, 1000 steps"] --> B["Latent diffusion (2021-22)<br/>VAE latents, text cross-attention"]
    B --> C["DiT (2022)<br/>transformer on latent patches"]
    C --> D["SD3 and FLUX (2024)<br/>rectified flow, joint text-image attention"]
    D --> E["FLUX.2, Kontext (2025)<br/>editing and references in one model"]
    B --> F["Consistency and adversarial distillation (2023)<br/>1 to 4 steps"]
```

## Entries

### DDPM — denoising diffusion becomes a serious image generator

- **Paper date:** 2020-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Jonathan Ho, Ajay Jain and Pieter Abbeel (UC Berkeley).
- **Problem:** GANs produced the sharpest images but were unstable to train and often missed parts of the data ("mode collapse"). Likelihood-based models were stable but blurry.
- **Idea, in plain words:** destroy images by adding a little Gaussian noise over many steps, and train a network to **predict the noise** that was added at any step. To generate, start from pure noise and remove it step by step. The paper connects this to denoising score matching, which explains why the simple "predict the noise" loss works.
- **Why it matters:** it is the starting point of every diffusion model in this digest. The loss is stable and the samples are diverse.
- **Reported results:** a state-of-the-art **FID of 3.17** on unconditional CIFAR-10 (Inception score 9.46); on 256×256 LSUN, quality similar to ProgressiveGAN.
- **Caveats:** sampling took 1,000 network evaluations, which is why "fewer steps" became a research thread of its own (DDIM, then consistency models below).
- **Links:** [Denoising Diffusion Probabilistic Models (arXiv 2006.11239)](https://arxiv.org/abs/2006.11239)
- **Related lessons:** Gen AI › [Diffusion from scratch](../08-image-generation/02_diffusion_from_scratch.ipynb).

### Latent diffusion and Stable Diffusion — diffusion in a compressed space, with open weights

- **Paper date:** 2021-12 (paper); 2022-08 (Stable Diffusion public release) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** LMU Munich and Heidelberg University (Ommer lab) with Runway; Stable Diffusion released with Stability AI.
- **Problem:** pixel-space diffusion was very expensive. Training powerful models took hundreds of GPU-days, and every sampling step processed every pixel.
- **Idea, in plain words:**
  - Train an **autoencoder** once to compress images into a small latent grid and back.
  - Run diffusion **only in that latent space**, where each number carries meaning rather than pixel noise.
  - Add **cross-attention** layers so that text (or other inputs) can steer the denoiser.
- **Why it matters:** latent diffusion made high-resolution text-to-image generation affordable. As **Stable Diffusion**, released with open weights in August 2022, it ran on consumer GPUs and launched an ecosystem of fine-tunes, ControlNets and LoRAs.
- **Reported results:** a new state of the art for inpainting, and competitive results on unconditional generation, scene synthesis and super-resolution, at much lower compute than pixel-based diffusion.
- **Links:** [High-Resolution Image Synthesis with Latent Diffusion Models (arXiv 2112.10752)](https://arxiv.org/abs/2112.10752) · [Stable Diffusion public release](https://stability.ai/news/stable-diffusion-public-release) · [code](https://github.com/CompVis/latent-diffusion)
- **Related lessons:** Gen AI › [Latent diffusion and Stable Diffusion](../08-image-generation/03_latent_diffusion_and_stable_diffusion.ipynb); [Control, editing and video (ControlNet, LoRA)](../08-image-generation/06_control_editing_and_video.ipynb).

### Parti and MUSE — text-to-image as token prediction

- **Paper dates:** 2022-06 (Parti) and 2023-01 (MUSE) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google Research.
- **Problem:** can the recipe that scaled language models (predict discrete tokens with a big transformer) also produce high-quality images?
- **Idea, in plain words:** a **ViT-VQGAN tokenizer** turns an image into a grid of discrete codes, like words.
  - **Parti** treats text-to-image as **translation**: an encoder–decoder transformer reads the caption and writes the image tokens one at a time.
  - **MUSE** instead hides random image tokens and trains a transformer to fill them in, conditioned on a frozen LLM's text embedding. At generation time it unmasks **many tokens per step**, as MaskGIT does.
- **Why it matters:** Parti showed that quality, text rendering and composition improve steadily with model size, as in LLMs. MUSE showed that parallel decoding makes token models fast. Both ideas return later in VAR and in natively multimodal LLMs.
- **Reported results:**
  - **Parti:** scaled to **20B parameters**; zero-shot FID 7.23 and fine-tuned FID 3.22 on MS-COCO. It introduced the PartiPrompts benchmark (1,600+ prompts).
  - **MUSE:** the 900M model reaches FID 6.06 on CC3M; the 3B model reaches zero-shot COCO FID 7.88. The authors report it is much more efficient than pixel-space diffusion and autoregressive models.
- **Caveats:** neither model's weights were released.
- **Links:** [Scaling Autoregressive Models for Content-Rich Text-to-Image Generation (arXiv 2206.10789)](https://arxiv.org/abs/2206.10789) · [Muse: Text-To-Image Generation via Masked Generative Transformers (arXiv 2301.00704)](https://arxiv.org/abs/2301.00704)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (sections 2–3)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb).

### DiT — diffusion transformers replace the U-Net

- **Paper date:** 2022-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** William Peebles and Saining Xie (UC Berkeley and New York University).
- **Problem:** diffusion models used convolutional U-Nets, so they couldn't simply reuse the scaling recipes and engineering of transformers.
- **Idea, in plain words:** cut the latent image into **patches**, treat them as tokens, and denoise with a plain transformer. The time step and class label condition every block through **adaptive layer norm** ("adaLN-Zero", which starts each block as the identity).
- **Why it matters:** the architecture under Sora, Stable Diffusion 3, FLUX and most video models. It also showed that image quality tracks **compute (Gflops)** smoothly, as in LLM scaling laws.
- **Reported results:** models with more Gflops consistently have lower FID. DiT-XL/2 reaches a state-of-the-art **FID of 2.27** on class-conditional ImageNet 256×256.
- **Links:** [Scalable Diffusion Models with Transformers (arXiv 2212.09748)](https://arxiv.org/abs/2212.09748) · [code](https://github.com/facebookresearch/DiT)
- **Related lessons:** Gen AI › [Diffusion transformers and flow matching (section 6 builds a tiny DiT)](../08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb).

### Consistency models and few-step distillation — from dozens of steps to one

- **Paper dates:** 2023-03 (consistency models); 2023-10 (latent consistency models); 2023-11 (adversarial diffusion distillation) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI (consistency models); Tsinghua University (latent consistency models); Stability AI (adversarial diffusion distillation, ADD).
- **Problem:** even with good samplers, diffusion needs 20–50 network evaluations per image, which is too slow for real-time use.
- **Idea, in plain words:**
  - **Consistency models** learn a function that maps **any point on a denoising path straight to the path's end**, so one step can produce a sample. More steps (re-noise, jump again) trade compute for quality.
  - **Latent consistency models (LCM)** distil this into Stable Diffusion's latent space for 2–4-step generation.
  - **ADD** combines distillation from a teacher with a **GAN-style critic**, so that one-step images stay sharp (SDXL Turbo).
- **Why it matters:** few-step generation is now standard. FLUX.1 [schnell] and many "turbo" or "lightning" models use these ideas, and they made interactive image generation possible.
- **Reported results:**
  - **Consistency models:** one-step FID 3.55 on CIFAR-10 and 6.20 on ImageNet 64×64.
  - **LCM:** a 768×768, 2–4-step model distilled in only **32 A100 GPU-hours**.
  - **ADD:** in one step beats GANs and LCMs, and in four steps reaches SDXL quality.
- **Caveats:** distilled models lose some diversity and are tied to their teacher.
- **Links:** [Consistency Models (arXiv 2303.01469)](https://arxiv.org/abs/2303.01469) · [Latent Consistency Models: Synthesizing High-Resolution Images with Few-Step Inference (arXiv 2310.04378)](https://arxiv.org/abs/2310.04378) · [Adversarial Diffusion Distillation (arXiv 2311.17042)](https://arxiv.org/abs/2311.17042)
- **Related lessons:** Gen AI › [Diffusion transformers and flow matching (section 5)](../08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb).

### Sora — video generation as a diffusion transformer over spacetime patches

- **Date:** 2024-02 (technical report) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI.
- **Problem:** earlier video models produced a few seconds of low-resolution, often incoherent video.
- **Idea, in plain words:** compress videos in space **and** time with a video autoencoder, cut the latent into **spacetime patches** (small blocks spanning a few frames and pixels) and denoise them with a **diffusion transformer**. Training on videos of many sizes, durations and aspect ratios, with re-captioned text, lets one model handle them all.
- **Why it matters:** it set the template that nearly every later video model follows, and it framed video models as potential "world simulators", a theme of the [world models digest](world_models_and_jepa.md).
- **Reported results:** OpenAI's report shows minute-long, high-definition clips with largely consistent objects, but gives no benchmark numbers.
- **Caveats:** a report with samples, not a paper. OpenAI disclosed no model size, data or evaluation, and the report itself lists failures such as wrong physics.
- **Links:** [Video generation models as world simulators](https://openai.com/index/video-generation-models-as-world-simulators/)
- **Related lessons:** Gen AI › [Control, editing and video (section 6)](../08-image-generation/06_control_editing_and_video.ipynb).

### Stable Diffusion 3 — rectified flow and joint text–image attention

- **Paper date:** 2024-03 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Stability AI.
- **Problem:** two 2022 papers had proposed joining noise and data by **straight lines** and learning the velocity along them: [Flow Straight and Fast: Learning to Generate and Transfer Data with Rectified Flow (arXiv 2209.03003)](https://arxiv.org/abs/2209.03003) and [Flow Matching for Generative Modeling (arXiv 2210.02747)](https://arxiv.org/abs/2210.02747). Straighter paths should need fewer sampling steps, but it was not yet established that this works best for large text-to-image models.
- **Idea, in plain words:**
  - Train with the **rectified-flow** objective, but sample training time steps from a distribution that concentrates on the hard middle of the path (logit-normal).
  - **MMDiT** architecture: text tokens and image tokens keep **separate weights** but meet in one **joint attention**, so information flows both ways instead of the image only "reading" the text through cross-attention.
- **Why it matters:** it established rectified flow plus a transformer as the modern recipe, which FLUX and many video models adopted.
- **Reported results:** in a large study, the authors report their rectified-flow variant beats established diffusion formulations for high-resolution text-to-image. The architecture follows predictable scaling trends (lower validation loss, better images), and the largest models (8B parameters) beat the state-of-the-art models of the time in the authors' human-preference evaluations.
- **Links:** [Scaling Rectified Flow Transformers for High-Resolution Image Synthesis (arXiv 2403.03206)](https://arxiv.org/abs/2403.03206)
- **Related lessons:** Gen AI › [Diffusion transformers and flow matching (sections 1–2, 7)](../08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb).

### VAR — next-scale prediction makes autoregressive image models competitive

- **Paper date:** 2024-04 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Peking University and ByteDance.
- **Problem:** autoregressive image models predicted tokens in raster order (left to right, top to bottom). That is slow, ignores the 2-D structure of images, and they trailed diffusion in quality.
- **Idea, in plain words:** represent an image as a stack of token maps of **increasing resolution** (1×1, 2×2, … 16×16), each encoding what the coarser ones missed (multi-scale residual quantisation). A transformer predicts **each whole map in one pass**, conditioned on all coarser maps. It's like sketching a picture: rough composition first, details last.
- **Why it matters:** for the first time, GPT-style models beat diffusion transformers on ImageNet, with LLM-like scaling laws. It won a NeurIPS 2024 best paper award, and its coarse-to-fine idea was carried to text by [NCM in 2026](latent_and_concept_level_models.md).
- **Reported results:** on ImageNet 256×256, FID improves from 18.65 (autoregressive baseline) to **1.73**, with about **20× faster inference**. Scaling shows power laws with correlation near −0.998.
- **Links:** [Visual Autoregressive Modeling: Scalable Image Generation via Next-Scale Prediction (arXiv 2404.02905)](https://arxiv.org/abs/2404.02905) · [code](https://github.com/FoundationVision/VAR)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (section 4)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb).

### FLUX — the open rectified-flow transformers, from FLUX.1 to FLUX.2

- **Date:** 2024-08 (FLUX.1); 2025-06 (FLUX.1 Kontext report); 2025-11 (FLUX.2) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Black Forest Labs, whose team includes authors of latent diffusion and Stable Diffusion 3.
- **Problem:** open image models trailed closed ones on prompt following, text rendering and editing.
- **Idea, in plain words:**
  - **FLUX.1** is a **12B-parameter rectified-flow transformer**. "Double-stream" blocks keep separate weights per modality (as in MMDiT); "single-stream" blocks then process the joined sequence with shared weights. [dev] distils guidance into the model, and [schnell] is distilled to 1–4 steps.
  - **FLUX.1 Kontext** adds editing by **concatenating** the input image's tokens to the sequence, so one model both generates and edits.
  - **FLUX.2** couples a **Mistral-3 24B vision-language model** with a rectified-flow transformer and a retrained VAE.
- **Why it matters:** a widely used open-weight image family since 2024, and a public reference for the rectified-flow transformer recipe.
- **Reported results:**
  - **Kontext:** the authors report better character consistency across multiple editing turns, with competitive quality and much faster generation; they introduce KontextBench (1,026 image–prompt pairs).
  - **FLUX.2:** [dev] is a **32B** open-weight model (a commercial licence is needed for commercial use), with up to **10 reference images** and **4-megapixel** output. Smaller FLUX.2 [klein] models (4B and 9B) followed in January 2026.
- **Links:** [FLUX.1 Kontext: Flow Matching for In-Context Image Generation and Editing in Latent Space (arXiv 2506.15742)](https://arxiv.org/abs/2506.15742) · [FLUX.2 announcement](https://bfl.ai/blog/flux-2) · [FLUX.1 code](https://github.com/black-forest-labs/flux)
- **Related lessons:** Gen AI › [Diffusion transformers and flow matching (section 7)](../08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb).

### Unified models — one transformer that reads and draws (Transfusion, Janus, BAGEL)

- **Paper dates:** 2024-08 (Transfusion), 2024-10 (Janus), 2025-01 (Janus-Pro), 2025-05 (BAGEL) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta (Transfusion); DeepSeek (Janus, Janus-Pro); ByteDance (BAGEL).
- **Problem:** image understanding (a VLM) and image generation (a diffusion model) lived in separate models. A single model could share knowledge between them and edit images in conversation.
- **Idea, in plain words:** three different answers to "how do images enter one transformer?":
  - **Transfusion:** text gets a **next-token loss** and continuous image patches get a **diffusion loss**, in the same transformer and the same sequence.
  - **Janus:** one autoregressive transformer, but **separate visual encoders**, semantic features for understanding and VQ tokens for generation, because the two tasks need different detail.
  - **BAGEL:** a decoder-only, mixture-of-transformers model pre-trained on trillions of interleaved text, image, video and web tokens.
- **Why it matters:** the open research behind "native image generation" in assistants (next entry).
- **Reported results:**
  - **Transfusion:** scales significantly better than quantising images into discrete tokens; a 7B model trained on 2T multimodal tokens matches similar-scale diffusion and language models.
  - **Janus:** surpasses previous unified models and matches or beats task-specific ones.
  - **BAGEL:** reports emerging abilities such as free-form image manipulation and future-frame prediction.
- **Links:** [Transfusion: Predict the Next Token and Diffuse Images with One Multi-Modal Model (arXiv 2408.11039)](https://arxiv.org/abs/2408.11039) · [Janus: Decoupling Visual Encoding for Unified Multimodal Understanding and Generation (arXiv 2410.13848)](https://arxiv.org/abs/2410.13848) · [Janus-Pro: Unified Multimodal Understanding and Generation with Data and Model Scaling (arXiv 2501.17811)](https://arxiv.org/abs/2501.17811) · [Emerging Properties in Unified Multimodal Pretraining (arXiv 2505.14683)](https://arxiv.org/abs/2505.14683)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (section 5)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb); [Vision-language models](../09-multimodal-and-world-models/02_vision_language_models.ipynb).

### Video models with published reports — Movie Gen, HunyuanVideo and Wan

- **Paper dates:** 2024-10 (Movie Gen), 2024-12 (HunyuanVideo), 2025-02 (Wan 2.1 release; report 2025-03) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta (Movie Gen); Tencent (HunyuanVideo); Alibaba (Wan).
- **Problem:** after Sora, the leading video models were closed and undocumented, leaving researchers without a public recipe.
- **Idea, in plain words:** all three are latent **diffusion transformers** trained with flow matching or rectified flow on spacetime patches. Their detailed reports cover data curation, a video VAE, progressive training from low to high resolution, and the parallelism needed to train them.
- **Why it matters:** they turned video generation into an open science. HunyuanVideo and Wan released **open weights**, so researchers and start-ups could build on frontier-class video models.
- **Reported results:**
  - **Movie Gen:** a **30B** transformer generating 1080p video; 16 seconds at 16 frames/s from a 73K-token context, plus a separate audio model.
  - **HunyuanVideo:** **over 13B** parameters, then the largest open video model. In professional evaluations, the authors report it beats Runway Gen-3 and Luma 1.6.
  - **Wan:** **1.3B and 14B** models. The 1.3B model needs only 8.19 GB of VRAM. The authors report the 14B model outperforms open and commercial models on their benchmarks. Alibaba's releases continued up to Wan2.7-Video before Wan 3.0 (last entry).
- **Caveats:** the "beats commercial models" claims use the authors' own or crowd evaluations, not a shared benchmark.
- **Links:** [Movie Gen: A Cast of Media Foundation Models (arXiv 2410.13720)](https://arxiv.org/abs/2410.13720) · [HunyuanVideo: A Systematic Framework For Large Video Generative Models (arXiv 2412.03603)](https://arxiv.org/abs/2412.03603) · [Wan: Open and Advanced Large-Scale Video Generative Models (arXiv 2503.20314)](https://arxiv.org/abs/2503.20314)
- **Related lessons:** Gen AI › [Control, editing and video (dated video table)](../08-image-generation/06_control_editing_and_video.ipynb).

### Native image generation in assistants — GPT-4o, Nano Banana and their successors

- **Dates:** 2025-03 (GPT-4o image generation), 2025-08 (Nano Banana), 2025-11 (Nano Banana Pro), 2026-02 (Nano Banana 2), 2026-04 (ChatGPT Images 2.0), 2026-09 (ChatGPT Images 2.5) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI; Google (Gemini image models, nicknamed "Nano Banana").
- **Problem:** separate image models called from a chatbot (such as DALL·E 3 in ChatGPT) couldn't use the conversation's context well. They struggled with long instructions, exact text and consistent edits.
- **Idea, in plain words:** let the **multimodal LLM itself** generate the image, so the network that reads the whole chat also draws. Users can then edit by talking ("make the sign say OPEN, keep everything else"). Later versions **reason or search before drawing**.
- **Why it matters:** image generation became a feature of general assistants rather than a separate pipeline, and text rendering, editing and instruction following improved sharply.
- **What the vendors report:**
  - **GPT-4o image generation (March 2025)** replaced DALL·E 3 in ChatGPT, with better text rendering and multi-turn editing.
  - **Gemini 2.5 Flash Image** ("Nano Banana", August 2025) was followed by **Nano Banana Pro** (Gemini 3 Pro Image, November 2025), which can ground images in Google Search results.
  - **Nano Banana 2** (Gemini 3.1 Flash Image, 2026-02-26) brings Pro-level abilities at Flash speed, with output from 512 px to 4K and subject consistency for up to five characters.
  - **ChatGPT Images 2.0** (the `gpt-image-2` model, April 2026) adds a "thinking" mode that plans before drawing.
  - **ChatGPT Images 2.5** (2026-09-08; API models GPT-Image-2.5 Flare and Sunburst) cuts latency by up to 50 % versus Images 2.0.
- **Caveats:** **none of these vendors documents its architecture**. OpenAI's GPT-4o launch page only sketches a pipeline; treat any confident architectural description as speculation. Quality claims are the vendors' own.
- **Links:** [Introducing 4o Image Generation](https://openai.com/index/introducing-4o-image-generation/) · [Nano Banana Pro](https://blog.google/innovation-and-ai/products/nano-banana-pro/) · [Nano Banana 2](https://blog.google/innovation-and-ai/technology/ai/nano-banana-2/) · [Introducing ChatGPT Images 2.0](https://openai.com/index/introducing-chatgpt-images-2-0/) · [Introducing ChatGPT Images 2.5](https://openai.com/index/introducing-chatgpt-images-2-5/)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (section 5)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb).

### Video with sound — Veo 3 and Sora 2

- **Dates:** 2025-05 (Veo 3), 2025-09 (Sora 2), 2025-10 (Veo 3.1) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind (Veo); OpenAI (Sora 2).
- **Problem:** video models produced silent clips; sound had to be added by a separate tool and synchronised by hand.
- **Idea, in plain words:** generate **video and audio together**: sound effects, ambient noise and dialogue matching lip movement. Neither vendor has published the architecture.
- **Why it matters:** clips became usable as finished media, and both models were built into consumer apps, which also raised deepfake and provenance concerns (both vendors watermark their outputs).
- **What the vendors report:**
  - **Veo 3:** native generation of sound effects, ambient noise and dialogue; **Veo 3.1** added richer audio and more control.
  - **Sora 2:** video with synchronised audio, available in a dedicated app and through a Videos API. OpenAI's model page states that the Sora 2 models and Videos API were **shut down on 24 September 2026**, with "no one-to-one replacement API".
- **Caveats:** closed models with no published benchmarks or model sizes. The Sora 2 shutdown is a reminder that closed APIs can disappear.
- **Links:** [Veo model page](https://deepmind.google/models/veo/) · [Sora 2 announcement](https://openai.com/index/sora-2/) · [Sora 2 model page (shutdown notice)](https://developers.openai.com/api/docs/models/sora-2)
- **Related lessons:** Gen AI › [Control, editing and video](../08-image-generation/06_control_editing_and_video.ipynb); [Speech and audio](../09-multimodal-and-world-models/04_speech_and_audio.ipynb).

### 2026 — video folds into general multimodal models (Gemini Omni, Wan 3.0)

- **Dates:** 2026-05 (Gemini Omni Flash, announced at Google I/O) and 2026-08 (Wan 3.0 beta, 2026-08-07) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google; Alibaba.
- **Problem:** separate text-to-video, image-to-video and editing models are hard to combine. Users want to give any mix of inputs and refine the result in conversation.
- **Idea, in plain words:** one model that takes **any combination of inputs** (text, images, audio, video, even documents) and produces video, with conversational editing of the result.
- **Why it matters:** the boundary between "video model", "image model" and "assistant" is dissolving, which matches the native image-generation trend above.
- **What the vendors report:**
  - **Gemini Omni** is presented as "a model that can create anything from any input", **starting with video**. Image and audio outputs are planned for later. **Gemini Omni Flash** is the first model, rolling out in the Gemini app, Google Flow and YouTube Shorts, with API access to follow.
  - **Wan 3.0** generates clips of up to **30 seconds** (twice Wan2.7-Video's 15 s) from text, images, video, audio, web pages and documents. It was in public beta through Alibaba Cloud Model Studio; the announcement doesn't say whether weights will be open.
- **Caveats:** announcements without architecture details or benchmark numbers.
- **Links:** [Introducing Gemini Omni](https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-omni/) · [Wan 3.0 announcement](https://alibabacloud.com/blog/alibaba-unveils-wan3-0-with-twice-as-long-video-outputs-from-a-richer-variety-of-inputs_603439)
- **Related lessons:** Gen AI › [Control, editing and video](../08-image-generation/06_control_editing_and_video.ipynb); [Vision-language models](../09-multimodal-and-world-models/02_vision_language_models.ipynb).

## How to keep this digest current

1. Check the primary pages of the main labs: Black Forest Labs, Stability AI, Google DeepMind (Veo, Gemini image models), OpenAI, Alibaba (Wan) and Tencent (Hunyuan). For research models, search arXiv for `"text-to-image"`, `"video generation"` and `"flow matching"`.
2. Append a new entry at the bottom using the [entry template](../../tools/templates/frontier_entry.md). For closed products, quote only what the announcement or model card states and mark architecture as "not disclosed".
3. Keep dates consistent with the dated video table in [Control, editing and video](../08-image-generation/06_control_editing_and_video.ipynb), add a row to the [frontier index](README.md), and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
