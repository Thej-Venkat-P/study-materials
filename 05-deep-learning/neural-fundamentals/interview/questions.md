<!-- kb_id: dl-nn-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Neural Fundamentals

**Style:** beginner-detailed · **Count:** 10

MLP, activations, backprop.

### Q1. What is a neural network?
**Level:** Basic  
**Tags:** nn

**Terms to know:**
- **Neuron:** Unit computing weighted sum + nonlinearity.
- **Layer:** Stack of neurons.

**Answer:**
Composable math layers that learn features/weights from data via gradient descent.

**Example:**
MLP classifier

**Self-check:** Why nonlinearity needed?

### Q2. Activation functions?
**Level:** Basic  
**Tags:** act

**Terms to know:**
- **ReLU:** max(0,x).
- **Sigmoid:** Squashes to (0,1).

**Answer:**
Introduce nonlinearity. ReLU common in hidden layers; sigmoid/softmax for probabilities.

**Example:**
hidden ReLU, output softmax

**Self-check:** Dying ReLU?

### Q3. What is backpropagation?
**Level:** Intermediate  
**Tags:** bp

**Terms to know:**
- **Chain rule:** Derivative of composition.
- **Gradient:** Direction of steepest increase of loss.

**Answer:**
Compute how each weight affected the loss by chaining local derivatives backward; then optimizer steps opposite the gradient.

**Example:**
loss.backward()

**Self-check:** Vanishing gradient cause?

### Q4. Loss function role?
**Level:** Basic  
**Tags:** loss

**Terms to know:**
- **Loss:** Scalar measuring prediction error.

**Answer:**
Training minimizes loss—MSE for regression, cross-entropy for classification.

**Example:**
CE with logits

**Self-check:** Why not accuracy as loss?

### Q5. Overfitting in DL?
**Level:** Intermediate  
**Tags:** reg

**Terms to know:**
- **Dropout:** Randomly zero units while training.

**Answer:**
More data/aug, weight decay, dropout, early stop, simpler nets.

**Example:**
dropout 0.5

**Self-check:** Dropout at inference?

### Q6. Epoch vs batch vs iteration?
**Level:** Basic  
**Tags:** train

**Terms to know:**
- **Epoch:** One pass over training data.

**Answer:**
Batch=subset; iteration=one update; epoch=full pass.

**Example:**
1000 samples batch 100 → 10 iters/epoch

**Self-check:** Larger batch effect?

### Q7. Weight initialization why?
**Level:** Advanced  
**Tags:** init

**Terms to know:**
- **Xavier/He:** Init schemes matching activation variance.

**Answer:**
Bad init → saturating activations or exploding signals; He for ReLU.

**Example:**
kaiming_normal_

**Self-check:** Symmetry breaking?

### Q8. Softmax?
**Level:** Basic  
**Tags:** softmax

**Terms to know:**
- **Softmax:** Turns scores into probabilities summing to 1.

**Answer:**
Used for multiclass outputs; pair with cross-entropy carefully (use logits APIs).

**Example:**
3-class probs

**Self-check:** Temperature in softmax?

### Q9. Regularization L2 vs dropout?
**Level:** Intermediate  
**Tags:** reg

**Terms to know:**
- **Weight decay:** Penalty on large weights.

**Answer:**
L2 shrinks weights; dropout noise forces redundancy—often combined.

**Example:**
AdamW + dropout

**Self-check:** When prefer which?

### Q10. Universal approximation intuition?
**Level:** Advanced  
**Tags:** theory

**Terms to know:**
- **UAT:** Wide nets can approximate continuous functions.

**Answer:**
Expressivity ≠ easy learning; depth/induction biases matter in practice.

**Example:**
MLP approx sine

**Self-check:** Why depth helps?

