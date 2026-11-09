<!-- kb_id: dl-opt-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — DL Optimization

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for DL Optimization.

### Q1. SGD vs Adam?
**Level:** Intermediate  
**Tags:** opt

**Terms to know:**
- **SGD:** Stochastic gradient descent.
- **Adam:** Adaptive moment estimation optimizer.

**Answer:**
SGD(+momentum) simple and often generalizes well; Adam adapts step sizes per parameter and is a strong default to start.

**Example:**
Adam lr 1e-3 common start

**Self-check:** What is momentum?

### Q2. Learning rate too high/low?
**Level:** Basic  
**Tags:** lr

**Terms to know:**
- **Learning rate:** Step size for weight updates.

**Answer:**
Too high → loss explodes/diverges; too low → training crawls.

**Example:**
loss NaNs

**Self-check:** What is LR warmup?

### Q3. Vanishing gradients?
**Level:** Intermediate  
**Tags:** grads

**Terms to know:**
- **Vanishing gradient:** Gradients become tiny in deep/back-through-time nets.

**Answer:**
Caused by saturating activations / depth; mitigated by ReLU, residuals, LN, better init.

**Example:**
sigmoid deep net stuck

**Self-check:** Exploding grads fix?

### Q4. Gradient clipping?
**Level:** Intermediate  
**Tags:** clip

**Terms to know:**
- **Clipping:** Capping gradient norms before the update.

**Answer:**
Prevents huge updates that destabilize training—common in RNNs/Transformers.

**Example:**
clip_grad_norm_

**Self-check:** When still diverge?

### Q5. BatchNorm vs LayerNorm?
**Level:** Advanced  
**Tags:** norm

**Terms to know:**
- **BatchNorm:** Stats over batch.
- **LayerNorm:** Stats over features for each example.

**Answer:**
BN depends on batch size/train-eval; LN common in Transformers and stable with small batches.

**Example:**
Pre-LN Transformer

**Self-check:** Why BN bad for batch size 1?

### Q6. LR schedule types?
**Level:** Intermediate  
**Tags:** sched

**Terms to know:**
- **Cosine schedule:** LR follows a cosine decay.

**Answer:**
Step decay, cosine, warmup then decay—help converge and escape plateaus.

**Example:**
warmup 1k steps

**Self-check:** Why warmup helps large batches?

### Q7. Mini-batch why?
**Level:** Basic  
**Tags:** batch

**Terms to know:**
- **Mini-batch:** Subset of data per update.

**Answer:**
Balances noisy updates vs compute efficiency on GPUs.

**Example:**
batch 32/128

**Self-check:** Too large batch downside?

### Q8. Weight decay?
**Level:** Intermediate  
**Tags:** reg

**Terms to know:**
- **Weight decay:** Penalty on large weights / L2-style.

**Answer:**
Reduces overfitting by discouraging huge parameters; related to L2 but implementation details differ in AdamW.

**Example:**
AdamW

**Self-check:** Overfit symptom?

### Q9. Early stopping?
**Level:** Basic  
**Tags:** early

**Terms to know:**
- **Early stopping:** Stop when validation metric stops improving.

**Answer:**
Simple regularizer; watch for noisy val—use patience.

**Example:**
patience=5

**Self-check:** Leakage if val reused too much?

### Q10. Mixed precision?
**Level:** Advanced  
**Tags:** amp

**Terms to know:**
- **AMP:** Automatic mixed precision—FP16/BF16 compute.

**Answer:**
Faster/less memory with care for loss scaling/stability.

**Example:**
torch.cuda.amp

**Self-check:** When quality drops?

