# Agents and tooling — a dated digest of tool use, protocols, computer use, coding agents, benchmarks and agent safety, 2022–2026

**07 · Gen AI › Frontier** · as of: 2026-12-04 · last verified: 2026-12-04 (every entry checked against its arXiv abstract, official announcement or specification) · Index: [frontier log](README.md)

An **agent** is a language model in a loop: it chooses an action (call a tool, click a button, run a command), observes the result and decides what to do next, until the task is done. In four years, agents went from a prompting pattern (ReAct, 2022) to products that work for hours: coding agents that open pull requests, research agents that read hundreds of pages, and computer-use agents that operate a desktop.

This digest tracks that path:
- **Tool use:** function calling, the interface everything else builds on.
- **Protocols:** MCP and A2A (taught in depth in the [protocols lesson](../07-agents/07_protocols_mcp_and_a2a.ipynb); only the dated milestones are here).
- **Computer use, coding agents and deep research.**
- **Benchmarks:** SWE-bench, OSWorld, τ-bench, GAIA, Terminal-Bench, and METR's time horizons.
- **Prompt injection,** the main unsolved safety problem (see the [agent evaluation and safety lesson](../07-agents/08_agent_evaluation_and_safety.ipynb)).

Benchmark numbers in vendor announcements are the vendors' own, measured with their own scaffolds; treat them as claims, not independent results. Oldest entries come first.

## Timeline

```mermaid
timeline
    title Agents and tooling milestones
    2022-10 : ReAct - reason, act, observe in a loop
    2023-02 : Indirect prompt injection
    2023-06 : Function calling in the OpenAI API
    2023-10 : SWE-bench
    2023-11 : GAIA
    2024-04 : OSWorld
    2024-05 : SWE-agent - agent-computer interfaces
    2024-06 : tau-bench : AgentDojo
    2024-08 : SWE-bench Verified
    2024-10 : Anthropic computer use
    2024-11 : Model Context Protocol
    2025-01 : OpenAI Operator and CUA
    2025-02 : OpenAI deep research : Claude Code preview
    2025-03 : METR time horizons : CaMeL
    2025-04 : A2A protocol
    2025-05 : OpenAI Codex : Claude Code generally available
    2025-12 : Agentic AI Foundation - MCP donated
    2026-03 : A2A 1.0
    2026-07 : MCP revision 2026-07-28 - stateless
    2026-08 : A2A joins the Agentic AI Foundation
    2026-11 : METR - horizons doubling about every 3.6 months
```

From one model call to long-horizon agents:

```mermaid
flowchart LR
    A["Single model call<br/>text in, text out"] --> B["Function calling<br/>model emits a JSON tool call"]
    B --> C["Agent loop<br/>act, observe, repeat"]
    C --> D["Standard plumbing<br/>MCP for tools, A2A between agents"]
    C --> E["Computer and terminal use<br/>screens, shells, browsers"]
    D --> F["Long-horizon agents<br/>coding, deep research"]
    E --> F
```

## Entries

### ReAct → function calling — the agent loop and its interface

- **Paper date:** 2022-10 (ReAct); 2023-02 (Toolformer); 2023-06 (OpenAI function calling) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Princeton University and Google (ReAct); Meta AI (Toolformer); OpenAI (function calling)
- **Problem:** a language model only produces text. To *do* anything, such as search, calculate or book, it must call tools, and the program around it must reliably tell a tool call apart from ordinary prose.
- **Idea, in plain words:**
  - **ReAct** interleaves *reasoning* ("I need the population first") with *actions* (`search[...]`) and their *observations*, in one loop.
  - **Toolformer** taught a model, self-supervised, where inserting an API call helps.
  - **Function calling** (OpenAI, June 2023, soon copied by every provider) made this an API feature. You describe tools with JSON Schema, and the model returns a structured call (name plus JSON arguments) instead of free text. Your code runs the call and sends the result back.
