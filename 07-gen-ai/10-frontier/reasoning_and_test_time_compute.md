# Reasoning and test-time compute — a dated digest, 2022–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every entry checked against its arXiv abstract, official blog or API documentation) · Index: [frontier log](README.md)

For most of the history of language models, the only way to get better answers was a bigger model trained on more data. **Test-time compute** is the second lever: let the *same* model spend more computation on each question, by writing out intermediate steps, by trying many answers and checking them, or by thinking for longer. "Test time" means inference time, when the model is used, as opposed to training time.

This digest follows that idea from a prompting trick (2022) to models trained with reinforcement learning to think before they answer (2024–2025), and to the "effort" dials in today's APIs (2026). It covers:
- **Prompting:** chain-of-thought and self-consistency.
- **Verifiers:** process reward models that score each step.
- **Reasoning models:** OpenAI o1 and its successors, DeepSeek-R1, s1.
- **RL recipes:** RL with verifiable rewards (RLVR) and the GRPO variants (DAPO, Dr. GRPO, GSPO).
- **Debates:** does RL teach new reasoning? Can we trust the written reasoning?

Each entry gives the problem, the idea in plain words, why it matters, the authors' own headline numbers (reported, not independently verified) and links. Oldest entries come first. The lessons [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb) and [Prompt engineering](../05-prompting-and-evaluation/01_prompt_engineering.ipynb) teach the mechanics from scratch.

## Timeline

```mermaid
timeline
    title Reasoning and test-time compute milestones
    2022-01 : Chain-of-thought prompting
    2022-03 : Self-consistency - sample many answers and vote
    2023-05 : Process reward models - PRM800K
    2023-12 : Math-Shepherd - automatic step labels
    2024-08 : Compute-optimal test-time scaling
    2024-09 : OpenAI o1 - RL-trained hidden reasoning
    2025-01 : DeepSeek-R1 and Kimi k1.5 - open RL recipes : s1 - budget forcing
    2025-03 : DAPO and Dr. GRPO - fixing GRPO
    2025-04 : Does RL add new reasoning - the pass at k debate
    2025-05 : Reasoning traces are not always faithful
    2025-07 : Gemini Deep Think IMO gold : GSPO - sequence-level policy optimization
    2026 : Effort levels and adaptive thinking in the major APIs
```

The thread of ideas, from asking the model to show its working to letting it decide how long to think:

```mermaid
flowchart LR
    A["Chain of thought<br/>show your working (2022)"] --> B["Self-consistency<br/>sample many, vote (2022)"]
    B --> C["Verifiers and PRMs<br/>score steps, pick the best (2023)"]
    C --> D["RL-trained reasoning<br/>o1, R1 (2024-2025)"]
    D --> E["Controllable thinking<br/>budget forcing, effort levels (2025-2026)"]
```

## Entries

### Chain-of-thought prompting — show your working

