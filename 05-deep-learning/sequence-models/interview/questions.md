<!-- kb_id: dl-seq-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Sequence Models

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Sequence Models.

### Q1. What is an RNN?
**Level:** Basic  
**Tags:** rnn

**Terms to know:**
- **RNN:** Recurrent Neural Network—uses hidden state across time.

**Answer:**
Processes sequences step-by-step, feeding previous hidden state forward—good for order-sensitive data.

**Example:**
next-char prediction toy

**Self-check:** What is BPTT?

### Q2. Vanishing grads in RNNs?
**Level:** Intermediate  
**Tags:** grads

**Terms to know:**
- **BPTT:** Backprop Through Time.

**Answer:**
Multiplying many small derivatives through time shrinks gradients—hard to learn long gaps.

**Example:**
signal from token 1 to token 100 fades

**Self-check:** How LSTM helps?

### Q3. LSTM gates intuition?
**Level:** Intermediate  
**Tags:** lstm

**Terms to know:**
- **Gate:** Sigmoid-controlled valve for information flow.
- **Cell state:** Long-term memory pathway in LSTM.

**Answer:**
Forget/input/output gates decide what to keep/write/read—improves long-range learning vs vanilla RNN.

**Example:**
forget gate ≈ 1 keeps memory

**Self-check:** GRU vs LSTM one line?

### Q4. Teacher forcing?
**Level:** Advanced  
**Tags:** train

**Terms to know:**
- **Teacher forcing:** Train with ground-truth previous tokens instead of model predictions.

**Answer:**
Speeds/stabilizes training but can mismatch inference—scheduled sampling variants exist.

**Example:**
seq2seq training

**Self-check:** Exposure bias?

### Q5. When use RNN over Transformer?
**Level:** Advanced  
**Tags:** choice

**Terms to know:**
- **Streaming:** Process tokens as they arrive with bounded state.

**Answer:**
Some streaming/low-memory/time-series niches; most NLP now Transformers.

**Example:**
tiny edge device

**Self-check:** Why Transformers train more parallel?

### Q6. Sequence padding/masking?
**Level:** Intermediate  
**Tags:** batch

**Terms to know:**
- **Padding:** Fill shorter sequences to equal length in a batch.

**Answer:**
Batching variable lengths needs pad + mask so pads don't affect loss/attention.

**Example:**
pad to max len

**Self-check:** What if you forget the mask?

### Q7. Stateful vs stateless RNN APIs?
**Level:** Advanced  
**Tags:** api

**Terms to know:**
- **Hidden state:** Vector carrying history.

**Answer:**
Whether hidden state carries across batches—easy to misuse and leak across unrelated sequences.

**Example:**
reset state each batch

**Self-check:** When stateful helps?

### Q8. Many-to-one vs many-to-many?
**Level:** Basic  
**Tags:** shapes

**Terms to know:**
- **Many-to-one:** Sequence in, single label out.

**Answer:**
Sentiment=many-to-one; tagging/translation=many-to-many variants.

**Example:**
classify movie review

**Self-check:** Example many-to-many?

### Q9. Bidirectional RNN?
**Level:** Intermediate  
**Tags:** bi

**Terms to know:**
- **Bidirectional:** Process sequence forward and backward.

**Answer:**
Uses future context—great for understanding, not for real-time left-to-right generation.

**Example:**
BiLSTM NER

**Self-check:** Why not for next-token LM?

### Q10. Exploding grads symptom?
**Level:** Intermediate  
**Tags:** stability

**Terms to know:**
- **Exploding gradient:** Updates become huge.

**Answer:**
Loss NaNs/spikes; clip gradients; check LR/init.

**Example:**
grad norm huge

**Self-check:** First two debug steps?

