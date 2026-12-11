# World models and JEPA — a dated digest of learning to predict the world, 2023–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every paper checked against its arXiv abstract, product entries against the official page or model card) · Index: [frontier log](README.md)

A **world model** is a network that predicts how the world changes, especially **when you act**: given what you see now and an action, what comes next? With one, an agent can try plans "in its head" before it moves, the way you imagine where a ball will land before you reach for it. The [JEPA and world models lesson](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb) builds both ideas from scratch. This digest follows the research since 2023, which has split into two bets:
- **Predict in embedding space.** Don't draw the future; predict an abstract summary (an *embedding*) of it. This is the **JEPA** family (Joint-Embedding Predictive Architecture), championed by Yann LeCun at Meta, together with the Dreamer agents and LeWorldModel. The model can ignore details that can't be predicted (the exact ripples on a lake), and it's cheap enough to plan with.
- **Predict the pixels.** Generate the next video frame given the frames so far and an action. This is the **generative world model** family: Genie, GameNGen, DIAMOND and NVIDIA's Cosmos. The results can be watched and played, and they're useful as simulators for training other agents, but each step costs a video model's worth of compute.

Two older papers frame both bets:
- **[World Models (arXiv 1803.10122)](https://arxiv.org/abs/1803.10122)** (Ha and Schmidhuber, 2018) trained a small policy entirely inside a learned model's "dream" and transferred it to the real game.
- **[Dream to Control: Learning Behaviors by Latent Imagination (arXiv 1912.01603)](https://arxiv.org/abs/1912.01603)** (Dreamer, 2019) learned behaviours by imagining trajectories in a compact latent space.

Each entry gives the problem, the idea in plain words, why it matters, the authors' own headline numbers (reported, not independently verified) and links. Entries are oldest first; new ones are appended at the bottom.

## Timeline

```mermaid
timeline
    title World models and the JEPA family
    2023-01 : I-JEPA - predicting embeddings of hidden image blocks : DreamerV3 - one configuration, diamonds in Minecraft
    2024-02 : V-JEPA - feature prediction from video : Genie - playable 2-D worlds from internet video
    2024-05 : DIAMOND - a diffusion world model for Atari
    2024-08 : GameNGen - DOOM simulated by a diffusion model
    2024-12 : Genie 2 - 3-D worlds from one image
    2025-01 : Cosmos - open world foundation models for physical AI
    2025-06 : V-JEPA 2 and V-JEPA 2-AC - planning a robot arm in embedding space
    2025-08 : Genie 3 - real-time interactive worlds at 720p
    2025-09 : Dreamer 4 - diamonds from offline data only
    2025-11 : LeJEPA - SIGReg replaces the training heuristics
    2025-12 : VL-JEPA - predicting text embeddings
    2026-03 : V-JEPA 2.1 - dense features : LeWorldModel - an end-to-end JEPA world model from pixels
    2026-05 : Cosmos 3 - one model for reasoning, generation and actions
    2026-10 : Genie 4 - native audio and text steering
```

The two bets side by side — both compress the present, then differ in what they predict:

```mermaid
flowchart LR
    A["Observation and action<br/>frame now, key pressed"] --> B["Encoder<br/>compress to a latent state"]
    B --> C["Latent predictor<br/>JEPA, Dreamer, LeWorldModel"]
    B --> D["Frame generator<br/>Genie, GameNGen, Cosmos"]
    C --> E["Next latent state<br/>cheap enough to plan with"]
    D --> F["Next video frame<br/>costly, but watchable and playable"]
```

And the JEPA lineage on its own:

```mermaid
flowchart LR
    A["I-JEPA (2023)<br/>images"] --> B["V-JEPA (2024)<br/>video"]
    B --> C["V-JEPA 2 (2025)<br/>scale, plus V-JEPA 2-AC for robots"]
    C --> D["V-JEPA 2.1 (2026)<br/>dense features"]
    C --> E["VL-JEPA (2025)<br/>predict text embeddings"]
    A --> F["LeJEPA (2025)<br/>SIGReg, no heuristics"]
    F --> G["LeWorldModel (2026)<br/>end-to-end world model"]
```

## Entries

### I-JEPA — predict the embedding of a hidden image block, not its pixels

- **Paper date:** 2023-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta AI (FAIR) with academic co-authors, including Yann LeCun.
- **Problem:** self-supervised image models learn either by **reconstructing pixels**, as masked autoencoders (MAE) do, which wastes capacity on unpredictable detail, or by **comparing augmented views** (contrastive learning), which depends on hand-designed augmentations such as crops and colour jitter.
- **Idea, in plain words:**
  - Show a **context encoder** one large visible block of the image.
  - A **predictor** must output the *embeddings* of several hidden target blocks.
  - The targets come from a **target encoder**, a slowly updated copy of the context encoder (an exponential moving average, EMA), and no gradient flows through it. This stop-gradient plus EMA trick prevents **collapse**, the trivial solution where every embedding is the same.
  - Masking matters: target blocks must be large enough to be about meaning, and the context informative enough to predict them.
- **Why it matters:** the first JEPA at scale, and the template for everything below.
- **Reported results:** a ViT-Huge/14 trained on ImageNet with **16 A100 GPUs in under 72 hours**, with strong downstream results from linear classification to object counting and depth prediction, without hand-crafted augmentations.
- **Links:** [Self-Supervised Learning from Images with a Joint-Embedding Predictive Architecture (arXiv 2301.08243)](https://arxiv.org/abs/2301.08243) · [code](https://github.com/facebookresearch/ijepa)
- **Related lessons:** Gen AI › [JEPA and world models (sections 1–5 build a tiny I-JEPA)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb); Deep learning › [Embeddings and representation learning](../../06-deep-learning/16_embeddings_and_representation_learning.ipynb).

### DreamerV3 — one world-model agent for 150+ tasks

- **Paper date:** 2023-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Danijar Hafner and colleagues (DeepMind and the University of Toronto).
- **Problem:** reinforcement-learning algorithms usually need retuning for every new domain, and agents that learn only from real experience need huge amounts of it.
- **Idea, in plain words:**
  - Learn a **recurrent latent world model** from the agent's own experience (images in, compact states out, plus predicted rewards).
  - Train an actor (the policy) and a critic (the value estimate) on **imagined rollouts** inside that model.
  - Normalisation, balancing and value transformations keep learning stable whatever the scale of the rewards, so **one fixed configuration** works across domains.
- **Why it matters:** it showed a learned world model can be a general-purpose engine for RL, not a per-domain trick.
- **Reported results:** outperforms specialised methods across **over 150 tasks** with a single configuration, and is the **first algorithm to collect diamonds in Minecraft from scratch**, without human data or curricula.
- **Caveats:** the world model is learned per task from the agent's own interaction, not pre-trained on internet video.
- **Links:** [Mastering Diverse Domains through World Models (arXiv 2301.04104)](https://arxiv.org/abs/2301.04104) · [project page](https://danijar.com/project/dreamerv3/)
- **Related lessons:** Gen AI › [JEPA and world models (model-predictive control)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb); Deep learning › [Recurrent neural networks](../../06-deep-learning/12_recurrent_neural_networks.ipynb).

### V-JEPA — feature prediction as the only objective for video

- **Paper date:** 2024-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR and academic co-authors.
- **Problem:** can a video model learn useful features with *nothing* but prediction? That means no pre-trained image encoder, no text, no negative examples and no pixel reconstruction.
- **Idea, in plain words:** I-JEPA in space *and* time. Mask large spatio-temporal regions of a clip (tubes through several frames) and predict their embeddings from the visible rest, with an EMA target encoder.
- **Why it matters:** it established that JEPA scales to video and learns **motion** as well as appearance, which a world model needs.
- **Reported results:** trained on 2 million videos from public data sets. The largest model, a ViT-H/16, reaches **81.9 % on Kinetics-400, 72.2 % on Something-Something-v2 and 77.9 % on ImageNet-1K**, all with a **frozen** backbone (only a small probe is trained).
- **Links:** [Revisiting Feature Prediction for Learning Visual Representations from Video (arXiv 2404.08471)](https://arxiv.org/abs/2404.08471) · [code](https://github.com/facebookresearch/jepa)
- **Related lessons:** Gen AI › [Vision transformers and CLIP (ViT patches)](../09-multimodal-and-world-models/01_vision_transformers_and_clip.ipynb).

### Genie — playable worlds learned from unlabelled internet video

- **Paper date:** 2024-02 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** a world model needs to know which **action** caused each change, but internet videos have no action labels.
- **Idea, in plain words:** three parts trained on videos of 2-D platformer games:
  1. A **spatio-temporal video tokenizer** turns frames into discrete tokens.
  2. A **latent action model** looks at pairs of consecutive frames and infers a small set of discrete "actions" that explain the change, with no labels at all.
  3. An **autoregressive dynamics model** predicts the next frame's tokens from past frames and a latent action.

  At play time you choose the latent action with a key press, and a single image (a photo, a sketch, a generated picture) becomes a playable world.
- **Why it matters:** it showed that controllable worlds can be learned from passive video alone. The authors also show that the learned latent actions let agents imitate behaviour from unseen videos.
- **Reported results:** **11B parameters**; the authors call it a "foundation world model". Users act frame by frame in generated environments.
- **Caveats:** a low frame rate and short horizons; 2-D games, not 3-D or real-world scenes.
- **Links:** [Genie: Generative Interactive Environments (arXiv 2402.15391)](https://arxiv.org/abs/2402.15391)
- **Related lessons:** Gen AI › [Autoregressive and unified image generation (image tokens)](../08-image-generation/05_autoregressive_and_unified_image_generation.ipynb).

### DIAMOND and GameNGen — diffusion models as world models and game engines

- **Paper dates:** 2024-05 (DIAMOND) and 2024-08 (GameNGen) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** DIAMOND: the University of Geneva, the University of Edinburgh and Microsoft Research. GameNGen: Google Research and Google DeepMind.
- **Problem:** earlier world models such as Dreamer compress frames into discrete or small latents, and can lose visual details that matter for playing well.
- **Idea, in plain words:** use an image **diffusion model** as the dynamics model. It generates the next frame from the past frames and the action.
  - **DIAMOND** ("DIffusion As a Model Of eNvironment Dreams") trains an RL agent entirely inside such a model.
  - **GameNGen** first records an RL agent playing DOOM, then trains a diffusion model on those sessions to produce the next frame. It adds noise to the past frames during training ("conditioning augmentation") so that long autoregressive rollouts stay stable.
- **Why it matters:** the first convincing **neural game engines**. These are the direct ancestors of the real-time generative world models that followed (Genie 2 and 3).
- **Reported results:**
  - **DIAMOND:** a mean human-normalised score of **1.46 on Atari 100k**, a new best for agents trained entirely in a world model; also a playable model of Counter-Strike: Global Offensive learned from static gameplay recordings.
  - **GameNGen:** **20 frames per second** on a single TPU, stable over multi-minute sessions. Next-frame PSNR 29.4, comparable to lossy JPEG. Human raters were only slightly better than chance at telling short real clips from simulated ones.
- **Caveats:** each model simulates one game it was trained on; it doesn't generalise to new worlds.
- **Links:** [Diffusion for World Modeling: Visual Details Matter in Atari (arXiv 2405.12399)](https://arxiv.org/abs/2405.12399) · [Diffusion Models Are Real-Time Game Engines (arXiv 2408.14837)](https://arxiv.org/abs/2408.14837)
- **Related lessons:** Gen AI › [Diffusion from scratch](../08-image-generation/02_diffusion_from_scratch.ipynb).

### Genie 2 — 3-D worlds from a single image

- **Date:** 2024-12 (blog post) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** Genie produced 2-D platformers. Training general embodied agents needs rich, varied **3-D** environments.
- **Idea, in plain words:** an **autoregressive latent diffusion model** trained on a large video data set:
  - An autoencoder compresses frames into latents.
  - A transformer dynamics model with a causal mask (as in an LLM) predicts the next latent frame from the past ones and the keyboard and mouse action.
  - Classifier-free guidance strengthens action control.
  - From one prompt image, it generates an action-controllable 3-D world.
- **Why it matters:** it turned "world model" from a game-specific simulator into a general generator of environments for agents.
- **Reported results (DeepMind's blog):** consistent worlds for **up to a minute**, with most examples lasting 10–20 s. A distilled version runs in real time at reduced quality.
- **Caveats:** a blog post with demos, not a paper with benchmarks. DeepMind calls the research "early stage".
- **Links:** [Genie 2: A large-scale foundation world model](https://deepmind.google/blog/genie-2-a-large-scale-foundation-world-model/)
- **Related lessons:** Gen AI › [Control, editing and video (video diffusion)](../08-image-generation/06_control_editing_and_video.ipynb).

### Cosmos — open world foundation models for physical AI

- **Paper date:** 2025-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** NVIDIA.
- **Problem:** robots and self-driving cars need to be trained and tested in simulation first ("a digital twin of the world"), and building a world model for each setup from scratch is out of reach for most teams.
- **Idea, in plain words:** a **platform** of pre-trained **world foundation models** that developers fine-tune for their own robot or vehicle. It includes:
  - a video curation pipeline;
  - video tokenizers;
  - pre-trained diffusion and autoregressive world models;
  - post-training examples (camera control, robot manipulation, driving).
- **Why it matters:** the first large, **open-weight** world-model family aimed at robotics and driving rather than games or media.
- **Reported results:** released open-source with open weights under permissive licences (per the paper).
- **Later releases:** **Cosmos 3** (announced 2026-05-31) uses a mixture-of-transformers design: a reasoning transformer paired with a generation transformer. One model does vision reasoning, world generation and action prediction. NVIDIA calls it "the world's first fully open omnimodel" and reports first place among open models on several physics and robotics benchmarks, without giving scores in the announcement. Super and Nano variants were available at launch; an Edge variant was announced as coming soon.
- **Caveats:** vendor benchmark claims. "Open" covers the weights and code; check each model's licence before commercial use.
- **Links:** [Cosmos World Foundation Model Platform for Physical AI (arXiv 2501.03575)](https://arxiv.org/abs/2501.03575) · [Cosmos 3 announcement](https://nvidianews.nvidia.com/news/nvidia-launches-cosmos-3-the-open-frontier-foundation-model-for-physical-ai) · [code](https://github.com/nvidia-cosmos/cosmos-predict1)
- **Related lessons:** Gen AI › [Control, editing and video](../08-image-generation/06_control_editing_and_video.ipynb).

### V-JEPA 2 and V-JEPA 2-AC — from watching video to planning a robot arm

- **Paper date:** 2025-06 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR and collaborators.
- **Problem:** can a model learn to understand, predict **and act** mostly by watching, with only a little interaction data?
- **Idea, in plain words:**
  1. Pre-train an action-free JEPA, **V-JEPA 2**, on **over a million hours** of internet video plus images.
  2. Post-train a small **action-conditioned predictor**, **V-JEPA 2-AC**, on less than 62 hours of unlabelled robot videos. It learns how the embedding changes when the arm moves.
  3. To plan, encode the current camera image and a **goal image**. Search for the action sequence whose predicted embedding lands closest to the goal's, execute the first action, and repeat. This is model-predictive control (MPC) in embedding space.
- **Why it matters:** the first large-scale demonstration of LeCun's JEPA world-model programme controlling real hardware.
- **Reported results:**
  - **Understanding:** 77.3 top-1 on Something-Something v2; 39.7 recall@5 on Epic-Kitchens-100 action anticipation.
  - **Video question answering:** after alignment with an LLM, state of the art at the 8B scale (e.g. 84.0 on PerceptionTest).
  - **Robotics:** deployed **zero-shot on Franka arms in two labs** for pick-and-place with image goals, with no data collected in those environments and no task-specific reward.
- **Caveats:** goals are given as images, not language, and the tasks are short-horizon.
- **Links:** [V-JEPA 2: Self-Supervised Video Models Enable Understanding, Prediction and Planning (arXiv 2506.09985)](https://arxiv.org/abs/2506.09985) · [code](https://github.com/facebookresearch/vjepa2)
- **Related lessons:** Gen AI › [JEPA and world models (planning with a world model)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### Genie 3 — real-time interactive worlds

- **Date:** 2025-08 (blog post) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** Genie 2's worlds were short and not interactive in real time.
- **Idea, in plain words:** generate the world frame by frame **as you move**, in real time, keeping what you have already seen consistent. Text prompts can change a running world ("**promptable world events**": weather, new objects or characters).
- **Why it matters:** the first real-time, general-purpose world model a person can explore. DeepMind also tested it as a training ground for its SIMA agent.
- **Reported results (DeepMind's blog):** **720p at 24 frames per second**, consistent for **a few minutes**, with visual memory reaching back about one minute.
- **Caveats (DeepMind's own):** a limited action space; difficulty with several independent agents; no exact real-world geography; legible text mostly only when it is in the prompt; minutes, not hours, of interaction. It launched as a limited research preview.
- **Links:** [Genie 3: A new frontier for world models](https://deepmind.google/blog/genie-3-a-new-frontier-for-world-models/)
- **Related lessons:** Gen AI › [JEPA and world models (section 9)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### Dreamer 4 — training agents inside a scalable world model

- **Paper date:** 2025-09 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Danijar Hafner, Wilson Yan and Timothy Lillicrap (Google DeepMind).
- **Problem:** earlier world models couldn't predict **object interactions** in complex environments accurately. In robotics, learning by trial and error in the real world is slow and unsafe, so agents should learn from recorded (offline) data.
- **Idea, in plain words:**
  - A fast, accurate transformer world model, trained with a **"shortcut forcing"** objective so that it can generate in few steps.
  - It learns most of its knowledge from **diverse unlabelled videos**, and its action conditioning from only a small amount of labelled data.
  - The agent then learns by RL **purely in imagination**.
- **Why it matters:** it brings the Dreamer line (learn in imagination) together with the generative-video line (learn from video at scale).
- **Reported results:** real-time interactive inference on a **single GPU**. It is the **first agent to obtain diamonds in Minecraft purely from offline data**, without environment interaction, which takes sequences of over 20,000 mouse and keyboard actions from raw pixels.
- **Links:** [Training Agents Inside of Scalable World Models (arXiv 2509.24527)](https://arxiv.org/abs/2509.24527)
- **Related lessons:** Gen AI › [JEPA and world models](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### LeJEPA — a JEPA with theory instead of heuristics

- **Paper date:** 2025-11 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Randall Balestriero and Yann LeCun.
- **Problem:** JEPAs avoid collapse with a pile of heuristics: stop-gradient, teacher–student EMA encoders and hyperparameter schedules. Without theory, every new setup needs trial and error.
- **Idea, in plain words:** the authors prove that the best distribution for the embeddings (to minimise downstream prediction error) is an **isotropic Gaussian**: spread evenly in every direction. They add a regulariser, **SIGReg** (Sketched Isotropic Gaussian Regularization), that pushes embeddings towards that shape by checking many random one-dimensional projections. LeJEPA is just the JEPA prediction loss plus SIGReg.
- **Why it matters:** collapse is prevented by a principled term rather than by tricks. It's the basis of LeWorldModel (2026), and the [JEPA lesson](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb) presents it as the modern fix for collapse.
- **Reported results:** a **single trade-off hyperparameter**, linear time and memory, stability across architectures and domains, and about **50 lines of code**. ImageNet-1k pre-training with linear evaluation of a frozen ViT-H/14 reaches **79 %**.
- **Caveats:** the paper's case is simplicity and stability across setups, not a new record. Compare its accuracy with other methods only at the same data and model scale.
- **Links:** [LeJEPA: Provable and Scalable Self-Supervised Learning Without the Heuristics (arXiv 2511.08544)](https://arxiv.org/abs/2511.08544) · [code](https://github.com/rbalestr-lab/lejepa)
- **Related lessons:** Gen AI › [JEPA and world models (collapse and SIGReg)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### VL-JEPA — a vision-language model that predicts the answer's embedding

- **Paper date:** 2025-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta FAIR, HKUST, Sorbonne Université and NYU.
- **Problem:** standard vision-language models (VLMs) generate answers token by token, so they spend training effort on wording ("a man is cooking" vs "someone cooks") rather than meaning, and they must decode text even when no one needs it.
- **Idea, in plain words:**
  - A frozen **V-JEPA 2** video encoder (the X-encoder) reads the frames.
  - A **predictor**, initialised from the last 8 layers of Llama-3.2-1B, takes the visual features and the question and predicts the **embedding of the answer text**.
  - The target embedding comes from a text encoder (the Y-encoder, initialised from EmbeddingGemma-300M), trained with a contrastive (InfoNCE) loss.
  - A light decoder turns the predicted embedding into words **only when needed**. In a video stream the model can watch continuously and decode only when its embedding changes meaningfully ("selective decoding").
- **Why it matters:** it carries the JEPA idea from vision into language output. The same embedding space also does classification, retrieval and multiple-choice questions without any changes. It's the vision counterpart of the concept-level language models in the [latent and concept-level models digest](latent_and_concept_level_models.md).
- **Reported results:**
  - In a strictly controlled comparison (same vision encoder, same data), it beats token-predicting VLM training with **50 % fewer trainable parameters**.
  - Selective decoding cuts decoding operations by **2.85×** at similar performance.
  - Its average on eight video classification and eight video retrieval data sets beats CLIP, SigLIP2 and Perception Encoder.
  - It is comparable to InstructBLIP and QwenVL on four VQA data sets, with **1.6B parameters**.
- **Caveats:** compared with small and older VLMs. Free-form generation quality depends on the separate decoder.
- **Links:** [VL-JEPA: Joint Embedding Predictive Architecture for Vision-language (arXiv 2512.10942)](https://arxiv.org/abs/2512.10942)
- **Related lessons:** Gen AI › [Vision-language models](../09-multimodal-and-world-models/02_vision_language_models.ipynb); [JEPA and world models](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### V-JEPA 2.1 and LeWorldModel — dense features and a small end-to-end world model

- **Paper dates:** 2026-03 (both) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** V-JEPA 2.1: Meta FAIR and collaborators. LeWorldModel: Lucas Maes, Quentin Le Lidec, Damien Scieur, Yann LeCun and Randall Balestriero.
- **Problem:** V-JEPA 2's features are good for whole-clip understanding but weak for **dense**, per-pixel tasks such as depth and precise grasping. Separately, JEPA world models remained fragile to train end to end: they relied on EMA encoders, frozen pre-trained encoders or multi-term losses.
- **Idea, in plain words:**
  - **V-JEPA 2.1:** the loss also covers the **visible** tokens, not only the masked ones, and is applied at **several intermediate layers** ("deep self-supervision"). Tokenizers for images and video allow joint training on both.
  - **LeWorldModel (LeWM):** a JEPA world model trained **end to end from raw pixels** with just **two loss terms**, next-embedding prediction plus a Gaussian regulariser in the spirit of SIGReg.
- **Why it matters:** dense features make JEPA encoders useful for robotics and 3-D perception, and LeWM makes JEPA world models small and simple enough for one GPU.
- **Reported results:**
  - **V-JEPA 2.1:** 7.71 mAP on Ego4D short-term object-interaction anticipation, 40.8 recall@5 on EPIC-KITCHENS action anticipation, and a **20-point gain in real-robot grasping success** over V-JEPA 2-AC.
  - **LeWM:** about **15M parameters**, trainable on a single GPU in a few hours, tunable loss hyperparameters cut from six to one, and **planning up to 48× faster** than world models built on large foundation encoders, while staying competitive on 2-D and 3-D control tasks.
- **Caveats:** LeWM's tasks are simulated control benchmarks, far simpler than real robots.
- **Links:** [V-JEPA 2.1: Unlocking Dense Features in Video Self-Supervised Learning (arXiv 2603.14482)](https://arxiv.org/abs/2603.14482) · [LeWorldModel: Stable End-to-End Joint-Embedding Predictive Architecture from Pixels (arXiv 2603.19312)](https://arxiv.org/abs/2603.19312)
- **Related lessons:** Gen AI › [JEPA and world models (timeline in section 6)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb).

### Genie 4 — world simulation with native audio and live text steering

- **Date:** 2026-10 (announced 2026-10-27; model card 2026-11-18) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind.
- **Problem:** Genie 3's worlds were silent, could only be edited in limited ways, and were available to only a few researchers.
- **Idea, in plain words:** a transformer world model that takes text, images and live keyboard and mouse actions, and generates real-time video **with synchronised audio**: ambient sound, music and dialogue. Live text prompts change the weather, camera, events or sounds of a running world. Gemini models help steer the simulation and keep it coherent (DeepMind names Gemini Omni for appearance and behaviour).
- **Why it matters:** DeepMind's first real-time world model with native audio, and the first Genie offered to developers through an API.
- **Reported results (model card):** real-time **720p video at up to 24 frames per second** with synchronised audio. DeepMind's model page describes about **a minute** of continuous interaction per session. At announcement it was a research preview for trusted testers; it then became available in Project Genie (for eligible Google AI Ultra subscribers) and in the Gemini API and Google AI Studio.
- **Caveats (DeepMind's own):** visual details and object permanence can drift over longer sessions or after many prompt edits. Complex physics, audio accuracy, legible text and long-term consistency are still open research. No quantitative evaluations are published.
- **Links:** [Genie 4: A new generation of world simulation](https://deepmind.google/blog/genie-4-a-new-generation-of-world-simulation/) · [model card](https://deepmind.google/models/model-cards/genie-4/) · [model page](https://deepmind.google/models/genie/)
- **Related lessons:** Gen AI › [JEPA and world models (section 9)](../09-multimodal-and-world-models/03_jepa_and_world_models.ipynb); [Speech and audio](../09-multimodal-and-world-models/04_speech_and_audio.ipynb).

## How to keep this digest current

1. Search arXiv for new JEPA papers (`ti:JEPA`) and for papers by `au:LeCun` or `au:Balestriero`. Check the official pages of [Google DeepMind's Genie](https://deepmind.google/models/genie/), NVIDIA Cosmos and Meta FAIR.
2. Append a new entry at the bottom using the [entry template](../../tools/templates/frontier_entry.md). Quote numbers only from the paper, model card or official announcement; blog-only releases get "(blog post)" next to the date.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