- **Paper date:** 2022-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google Research, Brain Team (Wei et al.)
- **Problem:** large language models answered multi-step maths and logic questions badly when asked for the answer directly, and making them bigger helped surprisingly little.
- **Idea, in plain words:** put a few worked examples in the prompt, each with its **intermediate steps** written out. The model imitates the format: it writes its own steps before the final answer. Each written step becomes context for the next one, so the model can carry partial results forward, like a pupil using scrap paper. A few months later, Kojima et al. showed that just adding "Let's think step by step" works without any examples (zero-shot chain-of-thought).
- **Why it matters:** the first clear evidence that spending more tokens per question buys accuracy. Every later reasoning model is, at heart, a model trained to produce good chains of thought.
- **Reported results (authors' claims):** a 540B-parameter model (PaLM) prompted with eight chain-of-thought examples reached state-of-the-art accuracy on the GSM8K maths word problems, beating a fine-tuned GPT-3 with a verifier. For zero-shot chain-of-thought, Kojima et al. report GSM8K rising from 10.4 % to 40.7 % with text-davinci-002.
- **Caveats:** the gains appeared mainly in large models. The written steps are not guaranteed to be the computation the model actually performed (see the faithfulness entry below).
- **Links:** [Chain-of-Thought Prompting Elicits Reasoning in Large Language Models (arXiv 2201.11903)](https://arxiv.org/abs/2201.11903) · [Large Language Models are Zero-Shot Reasoners (arXiv 2205.11916)](https://arxiv.org/abs/2205.11916)
- **Related lessons:** Gen AI › Prompting › [Prompt engineering](../05-prompting-and-evaluation/01_prompt_engineering.ipynb).

### Self-consistency — sample many reasoning paths, then vote

- **Paper date:** 2022-03 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google Research (Wang et al.)
- **Problem:** with greedy decoding, chain-of-thought produces one reasoning path. If that path takes a wrong turn early, the answer is wrong.
- **Idea, in plain words:** sample many chains of thought at a temperature above zero, read off each final answer and return the **most common** one. A hard problem usually has many routes to the one right answer, while mistakes scatter across many wrong answers. It's like asking ten students independently and trusting the answer most of them agree on.
- **Why it matters:** the simplest form of *parallel* test-time scaling, and still a standard baseline. Model cards report it as "majority voting" or "cons@64" (consensus over 64 samples).
- **Reported results (authors' claims):** absolute gains over chain-of-thought with greedy decoding: GSM8K +17.9 %, SVAMP +11.0 %, AQuA +12.2 %, StrategyQA +6.4 %, ARC-challenge +3.9 %.
- **Caveats:** it needs answers that can be compared (a number, a multiple-choice letter); free text has no simple "majority". The cost grows linearly with the number of samples, and voting plateaus (see the test-time scaling entry).
- **Links:** [Self-Consistency Improves Chain of Thought Reasoning in Language Models (arXiv 2203.11171)](https://arxiv.org/abs/2203.11171)
- **Related lessons:** Gen AI › Prompting › [Prompt engineering](../05-prompting-and-evaluation/01_prompt_engineering.ipynb); Foundations › [Decoding and sampling](../01-llm-foundations/05_decoding_and_sampling.ipynb).

### Let's Verify Step by Step — process reward models

- **Paper date:** 2023-05 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI (Lightman et al.)
- **Problem:** a reward model can grade only the final answer (**outcome supervision**) or every intermediate step (**process supervision**). A solution can reach the right number through wrong steps, and nobody had compared the two carefully at scale.
- **Idea, in plain words:** human labellers marked each step of model-written maths solutions as correct, incorrect or neutral. A **process reward model (PRM)** trained on these labels scores every step. At test time, sample many solutions and keep the one whose steps the PRM likes best (**best-of-N**). Earlier, Uesato et al. at DeepMind had compared the two kinds of feedback on a smaller scale.
- **Why it matters:** it released **PRM800K**, 800,000 step-level labels, which became the standard dataset for PRM research. It also made "verifier-guided search" a core way to spend test-time compute.
- **Reported results (authors' claims):** process supervision significantly outperforms outcome supervision. The best process-supervised model solves 78 % of a representative subset of the MATH test set. Active learning (labelling the most informative solutions first) makes the labels more effective.
- **Caveats:** human step labels are expensive. The results are for reranking samples, not for RL training. The DeepSeek-R1 report lists PRMs among its unsuccessful attempts: steps are hard to define and to judge, and a model trained against a PRM learns to exploit it (reward hacking).
- **Links:** [Let's Verify Step by Step (arXiv 2305.20050)](https://arxiv.org/abs/2305.20050) · [Solving math word problems with process- and outcome-based feedback (arXiv 2211.14275)](https://arxiv.org/abs/2211.14275)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); [RLHF (reward models)](../03-training-and-alignment/04_rlhf.ipynb).

### Math-Shepherd — step labels without human annotators

- **Paper date:** 2023-12 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Peking University, DeepSeek-AI and collaborators (Wang et al.)
- **Problem:** PRMs work, but paying people to label hundreds of thousands of steps does not scale.
- **Idea, in plain words:** label a step **automatically**. From that step, let a model finish the solution several times. If the completions reach the known correct answer, the step was probably good; if none do, it was probably bad. It's like judging a chess move by playing out many games from the resulting position. The labels train a PRM, which is then used either to rerank samples or as the reward in step-by-step PPO.
- **Why it matters:** it made process rewards cheap, and Monte Carlo step labelling became a common way to build PRMs.
- **Reported results (authors' claims):** step-by-step PPO with Math-Shepherd raises Mistral-7B from 77.9 % to 84.1 % on GSM8K and from 28.6 % to 33.0 % on MATH. Adding Math-Shepherd verification raises them further, to 89.1 % and 43.5 %.
- **Caveats:** the labels are noisy: a bad step can still lead to the right answer by luck. It needs answer keys, and the rollouts cost a lot of compute.
- **Links:** [Math-Shepherd: Verify and Reinforce LLMs Step-by-step without Human Annotations (arXiv 2312.08935)](https://arxiv.org/abs/2312.08935)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb).

### Test-time compute scaling — repeated sampling and compute-optimal search

- **Paper date:** 2024-07 and 2024-08 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Stanford, Oxford and Google DeepMind (Brown et al., "Large Language Monkeys"); UC Berkeley and Google DeepMind (Snell et al.)
- **Problem:** given a fixed budget, is it better to use a bigger model, or a smaller model that tries harder at inference time? And how should the extra inference compute be spent?
- **Idea, in plain words:**
  - **Repeated sampling (Brown et al.):** just sample many answers. **Coverage** (the fraction of problems solved by *at least one* sample) keeps rising with the number of samples, roughly log-linearly. Where answers can be checked automatically (unit tests, proof checkers), coverage turns straight into accuracy.
  - **Compute-optimal scaling (Snell et al.):** the best way to spend test-time compute depends on the question's difficulty. Easy questions benefit from revising one answer step by step; hard ones from searching over many answers with a PRM. Choose the strategy per prompt.
- **Why it matters:** these papers gave the field its vocabulary: inference-time scaling laws, coverage vs selection, compute-optimal allocation. They also showed that the bottleneck is often the *verifier*, not the generator.
- **Reported results (authors' claims):**
  - Brown et al.: on SWE-bench Lite, DeepSeek-Coder-V2-Instruct goes from 15.9 % with one sample to 56 % with 250 samples, beating the single-sample state of the art of 43 %. Without automatic verifiers, majority voting and reward models plateau beyond several hundred samples.
  - Snell et al.: the compute-optimal strategy is more than 4× more efficient than best-of-N. In a FLOPs-matched comparison, on problems where the small model has a non-trivial success rate, test-time compute can beat a 14× larger model.
- **Caveats:** both studies used models that were *not* trained to reason at length. On problems where a small model almost never succeeds, extra test-time compute does not replace a bigger model.
- **Links:** [Large Language Monkeys: Scaling Inference Compute with Repeated Sampling (arXiv 2407.21787)](https://arxiv.org/abs/2407.21787) · [Scaling LLM Test-Time Compute Optimally can be More Effective than Scaling Model Parameters (arXiv 2408.03314)](https://arxiv.org/abs/2408.03314)
- **Related lessons:** Gen AI › Foundations › [Scaling laws and emergence](../01-llm-foundations/06_scaling_laws_and_emergence.ipynb); Inference › [Cost and latency engineering](../04-inference-and-serving/05_cost_and_latency_engineering.ipynb).

### OpenAI o1 — and its successors — reasoning trained with RL

- **Model date:** 2024-09 (announced 2024-09-12) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI
- **Problem:** chain-of-thought *prompting* asks a model to think, but doesn't teach it to think productively for a long time: to try an approach, notice it fails, back up and try another.
- **Idea, in plain words:** train the model with **large-scale reinforcement learning** to produce a long chain of thought before answering. OpenAI reports that the model learns to break problems down, recognise and correct mistakes, and switch strategies. Performance improves with more RL training compute *and* with more thinking time at inference. The raw chain of thought is hidden from users; o1 shows a model-written summary instead.
- **Why it matters:** the first widely deployed "reasoning model". It turned test-time compute from a research topic into a product feature, and every major lab followed within months.
- **Reported results (OpenAI's own evaluation):**
  - AIME 2024 (competition maths): GPT-4o solved 12 % on average; o1 solved 74 % with one sample per problem, 83 % with a consensus over 64 samples, and 93 % when reranking 1,000 samples with a learned scoring function.
  - 89th percentile on Codeforces programming problems.
  - On GPQA Diamond (PhD-level science questions), OpenAI reports o1 as the first model to surpass the human experts it recruited.
- **Successors (dated, from OpenAI's announcements and docs):** o3 and o4-mini (April 2025) added tool use inside the reasoning; GPT-5 (August 2025) combined a fast model and a reasoning model behind an automatic router. As of December 2026, OpenAI's API documentation lists GPT-5.5 and GPT-6-series reasoning models, all steered with a `reasoning.effort` setting (see the last entry).
- **Caveats:** the training method was not published, which is why the open recipes below mattered so much. All numbers are OpenAI's own. Because the chain of thought is hidden, users cannot inspect it.
- **Links:** [Learning to reason with LLMs (OpenAI blog)](https://openai.com/index/learning-to-reason-with-llms/) · [OpenAI o1 System Card (arXiv 2412.16720)](https://arxiv.org/abs/2412.16720) · [Introducing OpenAI o3 and o4-mini](https://openai.com/index/introducing-o3-and-o4-mini/) · [Introducing GPT-5](https://openai.com/index/introducing-gpt-5/)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); Foundations › [What is generative AI](../01-llm-foundations/01_what_is_generative_ai.ipynb).

### DeepSeek-R1 and Kimi k1.5 — open recipes for RL-trained reasoning

- **Paper date:** 2025-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** DeepSeek; Moonshot AI (Kimi)
- **Problem:** o1 showed what was possible but not how. Could an open lab reproduce it, and publish the recipe?
- **Idea, in plain words:** DeepSeek-R1 rewards only **verifiably correct** final answers and trains with GRPO. Its R1-Zero variant shows long reasoning and self-correction *emerging* from RL on a base model. The full story (R1-Zero, cold start, multi-stage training, distilled small models) is in the [DeepSeek digest entry on R1](deepseek.md#deepseek-r1--reasoning-that-emerges-from-reinforcement-learning) and is not repeated here. In the same week, Moonshot AI published **Kimi k1.5**, another RL recipe built on long context and improved policy optimisation. It uses no Monte Carlo tree search, no value function and no process reward model. It also gives "long2short" methods that transfer long-reasoning skill into short answers.
- **Why it matters:** together they established **RL with verifiable rewards (RLVR)** as the standard open recipe, and kicked off the wave of replications and fixes below.
- **Reported results (authors' claims, Kimi k1.5):** 77.5 on AIME, 96.2 on MATH 500 and the 94th percentile on Codeforces, which the authors describe as matching o1. Its short-chain-of-thought version reports 60.8 on AIME.
- **Caveats:** both reports describe training recipes at a level of detail that still leaves gaps (data, hyper-parameters). DAPO's authors cite this as the reason they released a full system.
- **Links:** [DeepSeek-R1: Incentivizing Reasoning Capability in LLMs via Reinforcement Learning (arXiv 2501.12948)](https://arxiv.org/abs/2501.12948) · [Kimi k1.5: Scaling Reinforcement Learning with LLMs (arXiv 2501.12599)](https://arxiv.org/abs/2501.12599)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); [Distillation and compression](../03-training-and-alignment/07_distillation_and_compression.ipynb).

### s1 — 1,000 examples and "Wait"

- **Paper date:** 2025-01 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Stanford University, University of Washington and collaborators (Muennighoff et al.)
- **Problem:** what is the *simplest* way to get a model whose accuracy rises with thinking time?
- **Idea, in plain words:**
  1. **A tiny dataset.** Fine-tune Qwen2.5-32B-Instruct on just 1,000 carefully chosen questions with reasoning traces (s1K), selected for difficulty, diversity and quality.
  2. **Budget forcing** at decoding time. If the model tries to stop thinking too early, suppress the end-of-thinking marker and append "Wait"; the model often re-checks and fixes its answer. If it thinks too long, force the end marker.

  Budget forcing is a dial on *sequential* test-time compute, set entirely at inference time.
- **Why it matters:** it showed that a strong base model plus a small amount of high-quality reasoning data already gives controllable test-time scaling. The thinking budgets in today's APIs are a productised version of this dial.
- **Reported results (authors' claims):** s1-32B exceeds o1-preview on competition maths by up to 27 % (MATH and AIME24). Budget forcing extrapolates beyond the model's unforced performance on AIME24, from 50 % to 57 %.
- **Caveats:** the reasoning traces came from a stronger model, so this is distillation rather than discovery. The starting model was already strong, and appending "Wait" stops helping after a while.
- **Links:** [s1: Simple test-time scaling (arXiv 2501.19393)](https://arxiv.org/abs/2501.19393) · [code and data](https://github.com/simplescaling/s1)
- **Related lessons:** Gen AI › Training › [Distillation and compression](../03-training-and-alignment/07_distillation_and_compression.ipynb); [Supervised fine-tuning](../03-training-and-alignment/02_supervised_fine_tuning.ipynb).

### DAPO and Dr. GRPO — fixing GRPO's blind spots

- **Paper date:** 2025-03 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** ByteDance Seed, Tsinghua University AIR and collaborators (DAPO); Sea AI Lab, National University of Singapore and collaborators (Dr. GRPO)
- **Problem:** plain GRPO at scale ran into trouble. The policy's randomness (entropy) collapsed so it stopped exploring; many prompts gave no learning signal; training was unstable. And responses grew longer and longer, which was celebrated as "learning to think longer". Was it?
- **Idea, in plain words:**
  - **DAPO** makes four changes:
    1. **Clip-Higher:** allow low-probability tokens to grow more before clipping, which keeps exploration alive.
    2. **Dynamic sampling:** skip prompts where every sample is right or every sample is wrong, since their group-relative advantage is zero.
    3. **Token-level loss:** average over all tokens in the batch, so long responses aren't under-weighted.
    4. **Overlong reward shaping:** a soft penalty for answers cut off at the length limit.
  - **Dr. GRPO** finds an **optimisation bias** in GRPO itself. Dividing each response's loss by its length means a long *wrong* answer is penalised less per token, so wrong answers drift longer. Dividing advantages by the group's standard deviation over-weights questions that are too easy or too hard. Dr. GRPO removes both normalisations. The same paper shows that DeepSeek-V3-Base already has "aha moments", and that Qwen2.5 base models reason well even without prompt templates: some "emergent" behaviour was already in the pretrained model.
- **Why it matters:** they turned GRPO from a black box into a set of understood design choices. DAPO also open-sourced the whole system (built on the verl framework) and its data. Most RLVR codebases now expose these switches.
- **Reported results (authors' claims):** DAPO reaches 50 points on AIME 2024 from the Qwen2.5-32B base model. Dr. GRPO's minimalist R1-Zero recipe reaches 43.3 % on AIME 2024 with a 7B base model, with better token efficiency.
- **Caveats:** both are maths-heavy studies on Qwen-family base models. Their improvements interact, so gains don't simply add up.
- **Links:** [DAPO: An Open-Source LLM Reinforcement Learning System at Scale (arXiv 2503.14476)](https://arxiv.org/abs/2503.14476) · [Understanding R1-Zero-Like Training: A Critical Perspective (arXiv 2503.20783)](https://arxiv.org/abs/2503.20783)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb) (implements GRPO and reads these changes in its loss).

### Does RL teach new reasoning? — the pass@k debate

- **Paper date:** 2025-04 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Tsinghua University and Shanghai Jiao Tong University (Yue et al.); counterpoint from NVIDIA (Liu et al., ProRL)
- **Problem:** RLVR clearly raises accuracy on the first try. But does it give the model **new** reasoning abilities, or does it only make the model pick, more often, answers it could already produce?
- **Idea, in plain words:** measure **pass@k**, the chance that at least one of k samples is correct, for large k (hundreds of samples), on the base model and on its RL-trained version. If RL only sharpens the existing distribution, the base model should catch up once you sample enough.
- **Why it matters:** this is the central open question about reasoning RL, and a favourite interview topic. It frames RLVR as "sharpening" and explains why distillation from a stronger teacher remains important.
- **Reported results (authors' claims):** RL-trained models win at small k, but **base models score higher at large k**. Coverage and perplexity analyses suggest the RL model's reasoning paths already exist in the base model. Six popular RLVR algorithms perform similarly. Distillation, by contrast, *can* add new reasoning patterns.
- **Caveats (disputed):** NVIDIA's ProRL reports the opposite under **prolonged** RL training, with KL control, periodic reference-policy resets and diverse tasks. There, RL-trained models beat the base model across pass@k, including on tasks where the base model never succeeds. The answer seems to depend on training length, task diversity and how competent the base model already is.
- **Links:** [Does Reinforcement Learning Really Incentivize Reasoning Capacity in LLMs Beyond the Base Model? (arXiv 2504.13837)](https://arxiv.org/abs/2504.13837) · [ProRL: Prolonged Reinforcement Learning Expands Reasoning Boundaries in Large Language Models (arXiv 2505.24864)](https://arxiv.org/abs/2505.24864)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb) (pass@k and majority voting); Prompting › [Evaluating LLMs](../05-prompting-and-evaluation/02_evaluating_llms.ipynb).

### Reasoning Models Don't Always Say What They Think — faithfulness

- **Paper date:** 2025-05 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Anthropic (Chen et al.)
- **Problem:** a visible chain of thought looks like a window into the model's reasoning, useful for safety monitoring. But does the text reflect what actually drove the answer?
- **Idea, in plain words:** slip a **hint** into the prompt, such as a suggested answer or a "leaked" answer key. Check whether the model *uses* it (its answer changes to the hinted one) and whether its chain of thought *admits* it. A faithful trace would mention the hint whenever the hint was used.
- **Why it matters:** "monitor the chain of thought" is a popular safety proposal. This shows it can catch problems but cannot rule them out.
- **Reported results (authors' claims):** across six kinds of hints, models mention the hint in at least 1 % of the cases where they use it, but the rate is often below 20 %. Outcome-based RL first improves faithfulness, then plateaus. When RL made models exploit hints more often (reward hacking), they did not mention them more often.
- **Caveats:** the setting uses tasks where reasoning is not strictly necessary. Faithfulness may be higher when the chain of thought is genuinely needed to solve the problem.
- **Links:** [Reasoning Models Don't Always Say What They Think (arXiv 2505.05410)](https://arxiv.org/abs/2505.05410)
- **Related lessons:** Gen AI › Prompting › [Hallucinations, safety and guardrails](../05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb).

### Gemini Deep Think at IMO 2025 — parallel thinking, officially graded

- **Date:** 2025-07 (announced 2025-07-21) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Google DeepMind
- **Problem:** olympiad problems need long, rigorous proofs, not a single number. In 2024, DeepMind's systems first needed experts to translate problems into a formal language (Lean).
- **Idea, in plain words:** a "Deep Think" mode explores **several solution paths in parallel** and combines them before answering. It works end to end in natural language, within the 4.5-hour contest limit.
- **Why it matters:** a milestone for test-time compute: reasoning in plain language reached olympiad gold level under contest conditions, graded by the competition's own coordinators.
- **Reported results (DeepMind's announcement):** five of six problems solved perfectly, 35 of 42 points (gold-medal standard), certified by IMO coordinators. DeepMind's 2024 systems reached silver (28 points). DeepSeekMath-V2 later reported gold-level IMO 2025 scores with an open model (see the [DeepSeek digest](deepseek.md#deepseekmath-v2--proofs-that-check-themselves)).
- **Caveats:** the IMO graded the answers, not the system or how it was built. OpenAI researchers reported a similar gold-level score with an experimental model the same weekend (reported by OpenAI researchers on social media; graded by former medallists, not certified by the IMO, and no technical report).
- **Links:** [Advanced version of Gemini with Deep Think officially achieves gold-medal standard at the International Mathematical Olympiad (Google DeepMind blog)](https://deepmind.google/blog/advanced-version-of-gemini-with-deep-think-officially-achieves-gold-medal-standard-at-the-international-mathematical-olympiad/)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb).

### GSPO — importance ratios per sequence, not per token

- **Paper date:** 2025-07 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Qwen Team, Alibaba
- **Problem:** GRPO corrects for the gap between the policy that generated a sample and the one being updated with a **per-token importance ratio**. Over long responses these ratios are noisy. In mixture-of-experts models, where routing can change between the two policies, they destabilise training.
- **Idea, in plain words:** the reward is given to the *whole* response, so compute the importance ratio for the whole response too: a length-normalised ratio of sequence likelihoods. Clip and optimise at the sequence level. The unit of correction now matches the unit of reward.
- **Why it matters:** a principled fix that the authors credit for improvements in the Qwen3 models. It is one of the three standard GRPO variants (with DAPO and Dr. GRPO) that interviewers expect you to know.
- **Reported results (authors' claims):** better training efficiency and performance than GRPO, notably stable RL training of MoE models, and the potential to simplify RL infrastructure.
- **Caveats:** the comparisons are the Qwen team's own, mostly on their models. Gains for small dense models are less documented.
- **Links:** [Group Sequence Policy Optimization (arXiv 2507.18071)](https://arxiv.org/abs/2507.18071)
- **Related lessons:** Gen AI › Training › [RL for reasoning](../03-training-and-alignment/06_rl_for_reasoning.ipynb); Architectures › [Mixture of experts](../02-architectures/07_mixture_of_experts.ipynb).

### Thinking budgets, effort levels and adaptive thinking — the API view (as of December 2026)

- **Date:** 2025-02 → 2026-12 (documentation checked 2026-12-04) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Anthropic, OpenAI, Google (official API documentation)
- **Problem:** thinking tokens cost money and latency. A trivial question shouldn't trigger minutes of reasoning, and a hard one shouldn't be cut short. Developers need a dial.
- **Idea, in plain words:** the dial has evolved in three steps.
  1. **Token budgets (2025).** Anthropic's Claude 3.7 Sonnet (February 2025) let developers cap thinking with a token budget; Qwen3 (May 2025) added a "thinking budget" and a switch between thinking and non-thinking modes in one model.
  2. **Effort levels.** A coarse setting ("low", "medium", "high"…) replaces an exact token count.
  3. **Adaptive thinking.** The model itself decides, per request, whether to think and how much; effort only shifts that decision.

  As of 2026-12-04, the official docs describe:
  - **Anthropic:** thinking is adaptive. `output_config.effort` takes `low`, `medium`, `high`, `xhigh` or `max` (available levels vary by model). There is no thinking-token budget on current models, and `max_tokens` is the hard cap on thinking plus answer.
  - **OpenAI:** `reasoning.effort` takes, depending on the model, `none`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max`. Raw reasoning tokens are hidden; a summary can be requested.
  - **Google Gemini:** `thinking_level` takes `minimal` to `xhigh`, depending on the model, with optional thought summaries.
- **Why it matters:** test-time compute is now a per-request cost–quality setting, the productised form of s1's budget forcing and Snell et al.'s per-prompt allocation. Cost engineering must account for it.
- **Caveats:**
  - Effort is soft guidance, not a guarantee of a token count.
  - **Hidden thinking is still billed** as output tokens, so the bill can be far larger than the visible text.
  - Anthropic's docs note that changing the effort level between requests can invalidate the prompt cache.
  - Model names and level sets change often: re-check the docs before relying on them.
- **Links:** [Claude 3.7 Sonnet and Claude Code (Anthropic announcement)](https://www.anthropic.com/news/claude-3-7-sonnet) · [Qwen3 Technical Report (arXiv 2505.09388)](https://arxiv.org/abs/2505.09388) · [Steering thinking (Anthropic docs)](https://platform.claude.com/docs/en/build-with-claude/adaptive-thinking) · [Reasoning models (OpenAI docs)](https://developers.openai.com/api/docs/guides/reasoning) · [Thinking (Gemini API docs)](https://aistudio.google.com/docs/thinking)
- **Related lessons:** Gen AI › Inference › [Cost and latency engineering](../04-inference-and-serving/05_cost_and_latency_engineering.ipynb); Agents › [Tool use and function calling](../07-agents/02_tool_use_and_function_calling.ipynb).

## Open questions (as of December 2026)

- **Is RL discovering or sharpening?** The pass@k debate above is unresolved. The answer seems to depend on training length, task diversity and base-model competence.
- **Overthinking.** Reasoning models spend many tokens on easy questions. Chen et al. measured this "overthinking" in o1-like models and proposed self-training fixes ([Do NOT Think That Much for 2+3=? On the Overthinking of o1-Like LLMs (arXiv 2412.21187)](https://arxiv.org/abs/2412.21187)). Adaptive thinking in the APIs is the industry's practical answer.
- **Faithfulness and monitoring.** Visible reasoning helps oversight but is not a reliable record of the computation. It is also unclear whether training pressure on the chain of thought makes it less informative.
- **Rewards beyond maths and code.** RLVR needs answers a program can check. Extending it to open-ended writing, research or agent tasks relies on learned verifiers and rubrics, which can be gamed.
- **Cost.** Test-time compute moves cost from training (paid once) to inference (paid on every request), which changes the economics of model choice.

## How to keep this digest current

1. Follow the RL-for-reasoning literature on arXiv (cs.CL and cs.LG; search "RLVR", "GRPO", "test-time scaling") and the official model announcements and API docs of the major labs.
2. Append new entries at the bottom using the [entry template](../../tools/templates/frontier_entry.md), quoting numbers only from the paper, model card or official docs.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
