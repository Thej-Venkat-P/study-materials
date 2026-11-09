<!-- kb_id: dl-nn-interview-v2 | version: 2.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Deep Learning Fundamentals

**Count:** 25

### Q1. MLP building blocks?
**Level:** Basic  
**Tags:** nn  
**Answer:** Layers of linear transforms + nonlinear activations; trained by backprop.

**Self-check:** Why nonlinearity?

### Q2. Sigmoid vs ReLU?
**Level:** Basic  
**Tags:** act  
**Answer:** Sigmoid saturates & vanishing; ReLU sparse/efficient, dying ReLU risk.

**Self-check:** Softmax where?

### Q3. Explain backprop.
**Level:** Intermediate  
**Tags:** bp  
**Answer:** Chain rule from loss to weights; autograd automates.

**Self-check:** Vanishing cause?

### Q4. Dropout train vs eval?
**Level:** Intermediate  
**Tags:** reg  
**Answer:** Train randomly zero units; eval scale/ deterministic expectation.

**Self-check:** Other regs?

### Q5. SGD vs Adam?
**Level:** Intermediate  
**Tags:** opt  
**Answer:** SGD(+mom) simple; Adam adaptive often faster start — tune LR.

**Self-check:** Warmup why?

### Q6. BatchNorm idea?
**Level:** Advanced  
**Tags:** bn  
**Answer:** Normalize layer inputs using batch stats; different train/eval.

**Self-check:** vs LayerNorm in Transformers?

### Q7. Why ResNets?
**Level:** Advanced  
**Tags:** res  
**Answer:** Skip connections ease gradient flow / optimization of deep nets.

**Self-check:** Highway nets?

### Q8. Why conv for images?
**Level:** Intermediate  
**Tags:** cnn  
**Answer:** Local receptive fields + weight sharing.

**Self-check:** Pool role?

### Q9. RNN problem & LSTM fix?
**Level:** Intermediate  
**Tags:** rnn  
**Answer:** Vanishing over long time; gates in LSTM/GRU.

**Self-check:** Why transformers won NLP?

### Q10. Self-attention formula?
**Level:** Advanced  
**Tags:** attn  
**Answer:** softmax(QKᵀ/√d)V.

**Self-check:** Why scale √d?

### Q11. Causal vs bidirectional attention?
**Level:** Advanced  
**Tags:** mask  
**Answer:** Causal for generation; bidirectional for understanding.

**Self-check:** KV cache link?

### Q12. Positional encodings?
**Level:** Advanced  
**Tags:** pos  
**Answer:** Attention is permutation-invariant without positions — add sin/cos, learned, or RoPE.

**Self-check:** RoPE benefit?

### Q13. Multi-head purpose?
**Level:** Stretch  
**Tags:** mha  
**Answer:** Different heads learn different relations/subspaces.

**Self-check:** Head dim trade?

### Q14. Cross-entropy with softmax?
**Level:** Intermediate  
**Tags:** loss  
**Answer:** Penalizes wrong class probs; pairs with logits.

**Self-check:** Label smoothing?

### Q15. He/Xavier intuition?
**Level:** Advanced  
**Tags:** init  
**Answer:** Scale initial weights to keep activation variance stable.

**Self-check:** Wrong init symptom?

### Q16. Mixed precision training?
**Level:** Stretch  
**Tags:** mixprec  
**Answer:** FP16/BF16 compute + FP32 master weights — speed/memory.

**Self-check:** Loss scaling?

### Q17. Transfer learning?
**Level:** Intermediate  
**Tags:** transfer  
**Answer:** Reuse pretrained features; freeze/finetune.

**Self-check:** When from scratch?

### Q18. GAN idea (light)?
**Level:** Advanced  
**Tags:** gan  
**Answer:** Generator vs discriminator adversarial — unstable training.

**Self-check:** Mode collapse?

### Q19. Epoch vs batch vs iteration?
**Level:** Basic  
**Tags:** epoch  
**Answer:** Epoch full pass; batch subset; iteration one update.

**Self-check:** Batch size trade?

### Q20. Exploding grads fix?
**Level:** Advanced  
**Tags:** explod  
**Answer:** Clip grads, lower LR, residual/LN, better init.

**Self-check:** Detect how?

### Q21. SSM vs Transformer (awareness)?
**Level:** Stretch  
**Tags:** ssm  
**Answer:** State-space models target efficient long sequences; transformers still general default.

**Self-check:** When consider?

### Q22. What are embeddings?
**Level:** Intermediate  
**Tags:** emb  
**Answer:** Dense vectors for discrete tokens/items; similar ⇒ nearby.

**Self-check:** Word2vec vs contextual?

### Q23. Quadratic attention cost?
**Level:** Advanced  
**Tags:** seqlen  
**Answer:** O(T²) memory/compute in vanilla attention — long context expensive.

**Self-check:** Mitigations?

### Q24. DL overfitting remedies?
**Level:** Basic  
**Tags:** overfit-dl  
**Answer:** More data/aug, dropout, wd, early stop, simpler net.

**Self-check:** Huge model small data?

### Q25. Why LayerNorm common in Transformers?
**Level:** Advanced  
**Tags:** ln  
**Answer:** Normalize per token/features — stable independent of batch size (unlike BN).

**Self-check:** Pre-LN vs post-LN?