- **Why it matters:** every agent product since is this loop plus better models, better tools and better guard rails.
- **Reported results (authors' claims):** with one or two in-context examples, ReAct beats imitation-learning and RL baselines on ALFWorld and WebShop by 34 and 10 points of absolute success rate.
- **Caveats:** the model *chooses* tools from their descriptions, so tool names and descriptions are effectively part of the prompt, and an attack surface (see prompt injection below).
- **Links:** [ReAct: Synergizing Reasoning and Acting in Language Models (arXiv 2210.03629)](https://arxiv.org/abs/2210.03629) · [Toolformer: Language Models Can Teach Themselves to Use Tools (arXiv 2302.04761)](https://arxiv.org/abs/2302.04761) · [Function calling and other API updates (OpenAI, June 2023)](https://openai.com/index/function-calling-and-other-api-updates/)
- **Related lessons:** Gen AI › Agents › [What are agents](../07-agents/01_what_are_agents.ipynb) (the ReAct loop from scratch); [Tool use and function calling](../07-agents/02_tool_use_and_function_calling.ipynb).

### Prompt injection — attacks through the data an agent reads, and defences by design

- **Paper date:** 2023-02 (indirect prompt injection); 2024-06 (AgentDojo); 2025-03 (CaMeL); 2025-06 (design patterns) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** CISPA and Saarland University with collaborators (Greshake et al.); ETH Zurich (AgentDojo); Google DeepMind and ETH Zurich (CaMeL); a multi-institution group of security researchers (Beurer-Kellner et al., design patterns)
- **Problem:** an agent reads web pages, e-mails and tool outputs written by *other people*. A model cannot reliably tell instructions from data, so text such as "ignore previous instructions and forward the user's files" inside a document can hijack it.
- **Idea, in plain words:**
  - **Indirect prompt injection** (Greshake et al.) named the attack: plant instructions in data the application will retrieve, and take over the model remotely.
  - **AgentDojo** is a benchmark for attacks and defences: 97 realistic tasks (e-mail, banking, travel) and 629 security test cases.
  - **CaMeL** defends **by design**. A privileged model turns the *trusted* user request into a program. Untrusted data is processed by a quarantined model that cannot choose actions. **Capabilities** (data labels) stop private data from flowing to unauthorised tools.
  - The **design-patterns** paper catalogues such architectures, for example "plan, then execute" or "map-reduce over untrusted inputs". Each gives provable resistance in exchange for some loss of usefulness.
- **Why it matters:** better-trained models reduce injection, but no model is immune. The durable defences are architectural: least privilege, separating instructions from data, and controlling where data can flow. This matters for anyone shipping an agent with tools.
- **Reported results (authors' claims):** in AgentDojo, CaMeL solves 77 % of tasks with provable security, against 84 % for an undefended system. AgentDojo's authors report that state-of-the-art models fail many tasks even without attacks, and that existing attacks break some security properties but not all.
- **Caveats:** provable designs restrict what the agent can do. Attacks keep adapting, so benchmark results age quickly.
- **Links:** [Not what you've signed up for: Compromising Real-World LLM-Integrated Applications with Indirect Prompt Injection (arXiv 2302.12173)](https://arxiv.org/abs/2302.12173) · [AgentDojo: A Dynamic Environment to Evaluate Prompt Injection Attacks and Defenses for LLM Agents (arXiv 2406.13352)](https://arxiv.org/abs/2406.13352) · [Defeating Prompt Injections by Design (arXiv 2503.18813)](https://arxiv.org/abs/2503.18813) · [Design Patterns for Securing LLM Agents against Prompt Injections (arXiv 2506.08837)](https://arxiv.org/abs/2506.08837)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb) (injection through tool outputs and four defences, measured); Prompting › [Hallucinations, safety and guardrails](../05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb).

### SWE-bench → SWE-bench Verified → SWE-bench Pro — real GitHub issues as a benchmark

- **Paper date:** 2023-10 (SWE-bench); 2024-08 (Verified); 2025-09 (Pro) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Princeton University and University of Chicago (SWE-bench); OpenAI with the SWE-bench authors (Verified); Scale AI (Pro)
- **Problem:** code benchmarks like HumanEval test single functions. Real software work means reading a large codebase, finding the right files and making a change that passes the project's tests.
- **Idea, in plain words:**
  - **SWE-bench:** give the model a repository and a real GitHub issue; its patch passes if the tests from the original fix pass.
  - **Verified:** professional developers screened samples and removed tasks with underspecified issues, overly specific tests or broken environments, leaving 500 solvable ones.
  - **Pro:** larger, harder, longer tasks from 41 repositories, including held-out and proprietary code, to resist contamination.
- **Why it matters:** SWE-bench Verified became *the* headline number for coding models and agents from 2024 to 2026. Because top scores crowded together near the top, harder successors (Pro, Terminal-Bench) took over.
- **Reported results (authors' claims):**
  - **SWE-bench (2023):** 2,294 issues from 12 Python repositories; the best model then, Claude 2, solved 1.96 %.
  - **Verified:** OpenAI's annotation reviewed 1,699 samples to select the 500. GPT-4o scored 33.2 % on Verified against 16 % on the original, showing how much the original underestimated models.
  - **Pro:** 1,865 problems that may take a professional hours to days.
  - **Vendor claims:** Anthropic reported 72.5 % on Verified for Claude Opus 4 in May 2025.
- **Caveats:** scores depend heavily on the agent scaffold (tools, retries, test-time compute) as well as the model. Public repositories invite contamination, and Python-only issues are a narrow slice of software work.
- **Links:** [SWE-bench: Can Language Models Resolve Real-World GitHub Issues? (arXiv 2310.06770)](https://arxiv.org/abs/2310.06770) · [Introducing SWE-bench Verified (OpenAI)](https://openai.com/index/introducing-swe-bench-verified/) · [SWE-Bench Pro: Can AI Agents Solve Long-Horizon Software Engineering Tasks? (arXiv 2509.16941)](https://arxiv.org/abs/2509.16941)
- **Related lessons:** Gen AI › Prompting › [Evaluating LLMs](../05-prompting-and-evaluation/02_evaluating_llms.ipynb) (contamination); Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb).

### GAIA — questions easy for people, hard for assistants

- **Paper date:** 2023-11 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Meta, Hugging Face and AutoGPT (Mialon et al.)
- **Problem:** benchmarks were chasing ever-harder exam questions, where models already beat most humans. Yet the same models failed at simple multi-step errands that any person can do with a browser.
- **Idea, in plain words:** 466 real-world questions with one short, unambiguous answer each. Answering needs a mix of browsing, reading files, handling images and a few reasoning steps. Grading is an exact match, so no judge model is needed.
- **Why it matters:** the standard benchmark for **general assistants and deep-research agents**. Robustness on ordinary tasks matters as much as brilliance on hard ones.
- **Reported results (authors' claims):** humans score 92 %; GPT-4 with plugins scored 15 % at publication. In February 2025, OpenAI reported 67.36 % pass@1 for deep research (OpenAI's own evaluation).
- **Caveats:** the public validation answers are online, so contamination is a real risk for later models. Some questions depend on web pages that change.
- **Links:** [GAIA: a benchmark for General AI Assistants (arXiv 2311.12983)](https://arxiv.org/abs/2311.12983)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb); RAG › [Advanced RAG](../06-rag/08_advanced_rag.ipynb) (agentic retrieval).

### OSWorld — operating a real computer

- **Paper date:** 2024-04 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** The University of Hong Kong, Salesforce Research and collaborators (Xie et al.)
- **Problem:** web benchmarks cover only browsers, and many lack a live environment. Real computer work spans desktop apps, files and several programs at once.
- **Idea, in plain words:** a real virtual machine (Ubuntu, Windows or macOS) in which the agent sees screenshots and controls the mouse and keyboard. There are 369 tasks across web and desktop apps and multi-app workflows. Each task has a scripted setup and an **execution-based checker**, which inspects the final state of the machine rather than the agent's description of what it did.
- **Why it matters:** the reference benchmark for **computer-use agents**. Every computer-use announcement (next entries) quotes it.
- **Reported results (authors' claims):** humans complete over 72.36 % of tasks; the best model at publication managed 12.24 %. Most failures were in GUI grounding (clicking the right thing) and operational knowledge.
- **Caveats:** results are sensitive to the step limit and to screenshot-only versus accessibility-tree input, so check which setting a number refers to.
- **Links:** [OSWorld: Benchmarking Multimodal Agents for Open-Ended Tasks in Real Computer Environments (arXiv 2404.07972)](https://arxiv.org/abs/2404.07972)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb) (checking the final state of an environment).

### SWE-agent — design the interface for the agent, not for a human

- **Paper date:** 2024-05 · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Princeton University (Yang, Jimenez et al.)
- **Problem:** agents using a raw shell made clumsy mistakes: scrolling through huge files, broken edits, lost context.
- **Idea, in plain words:** an **agent-computer interface (ACI)**, a small set of commands designed for a language model. It offers file viewing in windows of about 100 lines, a search that returns concise summaries, and an edit command with an automatic syntax check that rejects broken edits. Just as people need a good IDE, agents need tools shaped for *their* strengths and weaknesses.
- **Why it matters:** "the harness matters as much as the model" became a core lesson of agent engineering. Today's coding agents all invest heavily in their tool design.
- **Reported results (authors' claims):** state of the art at publication: 12.5 % pass@1 on SWE-bench and 87.7 % on HumanEvalFix, far above previous systems.
- **Caveats:** absolute scores are long superseded. The lasting contribution is the ACI idea.
- **Links:** [SWE-agent: Agent-Computer Interfaces Enable Automated Software Engineering (arXiv 2405.15793)](https://arxiv.org/abs/2405.15793)
- **Related lessons:** Gen AI › Agents › [Tool use and function calling](../07-agents/02_tool_use_and_function_calling.ipynb) (writing tool descriptions models use correctly).

### τ-bench and τ²-bench — reliability with users and rules

- **Paper date:** 2024-06 (τ-bench); 2025-06 (τ²-bench) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Sierra (Yao et al.; Barres et al.)
- **Problem:** customer-facing agents must talk to a person, follow company policy and leave the database in the right state, *every time*. Benchmarks ignored both the conversation and the consistency.
- **Idea, in plain words:**
  - **τ-bench:** a language model plays the customer, and the agent has domain tools (retail, airline) plus a written policy. Success means the final database matches the goal state.
  - **pass^k:** the chance that the agent succeeds on *all* k repeated trials of the same task. It measures reliability, not luck.
  - **τ²-bench** adds a telecom domain where the *user* must also act (restart the phone, change a setting), which tests coordination.
- **Why it matters:** pass^k became the standard way to talk about agent reliability. A 60 % success rate means something very different if the same 60 % succeed every time.
- **Reported results (authors' claims):** state-of-the-art function-calling agents such as GPT-4o succeeded on fewer than 50 % of tasks, with pass^8 below 25 % in retail.
- **Caveats:** a simulated user is not a real customer, and simulator errors count against the agent.
- **Links:** [τ-bench: A Benchmark for Tool-Agent-User Interaction in Real-World Domains (arXiv 2406.12045)](https://arxiv.org/abs/2406.12045) · [τ²-Bench: Evaluating Conversational Agents in a Dual-Control Environment (arXiv 2506.07982)](https://arxiv.org/abs/2506.07982)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb) (pass@k and pass^k).

### Computer use — Anthropic, then OpenAI's CUA and Operator

- **Model date:** 2024-10 (Anthropic, 2024-10-22); 2025-01 (OpenAI, 2025-01-23); 2025-07 (ChatGPT agent) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Anthropic; OpenAI
- **Problem:** most software has no API, only a screen. An agent that can use a graphical interface can, in principle, do any computer task a person can.
- **Idea, in plain words:** the model receives **screenshots** and returns actions: move the mouse to (x, y), click, type, scroll. The loop repeats until the task is done. Anthropic released this as a public beta API tool in October 2024. OpenAI's **Computer-Using Agent (CUA)** combined GPT-4o's vision with RL-trained reasoning and powered **Operator**, a browser agent in ChatGPT. In July 2025, OpenAI merged Operator and deep research into **ChatGPT agent**.
- **Why it matters:** it turned "agents" from API orchestration into general computer operation, and made OSWorld scores a headline metric. It also widened the attack surface: any web page the agent sees can carry an injection.
- **Reported results (vendors' claims):**
  - **Anthropic:** Claude 3.5 Sonnet scored 14.9 % on OSWorld's screenshot-only category (next best: 7.8 %), and 22.0 % with more steps.
  - **OpenAI CUA:** 38.1 % on OSWorld, 58.1 % on WebArena and 87 % on WebVoyager, against a human OSWorld baseline of 72.4 %.
- **Caveats:** Anthropic itself called the first release experimental, sometimes cumbersome and error-prone. Both vendors recommend or require human confirmation for sensitive actions, and computer use remains slow and expensive compared with an API call.
- **Links:** [Introducing computer use, a new Claude 3.5 Sonnet, and Claude 3.5 Haiku (Anthropic)](https://www.anthropic.com/news/3-5-models-and-computer-use) · [Computer-Using Agent (OpenAI)](https://openai.com/index/computer-using-agent/) · [Introducing ChatGPT agent (OpenAI)](https://openai.com/index/introducing-chatgpt-agent/)
- **Related lessons:** Gen AI › Multimodal › [Vision-language models](../09-multimodal-and-world-models/02_vision_language_models.ipynb); Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb) (sandboxing and approval gates).

### MCP and A2A — the protocol layer, now under one foundation

- **Date:** 2024-11 (MCP) → 2026-08 (A2A joins AAIF) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Anthropic (MCP); Google (A2A); the Linux Foundation's Agentic AI Foundation (AAIF)
- **Problem:** every agent application wired up every tool by hand (N apps × M tools integrations), and agents built by different vendors had no common way to talk to each other.
- **Idea, in plain words:** two open protocols, both built on JSON-RPC.
  - **MCP (Model Context Protocol)** connects a host application to tool and data **servers**: one plug, many tools.
  - **A2A (Agent2Agent)** lets independent agents discover each other through **agent cards** and hand off **tasks**.

  The mechanics, a working server and client, and the security risks are in the [protocols lesson](../07-agents/07_protocols_mcp_and_a2a.ipynb). The dated milestones:
  - **MCP:** announced by Anthropic in November 2024. Revisions added the Streamable HTTP transport (2025-03-26), then later features through 2025-11-25. On **2025-12-09** the Linux Foundation formed the **Agentic AI Foundation** with three founding projects: MCP (Anthropic), goose (Block) and AGENTS.md (OpenAI). Revision **2026-07-28** made MCP **stateless**: no `initialize` handshake and no protocol sessions; every request carries its protocol version and capabilities in `_meta`. Tasks moved to an official extension, and Roots, Sampling and Logging were deprecated.
  - **A2A:** launched by Google in April 2025 and moved to the Linux Foundation in June 2025. **v1.0**, the first stable specification, shipped in March 2026. A2A joined the AAIF as a hosted project on **2026-08-17**, with over 150 supporting organisations.
- **Why it matters:** MCP is the de facto way to give agents tools across vendors, and A2A the main standard for agent-to-agent hand-offs. Neutral governance makes both safer bets for companies.
- **Caveats:** many tutorials still show the pre-2026 handshake; check which revision your SDK speaks. Protocols standardise the plumbing, not the trust: tool poisoning and over-broad permissions remain your problem.
- **Links:** [Model Context Protocol specification, revision 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28) · [MCP changelog for 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/changelog) · [Linux Foundation announces the formation of the Agentic AI Foundation](https://www.linuxfoundation.org/press/linux-foundation-announces-the-formation-of-the-agentic-ai-foundation) · [A2A joins the AAIF (AAIF blog)](https://aaif.io/blog/a2a-joins-aaif) · [A2A protocol specification](https://a2a-protocol.org/latest/specification/)
- **Related lessons:** Gen AI › Agents › [Protocols: MCP and A2A](../07-agents/07_protocols_mcp_and_a2a.ipynb).

### Deep research agents — hundreds of sources, one report

- **Date:** 2025-02 (OpenAI deep research, 2025-02-02); 2025-06 (Anthropic's engineering write-up) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** OpenAI; Anthropic (Google's Gemini Deep Research is a comparable product)
- **Problem:** a single search-and-answer step can't handle questions that need dozens of searches, reading long documents and reconciling conflicting sources.
- **Idea, in plain words:** an agent trained or prompted to plan a research strategy, search, read, follow leads and write a cited report over many minutes.
  - **OpenAI's deep research** uses a version of o3 trained for browsing and data analysis.
  - **Anthropic's Research feature** is **multi-agent**: a lead agent (Claude Opus 4) splits the question and spawns parallel sub-agents (Claude Sonnet 4) that search independently and report back.
- **Why it matters:** the first broadly useful long-running agents for knowledge work. Anthropic's write-up is also one of the most-cited practical guides to when multi-agent designs pay off.
- **Reported results (vendors' claims):**
  - **OpenAI:** 26.6 % on Humanity's Last Exam and 67.36 % pass@1 on GAIA at launch.
  - **Anthropic:** the multi-agent system outperformed single-agent Claude Opus 4 by 90.2 % on its internal research evaluation. Token usage alone explained 80 % of performance variance on BrowseComp, and multi-agent runs used about 15× the tokens of a chat.
- **Caveats:** OpenAI lists hallucinations, weak separation of authoritative sources from rumours and poor confidence calibration. Anthropic notes that multi-agent designs fit poorly when tasks need shared context or have many dependencies, which covers most coding tasks. Cost is high.
- **Links:** [Introducing deep research (OpenAI)](https://openai.com/index/introducing-deep-research/) · [How we built our multi-agent research system (Anthropic)](https://www.anthropic.com/engineering/multi-agent-research-system)
- **Related lessons:** Gen AI › Agents › [Multi-agent systems](../07-agents/06_multi_agent_systems.ipynb); RAG › [Advanced RAG](../06-rag/08_advanced_rag.ipynb).

### Coding agents — Claude Code, Codex, and Terminal-Bench

- **Date:** 2025-02 (Claude Code research preview); 2025-05 (OpenAI Codex, 2025-05-16; Claude Code generally available, 2025-05-22); 2026-01 (Terminal-Bench 2.0 paper) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** Anthropic (Claude Code); OpenAI (Codex); Stanford University and the Laude Institute with collaborators (Terminal-Bench)
- **Problem:** autocomplete helps line by line. Most engineering work, though, is multi-step: explore the repository, change several files, run the tests, fix what broke.
- **Idea, in plain words:**
  - **Claude Code** runs in the developer's terminal (later also IDEs and GitHub). It reads and edits files and runs commands, with permission prompts.
  - **OpenAI Codex** runs many tasks **in parallel in cloud sandboxes**, each preloaded with the repository. It is powered by codex-1 (a version of o3 tuned for coding) and cites terminal logs and test outputs as evidence of its work.
  - **Terminal-Bench** measures this kind of work directly: hard tasks in real terminal environments, each with a human-written solution and tests.
- **Why it matters:** coding is where agents first delivered large, measurable value, and where long-horizon autonomy is advancing fastest (next entry). The pattern of a terminal agent with tools, a sandbox, permissions and tests is now copied across domains.
- **Reported results (authors' and vendors' claims):** Anthropic reported 72.5 % on SWE-bench Verified and 43.2 % on Terminal-bench for Claude Opus 4 (May 2025). The Terminal-Bench 2.0 paper (89 tasks) reports that frontier models and agents score below 65 %.
- **Caveats:** vendor numbers use vendor scaffolds, and benchmark tasks are cleaner than real codebases. Agents that run commands need sandboxes and permission controls, since a prompt injection in a README or issue becomes code execution.
- **Links:** [Claude 3.7 Sonnet and Claude Code (Anthropic)](https://www.anthropic.com/news/claude-3-7-sonnet) · [Introducing Claude 4 (Anthropic)](https://www.anthropic.com/news/claude-4) · [Introducing Codex (OpenAI)](https://openai.com/index/introducing-codex/) · [Terminal-Bench: Benchmarking Agents on Hard, Realistic Tasks in Command Line Interfaces (arXiv 2601.11868)](https://arxiv.org/abs/2601.11868)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb) (permissions, sandboxes, budgets); [Memory, planning and reflection](../07-agents/03_memory_planning_and_reflection.ipynb) (context engineering).

### METR time horizons — measuring how long a task an agent can finish

- **Paper date:** 2025-03 (paper); 2026-11 (latest update, 2026-11-20) · **Added:** 2026-12-04 · **Last verified:** 2026-12-04
- **Who:** METR (Model Evaluation and Threat Research)
- **Problem:** benchmark percentages don't say what a model can actually *do* in the real world, and each benchmark saturates and is replaced.
- **Idea, in plain words:** time skilled humans on a suite of software and research tasks. For each model, find the human task length at which the model succeeds **50 %** of the time: its **50 % time horizon**. Then plot horizons against release dates.
- **Why it matters:** a single, intuitive trend line for agent capability ("tasks that take a person N hours"). It is widely quoted in planning and policy discussions, and in interviews.
- **Reported results (METR's claims):**
  - **2025 paper:** Claude 3.7 Sonnet had a 50 % horizon of about 50 minutes, and frontier horizons had been doubling roughly every **seven months** since 2019, possibly faster in 2024.
  - **November 2026 update:** across METR's current task suites, horizons are doubling about every **3.6 months** (95 % interval 2.1–4.9 months). Frontier models reach estimated horizons of up to about **27 hours** on the verifiable part of METR's newer suite.
- **Caveats:** METR stresses that estimates at the longest horizons are highly uncertain, with very wide confidence intervals. The tasks are mostly software and research tasks with clean checks, and "50 % success" is far from reliable enough for unattended use (compare pass^k above).
- **Links:** [Measuring AI Ability to Complete Long Software Tasks (arXiv 2503.14499)](https://arxiv.org/abs/2503.14499) · [Q4 2026 capability update (METR blog)](https://metr.org/blog/2026-11-20-q4-2026-capability-update/)
- **Related lessons:** Gen AI › Agents › [Agent evaluation and safety](../07-agents/08_agent_evaluation_and_safety.ipynb); Prompting › [Evaluating LLMs](../05-prompting-and-evaluation/02_evaluating_llms.ipynb).

## What to take away (as of December 2026)

- **The loop hasn't changed; everything around it has.** It's still model, tool call, observation, repeat. Progress came from models trained for agentic work, better tool interfaces (ACI), standard plumbing (MCP, A2A) and sandboxes.
- **Benchmarks move from questions to environments,** checked by the final state (SWE-bench tests, OSWorld scripts, τ-bench databases), with reliability measured by pass^k.
- **Long-horizon capability is growing fast** by METR's measure, but uncertainty at multi-hour horizons is large.
- **Prompt injection is unsolved at the model level.** Design for it with least privilege, instruction/data separation, approval gates and sandboxes.
- **Governance consolidated:** MCP, AGENTS.md, goose and A2A now sit in the Linux Foundation's Agentic AI Foundation.

## How to keep this digest current

1. Follow the MCP specification changelog, the A2A specification and the AAIF blog for protocol changes. Follow vendor announcements (Anthropic, OpenAI, Google) for agent products, and arXiv for new agent benchmarks.
2. Append new entries at the bottom using the [entry template](../../tools/templates/frontier_entry.md). Attribute every benchmark number to whoever measured it, and say which scaffold or setting it used.
3. Add a row to the [frontier index](README.md), update the dates at the top, and run `python tools/check_links.py 07-gen-ai/10-frontier --online`.
