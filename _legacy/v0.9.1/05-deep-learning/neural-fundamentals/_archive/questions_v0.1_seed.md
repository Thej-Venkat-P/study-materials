<!-- kb_id: dl-nn-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Neural Fundamentals
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Building blocks of a neural net?
**Level:** Basic  
**Tags:** nn  
**Answer:** Neurons/layers, weights/biases, activations, loss, optimizer — trained via backprop.

**Self-check:** Role of activation nonlinearity?

### Q2. Sigmoid vs ReLU?
**Level:** Basic  
**Tags:** activations  
**Answer:** Sigmoid saturates (vanishing grads), outputs (0,1). ReLU sparse/fast; dying ReLU risk; default for many hidden layers.

**Self-check:** When use softmax?

### Q3. Explain backpropagation.
**Level:** Intermediate  
**Tags:** backprop  
**Answer:** Chain rule propagating ∂L downstream→upstream to get weight gradients; optimizer updates weights.

**Self-check:** Vanishing gradient causes?

### Q4. How prevent overfitting in NNs?
**Level:** Intermediate  
**Tags:** regularization  
**Answer:** More data, weight decay, dropout, early stopping, augmentation, simpler arch, batch/layer norm (indirect).

**Self-check:** Dropout at inference?

<!-- superseded -->
