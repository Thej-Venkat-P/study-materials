<!-- kb_id: genai-llm-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — LLM Foundations

**Count:** 25

### Q1. What is a token?
**Level:** Basic  
**Tags:** token  
**Answer:** Subword/char piece of text after tokenization — billing & context counted in tokens.

**Self-check:** ≠ words?

### Q2. Next-token prediction?
**Level:** Basic  
**Tags:** nt  
**Answer:** Model predicts distribution over vocab given context; train maximize likelihood.

**Self-check:** Sampling?

### Q3. BPE?
**Level:** Intermediate  
**Tags:** bpe  
**Answer:** Start chars; merge frequent pairs to build vocab.

**Self-check:** WordPiece/SentencePiece?

### Q4. Token embeddings?
**Level:** Intermediate  
**Tags:** emb  
**Answer:** Learned vectors per token id; plus positions.

**Self-check:** Similarity?

### Q5. Context window limits?
**Level:** Intermediate  
**Tags:** ctx  
**Answer:** Arch + memory + quality; longer prompts cost more.

**Self-check:** Needle-in-haystack?

### Q6. Decoding strategies?
**Level:** Advanced  
**Tags:** sample  
**Answer:** Greedy, temp sampling, top-k, top-p, beam.

**Self-check:** Repetition penalty?

### Q7. Perplexity?
**Level:** Advanced  
**Tags:** perplex  
**Answer:** exp(avg neg loglik) — lower better for LM; not task success.

**Self-check:** Compare models?

### Q8. What are parameters?
**Level:** Basic  
**Tags:** param  
**Answer:** Learned weights (billions in LLMs).

**Self-check:** Active params MoE?

### Q9. Knowledge cutoff?
**Level:** Intermediate  
**Tags:** cut  
**Answer:** Pretrain data time limit — RAG/tools for fresh facts.

**Self-check:** User expectation?

### Q10. Scaling laws intuition?
**Level:** Advanced  
**Tags:** scale  
**Answer:** Loss improves with compute/data/params predictably-ish.

**Self-check:** Data quality?

### Q11. Multilingual tokenization issues?
**Level:** Stretch  
**Tags:** tok-edge  
**Answer:** Some languages use more tokens — fairness/cost.

**Self-check:** Byte-level?

### Q12. System vs user prompts?
**Level:** Intermediate  
**Tags:** sys  
**Answer:** System sets policy/persona; user task — hierarchy matters for safety.

**Self-check:** Jailbreaks?

### Q13. Determinism?
**Level:** Advanced  
**Tags:** det  
**Answer:** Temperature 0 still may vary with backends/batching.

**Self-check:** Seeds?

### Q14. Vocab size tradeoffs?
**Level:** Basic  
**Tags:** vocab  
**Answer:** Larger vocab shorter sequences but bigger softmax.

**Self-check:** Typical sizes?

### Q15. Does LLM have a world model?
**Level:** Stretch  
**Tags:** world  
**Answer:** Debated — has statistical structure; not grounded sensors; still useful abstractions.

**Self-check:** Interview nuance?

### Q16. Zero/few-shot?
**Level:** Intermediate  
**Tags:** few  
**Answer:** Task via instructions/examples in prompt without weight updates.

**Self-check:** Limits?

### Q17. Chain-of-thought?
**Level:** Advanced  
**Tags:** cot  
**Answer:** Ask for steps — helps some reasoning; not magic; verify.

**Self-check:** When hurt?

### Q18. Autoregressive generation?
**Level:** Basic  
**Tags:** gen  
**Answer:** Left-to-right token by token conditioning on past.

**Self-check:** Parallel train?

### Q19. Fill-in-the-middle?
**Level:** Advanced  
**Tags:** infill  
**Answer:** Some models train to infill spans (code).

**Self-check:** Use case?

### Q20. Toolformer idea?
**Level:** Stretch  
**Tags:** tool  
**Answer:** Models learn when to call tools during training/FT.

**Self-check:** vs prompted tools?

### Q21. Stop sequences?
**Level:** Intermediate  
**Tags:** stop  
**Answer:** End generation at special tokens / patterns.

**Self-check:** Chat ends?

### Q22. Logit bias?
**Level:** Advanced  
**Tags:** logit  
**Answer:** Boost/ban token ids for constrained decoding.

**Self-check:** JSON mode?

### Q23. Temperature?
**Level:** Basic  
**Tags:** temp  
**Answer:** Softmax sharpness control.

**Self-check:** 0 vs 1?

### Q24. Frequency/presence penalties?
**Level:** Intermediate  
**Tags:** pen  
**Answer:** Reduce repetition in OpenAI-style APIs.

**Self-check:** When use?

### Q25. Constrained decoding?
**Level:** Stretch  
**Tags:** constdec  
**Answer:** Force grammar/JSON schema during decode.

**Self-check:** Reliability?

