<!-- kb_id: dl-fw-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — DL Frameworks (PyTorch)

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for DL Frameworks (PyTorch).

### Q1. What is a tensor?
**Level:** Basic  
**Tags:** tensor

**Terms to know:**
- **Tensor:** N-dimensional array with optional autograd & device.

**Answer:**
Core data structure—like NumPy on CPU/GPU with gradient tracking.

**Example:**
torch.randn(2,3)

**Self-check:** Move tensor to GPU how?

### Q2. What does loss.backward() do?
**Level:** Basic  
**Tags:** autograd

**Terms to know:**
- **Autograd:** Automatic differentiation engine.
- **Gradient:** .grad field storing dLoss/dParam.

**Answer:**
Walks the computation graph and accumulates gradients on leaf parameters.

**Example:**
loss.backward(); optimizer.step()

**Self-check:** Why zero_grad first?

### Q3. train() vs eval()?
**Level:** Intermediate  
**Tags:** modes

**Terms to know:**
- **Dropout/BN:** Layers that behave differently at train vs eval.

**Answer:**
train enables dropout/BN training behavior; eval switches to inference behavior—forgetting this causes bugs.

**Example:**
model.eval(); torch.no_grad()

**Self-check:** What happens if BN left in train at serve?

### Q4. Why torch.no_grad()?
**Level:** Intermediate  
**Tags:** infer

**Terms to know:**
- **Inference:** Forward pass without learning.

**Answer:**
Disables gradient tracking—faster/less memory for prediction.

**Example:**
with torch.no_grad(): y=model(x)

**Self-check:** Still need model.eval()?

### Q5. Parameter vs buffer?
**Level:** Advanced  
**Tags:** nn

**Terms to know:**
- **Parameter:** Learnable weight registered for optim.
- **Buffer:** State kept in state_dict but not optimized (e.g., BN running mean).

**Answer:**
Both save in state_dict; only parameters get gradients/updates.

**Example:**
BN running_mean

**Self-check:** Where see them?

### Q6. DataLoader role?
**Level:** Basic  
**Tags:** data

**Terms to know:**
- **DataLoader:** Iterator batching/shuffling/prefetching dataset samples.

**Answer:**
Handles batching, shuffling, multiprocessing workers for input pipeline.

**Example:**
batch_size=32 num_workers=4

**Self-check:** Too many workers downside?

### Q7. Save/load model?
**Level:** Intermediate  
**Tags:** io

**Terms to know:**
- **state_dict:** Mapping of parameter/buffer tensors.

**Answer:**
Prefer save state_dict + code definition over raw pickle of full object for clarity/portability.

**Example:**
torch.save(model.state_dict(), path)

**Self-check:** Why also save optimizer state?

### Q8. CPU vs CUDA errors?
**Level:** Intermediate  
**Tags:** device

**Terms to know:**
- **Device mismatch:** Tensors on different devices.

**Answer:**
Model and batch must be on same device; common RuntimeError otherwise.

**Example:**
x.to(device); model.to(device)

**Self-check:** How pick device cleanly?

### Q9. Gradient accumulation?
**Level:** Advanced  
**Tags:** mem

**Terms to know:**
- **Accumulation:** Sum grads over micro-batches before step.

**Answer:**
Simulates larger batch when memory limited.

**Example:**
loss/accum_steps; step every N

**Self-check:** Need to scale loss?

### Q10. Lightning/HF role?
**Level:** Advanced  
**Tags:** ecosystem

**Terms to know:**
- **Hugging Face:** Ecosystem for pretrained models/tokenizers.

**Answer:**
Higher-level libs reduce boilerplate; still understand raw loop for interviews.

**Example:**
Trainer API

**Self-check:** What must you still know?

