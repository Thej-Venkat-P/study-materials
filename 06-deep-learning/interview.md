# Deep learning — interview question bank

**06 · Deep learning › Interview bank** · 54 questions · Level: Core · updated: 2026-11-28

**How to use this bank.** 54 questions in 9 groups that follow the track in order: neural-network foundations, optimisation and training dynamics, regularisation and normalisation, PyTorch, convolutional networks, sequence models, attention and transformers, representation learning and generative models, and practical deep learning. Cover the answer, say yours out loud as if to an interviewer (60 to 90 seconds, with one concrete example or formula), then open the answer and compare. Every answer ends with the lesson that teaches it; go back there when your answer was thin. Groups 7 and 9 come up in almost every machine-learning interview today; group 1's backpropagation and softmax questions are the classic warm-up.

---

## 1. Neural-network foundations (lessons 01-04)

**Q1. What is a perceptron, why can't it solve XOR, and how does a multilayer perceptron fix that?**

<details><summary>Answer</summary>

A perceptron computes a weighted sum of its inputs plus a bias and outputs 1 if it is positive: its decision boundary is a single straight line (a hyperplane). XOR's positive points (0, 1) and (1, 0) cannot be separated from (0, 0) and (1, 1) by one line, so no perceptron solves it. A multilayer perceptron adds a hidden layer with a non-linear activation: the hidden units carve the plane with several lines and the output unit combines them, for example "OR but not AND".

Lesson: [01 · Neurons and perceptrons](01_neurons_and_perceptrons.ipynb)
</details>

**Q2. What does the universal approximation theorem say, and what does it not say?**

<details><summary>Answer</summary>

A network with one hidden layer and a suitable non-linear activation can approximate any continuous function on a bounded domain to any accuracy, given enough hidden units. It says nothing about how many units are needed (possibly exponentially many), whether gradient descent will find the weights, or whether the result generalises from finite data. In practice depth makes many functions far cheaper to represent than width, which is why deep networks are used.

Lesson: [01 · Neurons and perceptrons](01_neurons_and_perceptrons.ipynb)
</details>

**Q3. Why do neural networks need non-linear activation functions?**

<details><summary>Answer</summary>

A composition of linear layers is itself a single linear map ($W_2 W_1 x$ is just $W x$), so without non-linearities a deep network is no more expressive than linear regression. Non-linear activations between layers let the network bend its decision boundaries and represent complex functions. The activation also shapes the gradients that flow back, which is why the choice matters for trainability, not only for expressiveness.

Lesson: [02 · Activation functions](02_activation_functions.ipynb)
</details>

**Q4. Compare sigmoid, tanh, ReLU and GELU. What is a dead ReLU?**

<details><summary>Answer</summary>

Sigmoid squashes to (0, 1) and tanh to (−1, 1); both saturate for large inputs, where their derivatives (at most 0.25 and 1) vanish, which slows deep networks. ReLU, $\max(0, x)$, does not saturate for positive inputs, is cheap, and became the default for MLPs and CNNs. GELU and SiLU are smooth ReLU-like functions used in transformers. A dead ReLU is a unit whose input is negative for every example, so its output and gradient are always zero and it never recovers; causes are large learning rates or bad initialisation, and Leaky ReLU or careful initialisation reduce it.

Lesson: [02 · Activation functions](02_activation_functions.ipynb)
</details>

**Q5. Why is softmax paired with cross-entropy, and what is the gradient of their combination?**

<details><summary>Answer</summary>

Softmax turns logits into a probability distribution and cross-entropy is the negative log-probability of the true class, which is the maximum-likelihood loss for classification. Combined, the gradient with respect to the logits is simply $p - y$ (predicted probabilities minus the one-hot target): large when confidently wrong, small when right. Frameworks compute them together from logits (`F.cross_entropy`) using the log-sum-exp trick for numerical stability, which is why you must not apply softmax yourself first.

Lesson: [03 · Loss functions](03_loss_functions.ipynb)
</details>

**Q6. When would you use MSE, MAE or the Huber loss?**

<details><summary>Answer</summary>

MSE (squared error) is the maximum-likelihood loss under Gaussian noise; it predicts the conditional mean and punishes large errors heavily, so outliers dominate. MAE predicts the conditional median and is robust to outliers, but its gradient has constant size and is not smooth at zero. Huber is quadratic for small errors and linear for large ones, combining MSE's smooth optimisation near the optimum with MAE's robustness; its threshold is a hyperparameter.

Lesson: [03 · Loss functions](03_loss_functions.ipynb)
</details>

**Q7. Explain backpropagation.**

<details><summary>Answer</summary>

The forward pass computes the loss through a computational graph of simple operations and stores intermediate values. The backward pass applies the chain rule in reverse topological order: starting from $\partial L/\partial L = 1$, each operation multiplies the incoming gradient by its local derivative and passes it to its inputs, adding contributions where a value is used several times. This reverse-mode differentiation gives the gradient with respect to every parameter for about the cost of one or two forward passes, whatever the number of parameters.

Lesson: [04 · Backpropagation from scratch](04_backpropagation_from_scratch.ipynb)
</details>

**Q8. How do you check that your gradients are correct?**

<details><summary>Answer</summary>

Gradient checking: for a few parameters, compare the analytic gradient with a centred finite difference $(L(\theta + \varepsilon) - L(\theta - \varepsilon)) / 2\varepsilon$, using double precision and $\varepsilon$ around $10^{-5}$ to $10^{-6}$, and look at the relative error (about $10^{-7}$ or smaller is good). Do it on a small network and batch, with dropout off, and away from kinks such as ReLU at zero. In PyTorch, `torch.autograd.gradcheck` automates this for custom operations.

Lesson: [04 · Backpropagation from scratch](04_backpropagation_from_scratch.ipynb)
</details>

---

## 2. Optimisation and training dynamics (lessons 05-06)

**Q9. Compare SGD, SGD with momentum and Adam.**

<details><summary>Answer</summary>

SGD steps against the current mini-batch gradient. Momentum keeps an exponentially weighted average of past gradients, which damps oscillations across steep directions and speeds up progress along shallow, consistent ones (Nesterov evaluates the gradient at the look-ahead point). Adam additionally divides each parameter's step by a running root-mean-square of its gradients, so every parameter gets its own effective learning rate, and it works well with little tuning. Well-tuned SGD with momentum is still competitive for some vision models; Adam or AdamW is the default for transformers.

Lesson: [05 · Optimizers](05_optimizers.ipynb)
</details>

**Q10. What does Adam keep track of, and why does it need bias correction?**

<details><summary>Answer</summary>

For each parameter Adam keeps $m$, an exponential moving average of the gradient (momentum, $\beta_1 \approx 0.9$), and $v$, a moving average of the squared gradient ($\beta_2 \approx 0.999$), and steps by $\eta\,\hat m / (\sqrt{\hat v} + \varepsilon)$. Both averages start at zero, so in the first steps they are biased towards zero; dividing by $1 - \beta^t$ corrects this, which matters most for $v$ with $\beta_2$ close to 1. Without the correction, the first updates would be much too large or too small.

Lesson: [05 · Optimizers](05_optimizers.ipynb)
</details>

**Q11. What is Muon, and how is it used (as of November 2026)?**

<details><summary>Answer</summary>

Muon is an optimiser for the 2-D weight matrices of hidden layers: it takes the momentum of the gradient and replaces it by an approximately orthogonal matrix with the same "directions", computed with a few Newton–Schulz iterations, so that the update changes all directions of the matrix by similar amounts. Embeddings, output layers, biases and norm parameters are still trained with AdamW. It has been used to train large language models (Kimi K2 used MuonClip, a variant that also caps the attention logits), and PyTorch ships `torch.optim.Muon`.

Lesson: [05 · Optimizers](05_optimizers.ipynb)
</details>

**Q12. Why use a learning-rate warmup and a cosine decay?**

<details><summary>Answer</summary>

At the start the weights are random and adaptive optimisers' statistics are unreliable, so a large learning rate can push the model into bad regions or cause divergence; a linear warmup over the first few hundred or thousand steps ramps the rate up safely, which matters most for transformers and large batches. Later, lowering the learning rate lets the model settle into a minimum instead of bouncing around it; cosine decay does this smoothly towards a small final value and is a robust default (step decay, linear decay and warmup-stable-decay schedules are alternatives).

Lesson: [06 · Training dynamics](06_training_dynamics.ipynb)
</details>

**Q13. How does the batch size affect training?**

<details><summary>Answer</summary>

Larger batches give less noisy gradient estimates and use hardware better, but each example is seen in fewer update steps, and beyond a "critical" batch size more examples per step stop reducing the number of steps needed. A common heuristic is to scale the learning rate with the batch size (linearly for SGD, roughly with the square root for Adam), with warmup. Small batches add gradient noise that can act as a regulariser. When memory limits the batch, gradient accumulation simulates a larger one.

Lesson: [06 · Training dynamics](06_training_dynamics.ipynb)
</details>

**Q14. Why does weight initialisation matter? Compare Xavier and He initialisation.**

<details><summary>Answer</summary>

If weights are too small, activations and gradients shrink layer after layer; too large, they explode; identical weights make units learn the same thing (symmetry). Good schemes keep the variance of activations roughly constant across layers: Xavier (Glorot) uses variance $2/(n_\text{in} + n_\text{out})$, designed for tanh or sigmoid; He (Kaiming) uses $2/n_\text{in}$, compensating for ReLU zeroing half of its inputs. Normalisation layers and residual connections make networks less sensitive, but initialisation still matters for deep stacks.

Lesson: [06 · Training dynamics](06_training_dynamics.ipynb)
</details>

**Q15. What are vanishing and exploding gradients, and what is gradient clipping?**

<details><summary>Answer</summary>

Backpropagation multiplies many layer Jacobians; if their scale is consistently below 1, gradients shrink exponentially towards the early layers (vanishing), above 1 they blow up (exploding). Remedies: ReLU-family activations, careful initialisation, normalisation layers, residual connections, and for recurrent networks LSTM/GRU gates. Gradient clipping rescales the whole gradient vector when its global norm exceeds a threshold, $g \leftarrow g \cdot \min(1, c / \|g\|)$, which prevents single huge steps; it is standard in transformer and RNN training.

Lesson: [06 · Training dynamics](06_training_dynamics.ipynb)
</details>

---

## 3. Regularisation and normalisation (lesson 07)

**Q16. What is the difference between L2 regularisation and weight decay, and why does AdamW exist?**

<details><summary>Answer</summary>

L2 adds $\tfrac{\lambda}{2}\|w\|^2$ to the loss, i.e. $\lambda w$ to the gradient; weight decay shrinks the weights by a factor $1 - \eta\lambda$ each step. For plain SGD they are the same. In Adam the $\lambda w$ term gets divided by $\sqrt{\hat v}$, so weights with large gradient history are barely regularised and others strongly; AdamW applies the decay directly to the weights, decoupled from the adaptive step, so every weight decays at the same rate. AdamW generalises better and is the default for transformers.

Lesson: [07 · Regularization and normalization](07_regularization_and_normalization.ipynb)
</details>

**Q17. How does dropout work, and what changes at inference time?**

<details><summary>Answer</summary>

During training each activation is set to zero with probability $p$, independently for every example and step, so units cannot rely on specific partners; it acts like training an ensemble of thinned networks with shared weights. With inverted dropout the surviving activations are scaled by $1/(1 - p)$ during training, so at inference dropout is simply switched off (`model.eval()`) and expected activations match. Forgetting `model.eval()` gives noisy, worse predictions.

Lesson: [07 · Regularization and normalization](07_regularization_and_normalization.ipynb)
</details>

**Q18. Compare BatchNorm, LayerNorm and RMSNorm. Which do transformers use, and why?**

<details><summary>Answer</summary>

BatchNorm normalises each feature over the batch (and spatial positions for images), keeps running statistics for inference, and so behaves differently in training and evaluation and depends on batch size. LayerNorm normalises each example over its own features, identically in training and inference. RMSNorm only divides by the root mean square, without subtracting the mean, which is cheaper and works as well. Transformers handle variable-length sequences with small per-device batches and generate one token at a time, so they use LayerNorm or, in most open LLMs as of November 2026, RMSNorm.

Lesson: [07 · Regularization and normalization](07_regularization_and_normalization.ipynb)
</details>

**Q19. Your validation loss starts rising while the training loss keeps falling. What do you do?**

<details><summary>Answer</summary>

That is overfitting. Cheapest first: early stopping or keeping the best checkpoint; more or cleaner data and augmentation that matches test-time variation; weight decay (AdamW); dropout; a smaller model or fewer epochs; label smoothing for over-confident classifiers. Also check for label noise and leakage, and that the validation set comes from the same distribution as the test data. Note that validation accuracy and loss can peak at different epochs; monitor the metric you care about.

Lesson: [07 · Regularization and normalization](07_regularization_and_normalization.ipynb)
</details>

**Q20. When does data augmentation help, and what are its pitfalls?**

<details><summary>Answer</summary>

Augmentation trains on label-preserving transformations of the inputs (crops, flips, small rotations, colour changes, noise), which makes the model invariant to those transformations and acts as a strong regulariser, especially in vision with little data. It helps when the transformations match variation the model will meet at test time; otherwise it can waste capacity or even hurt. Pitfalls: transformations that change the label (a flipped 6 becomes a 9, mirrored text), and applying random augmentation to validation or test data.

Lesson: [07 · Regularization and normalization](07_regularization_and_normalization.ipynb)
</details>

---

## 4. PyTorch in practice (lessons 08-09)

**Q21. What do `requires_grad`, `backward()` and `zero_grad()` do?**

<details><summary>Answer</summary>

Tensors with `requires_grad=True` (all `nn.Parameter`s) are tracked by autograd: every operation on them records a node in a computation graph. `loss.backward()` traverses that graph in reverse and **adds** each parameter's gradient into its `.grad` attribute. Because gradients accumulate, you call `optimizer.zero_grad()` (or `model.zero_grad()`) before each backward pass; forgetting it mixes gradients of different steps. Accumulation is also useful on purpose, to simulate larger batches.

Lesson: [08 · PyTorch tensors and autograd](08_pytorch_tensors_and_autograd.ipynb)
</details>

**Q22. What is the difference between `model.eval()` and `torch.no_grad()`?**

<details><summary>Answer</summary>

`model.eval()` switches layers to inference behaviour: dropout is turned off and BatchNorm uses its running statistics instead of batch statistics (`model.train()` switches back). `torch.no_grad()` (or `torch.inference_mode()`) stops autograd from recording operations, saving memory and time. They are independent: for evaluation you normally want both; for fine-tuning with frozen BatchNorm you might use `eval()` on some modules while still computing gradients.

Lesson: [09 · PyTorch training loop](09_pytorch_training_loop.ipynb)
</details>

**Q23. What are `Dataset` and `DataLoader` responsible for?**

<details><summary>Answer</summary>

A `Dataset` answers "how many examples?" (`__len__`) and "give me example i" (`__getitem__`), including loading and per-example transforms. A `DataLoader` draws indices (shuffled each epoch if requested), fetches examples, collates them into batched tensors, and can do this in parallel worker processes (`num_workers`) with pinned memory for fast GPU transfer. Pass a seeded `generator` for a reproducible order, and watch the last partial batch (`drop_last`).

Lesson: [09 · PyTorch training loop](09_pytorch_training_loop.ipynb)
</details>

**Q24. How do you save and resume training correctly?**

<details><summary>Answer</summary>

Save `state_dict`s, not whole pickled objects: the model's parameters and buffers, the optimiser's state (Adam's moments and step counts), the learning-rate scheduler, the epoch or step, the random-number-generator states, and the best validation score. To resume, rebuild the objects, load the state dicts and continue from the saved step; restoring only the model weights while re-creating the optimiser restarts Adam's statistics and the schedule, which changes training. Keep the best checkpoint by validation score as well as the latest.

Lesson: [09 · PyTorch training loop](09_pytorch_training_loop.ipynb)
</details>

---

## 5. Convolutional networks (lessons 10-11)

**Q25. Why use convolutions for images instead of fully connected layers?**

<details><summary>Answer</summary>

A dense layer connects every pixel to every unit, which needs enormous numbers of weights and ignores the image's structure. A convolution slides a small kernel over the image: each output depends only on a local patch (locality), the same weights are used at every position (weight sharing, far fewer parameters), and a shifted input gives a shifted output (translation equivariance). Stacking convolutions and pooling builds hierarchical features, from edges to textures to object parts.

Lesson: [10 · Convolutions](10_convolutions.ipynb)
</details>

**Q26. How do you compute the output size of a convolution, and what is the receptive field?**

<details><summary>Answer</summary>

For input size $n$, kernel $k$, padding $p$, stride $s$ and dilation $d$: $\lfloor (n + 2p - d(k - 1) - 1)/s \rfloor + 1$; "same" padding with stride 1 uses $p = (k - 1)/2$ for odd $k$. The receptive field of a unit is the region of the input that can influence it; it grows with each layer, faster with strides, pooling and dilation (two stacked 3 × 3 convolutions see 5 × 5, three see 7 × 7). Deep CNNs need receptive fields that cover the objects they must recognise.

Lesson: [10 · Convolutions](10_convolutions.ipynb)
</details>

**Q27. What do pooling layers and 1 × 1 convolutions do?**

<details><summary>Answer</summary>

Pooling (max or average) downsamples feature maps, reducing computation and adding a little translation invariance; global average pooling at the end replaces large fully connected layers. A 1 × 1 convolution mixes channels at each position without looking at neighbours: a per-pixel linear layer used to change the number of channels cheaply, for example in bottleneck blocks and in depthwise-separable convolutions. Too much early pooling throws away spatial detail needed for localisation.

Lesson: [10 · Convolutions](10_convolutions.ipynb)
</details>

**Q28. Why do ResNet's skip connections make very deep networks trainable?**

<details><summary>Answer</summary>

Plain deep networks get *worse* training error beyond a certain depth, an optimisation problem rather than overfitting. A residual block computes $x + F(x)$: if the extra layers are not useful, $F$ can stay near zero and the block is close to the identity, so adding depth cannot easily hurt, and gradients flow directly through the identity paths to early layers. This allowed networks with 50 to over 100 layers, and residual connections are now in almost every deep architecture, transformers included.

Lesson: [11 · CNN architectures and transfer learning](11_cnn_architectures_and_transfer_learning.ipynb)
</details>

**Q29. Explain transfer learning. When do you freeze layers and when do you fine-tune everything?**

<details><summary>Answer</summary>

Start from a network pre-trained on a large data set, whose early layers already detect general features, and adapt it to a new task: replace the output head, then train. With little data or a task similar to the pre-training, freeze the backbone and train only the head (feature extraction); with more data or a more different task, fine-tune more or all layers with a smaller learning rate (often lower still for early layers), typically after first training the new head. Use the pre-training's input normalisation, and watch BatchNorm statistics with small batches.

Lesson: [11 · CNN architectures and transfer learning](11_cnn_architectures_and_transfer_learning.ipynb)
</details>

**Q30. What ideas make MobileNet and EfficientNet efficient?**

<details><summary>Answer</summary>

MobileNet replaces standard convolutions by depthwise-separable ones: a depthwise convolution filters each channel separately, then a 1 × 1 convolution mixes channels, cutting computation by roughly the kernel area (about 8 to 9 times for 3 × 3); later versions add inverted residual bottlenecks. EfficientNet scales depth, width and input resolution together with one compound coefficient, found to be more efficient than scaling any one of them. Both target accuracy per FLOP or per millisecond on phones and edge devices.

Lesson: [11 · CNN architectures and transfer learning](11_cnn_architectures_and_transfer_learning.ipynb)
</details>

---

## 6. Sequence models (lessons 12-13)

**Q31. How does a recurrent neural network process a sequence, and how is it trained?**

<details><summary>Answer</summary>

An RNN keeps a hidden state and updates it at every time step from the previous state and the current input, $h_t = \tanh(W_h h_{t-1} + W_x x_t + b)$, with the same weights at every step; outputs are read from the states. Training unrolls the recurrence into a deep feed-forward graph over the time steps and applies backpropagation through time (BPTT), summing the gradient contributions of every step to the shared weights; long sequences are often cut into chunks (truncated BPTT).

Lesson: [12 · Recurrent neural networks](12_recurrent_neural_networks.ipynb)
</details>

**Q32. Why do plain RNNs struggle with long-range dependencies?**

<details><summary>Answer</summary>

The gradient of a late loss with respect to an early state is a product of one Jacobian per time step. If these repeatedly shrink the signal (saturating tanh, recurrent weights with spectral radius below 1), the gradient vanishes exponentially with the distance, so the network cannot learn dependencies more than a few dozen steps apart; if they amplify it, gradients explode. Clipping handles explosion; vanishing needs architectural fixes: gated cells (LSTM, GRU), and ultimately attention.

Lesson: [12 · Recurrent neural networks](12_recurrent_neural_networks.ipynb)
</details>

**Q33. Explain the LSTM's gates and cell state.**

<details><summary>Answer</summary>

An LSTM adds a cell state $c_t$ that is updated additively: $c_t = f_t \odot c_{t-1} + i_t \odot \tilde c_t$, where the forget gate $f_t$ decides what to keep, the input gate $i_t$ what to write, and $\tilde c_t$ is the candidate content; the output gate $o_t$ decides what to expose, $h_t = o_t \odot \tanh(c_t)$. All gates are sigmoids of the current input and previous hidden state. Because the cell state is carried forward through multiplication by the forget gate (close to 1 when remembering) rather than through a squashing matrix product, gradients can survive over long spans.

Lesson: [13 · LSTM and GRU](13_lstm_and_gru.ipynb)
</details>

**Q34. How does a GRU differ from an LSTM, and when would you pick one?**

<details><summary>Answer</summary>

The GRU merges the cell and hidden state and uses two gates: an update gate that interpolates between the old state and a candidate, and a reset gate that controls how much of the old state feeds the candidate. It has about three quarters of an LSTM's parameters and is faster; performance is usually similar, with LSTMs sometimes better on tasks needing precise long memory. Choose by validation results and compute budget; for new sequence work, transformers or modern state-space models are usually considered first.

Lesson: [13 · LSTM and GRU](13_lstm_and_gru.ipynb)
</details>

**Q35. What is a sequence-to-sequence model, and what is teacher forcing?**

<details><summary>Answer</summary>

An encoder RNN reads the input sequence into a state (originally a single context vector) and a decoder RNN generates the output sequence one token at a time, starting from that state. With teacher forcing, the decoder receives the *true* previous token as input during training rather than its own prediction, which makes training fast and stable; at inference it must use its own predictions, a mismatch called exposure bias (mitigated by scheduled sampling, or tolerated). The single context vector became the bottleneck that attention removed.

Lesson: [13 · LSTM and GRU](13_lstm_and_gru.ipynb)
</details>

---

## 7. Attention and transformers (lessons 14-15)

**Q36. What problem did attention solve in sequence-to-sequence models?**

<details><summary>Answer</summary>

Classic seq2seq compressed the whole input into the encoder's final hidden state, a fixed-size vector, so long inputs could not be represented and quality fell with length. Attention keeps all encoder states; at each output step the decoder scores every input position, turns the scores into softmax weights and reads their weighted average, its own context vector. The model learns the alignment between input and output positions from the task loss alone, and gradients reach every input position directly.

Lesson: [14 · Attention mechanism](14_attention_mechanism.ipynb)
</details>

**Q37. Write down scaled dot-product attention. Why divide by $\sqrt{d_k}$?**

<details><summary>Answer</summary>

$\text{Attention}(Q, K, V) = \text{softmax}(QK^\top/\sqrt{d_k})\,V$, with the softmax over the keys for each query; masks set forbidden scores to $-\infty$. If query and key entries have zero mean and unit variance, their dot product has variance $d_k$; for $d_k$ of 64 or 128 the scores are large, the softmax saturates to nearly one-hot and its gradient vanishes. Dividing by $\sqrt{d_k}$ restores unit variance at initialisation. Bahdanau's additive score ($v^\top\tanh(W_s s + W_h h)$) is the older alternative; the dot product won because it is one matrix multiply.

Lesson: [14 · Attention mechanism](14_attention_mechanism.ipynb)
</details>

**Q38. What are queries, keys and values?**

<details><summary>Answer</summary>

The query expresses what a position is looking for, each key what a position offers as a match, and each value the information it hands over when matched; in self-attention all three are learned linear projections of the same token vectors. Separating keys from values lets the model match on one property (a position, a syntactic role) while transferring another (the content). In a model trained to reverse sequences, for example, the keys end up encoding mostly position while the values carry the tokens.

Lesson: [14 · Attention mechanism](14_attention_mechanism.ipynb)
</details>

**Q39. What is multi-head attention, and why use several heads?**

<details><summary>Answer</summary>

Project the input to queries, keys and values, split them into $h$ heads of size $d/h$, run scaled dot-product attention in each head independently, concatenate and apply an output projection. Different heads can attend to different things at once (the previous token, a subject, a matching bracket), whereas one softmax gives one weighting per query. The parameter count, $4d^2$ for the four projections, and the compute are the same as for a single full-width head.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

**Q40. Why do transformers need positional encodings? Compare sinusoidal, learned and rotary encodings.**

<details><summary>Answer</summary>

Self-attention is permutation-equivariant: shuffling the tokens shuffles the outputs the same way, so order is invisible without extra information. Sinusoidal encodings add fixed sine and cosine waves of many frequencies to the embeddings (dot products depend on relative offsets); learned absolute embeddings (GPT-2, BERT) add a trained vector per position but cannot extrapolate past the trained length; rotary embeddings (RoPE) rotate pairs of query and key dimensions by position-dependent angles inside attention, so scores depend on relative position. As of November 2026 RoPE is the standard in most open LLMs.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

**Q41. What is a causal mask, and why does it make language-model training efficient?**

<details><summary>Answer</summary>

It blocks each position from attending to later positions (scores above the diagonal set to $-\infty$), so the output at position $t$ depends only on tokens up to $t$. A sequence of length $T$ then provides $T$ next-token prediction problems in a single forward pass, with no leakage of the answers, which is what makes decoder training parallel (teacher forcing). At generation time the model runs one token at a time, caching past keys and values.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

**Q42. Compare encoder-only, decoder-only and encoder–decoder transformers. What is cross-attention?**

<details><summary>Answer</summary>

Encoder-only models (BERT) use bidirectional self-attention and produce contextual representations for classification, retrieval and embeddings, usually pre-trained by masked-token prediction. Decoder-only models (GPT, Llama) use causal self-attention and next-token prediction; they generate and are the basis of LLMs. Encoder–decoder models (the original Transformer, T5, Whisper) encode the input bidirectionally and decode causally; each decoder block adds cross-attention, whose queries come from the decoder and whose keys and values come from the encoder output.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

**Q43. Describe a transformer block. What is the difference between pre-norm and post-norm?**

<details><summary>Answer</summary>

A block has a multi-head self-attention sub-layer and a position-wise feed-forward network (usually $d \to 4d \to d$ with GELU or a gated variant), each wrapped in a residual connection and a normalisation layer; attention mixes information across positions, the FFN transforms each position and holds about two thirds of the roughly $12d^2$ parameters. Post-norm (the original) normalises after the residual addition; pre-norm normalises each sub-layer's input, $x + f(\text{LN}(x))$, leaving a clean identity path through the network, which trains deep stacks stably and is the modern default, with a final norm at the end.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

**Q44. Why did transformers replace RNNs, and what is their main cost?**

<details><summary>Answer</summary>

Transformers process all positions of a sequence in parallel during training and connect any two positions in one step, so they use GPUs efficiently, learn long-range dependencies easily and scale to huge models and data sets. Their cost is attention's quadratic time and memory in the sequence length, $O(T^2)$, plus a key–value cache that grows with the context during generation. Fused kernels (FlashAttention), sliding-window and sparse attention, and state-space or hybrid models address it.

Lesson: [15 · Transformers from scratch](15_transformers_from_scratch.ipynb)
</details>

---

## 8. Representation learning and generative models (lessons 16-18)

**Q45. Explain word2vec's skip-gram with negative sampling.**

<details><summary>Answer</summary>

Slide a window over text; each centre word should predict the words around it. Instead of a softmax over the whole vocabulary, a binary classifier on dot products separates real (centre, context) pairs, $\log\sigma(u_c \cdot v_w)$, from $K$ random "negative" words drawn from the unigram distribution raised to 0.75, $\log\sigma(-u_n \cdot v_w)$; frequent words are subsampled. Words used in similar contexts end up with similar vectors (the distributional hypothesis), compared with cosine similarity; antonyms are similar too, since they share contexts.

Lesson: [16 · Embeddings and representation learning](16_embeddings_and_representation_learning.ipynb)
</details>

**Q46. What is contrastive learning? Explain the InfoNCE loss and its temperature.**

<details><summary>Answer</summary>

An encoder is trained so that positive pairs (two augmentations of one image, an image and its caption, a query and a relevant passage) have similar embeddings and negatives dissimilar ones. InfoNCE is a softmax cross-entropy over cosine similarities divided by a temperature $\tau$: for an anchor, the positive must win among all candidates; in SimCLR the other $2N - 2$ views of the batch are the negatives. A low $\tau$ concentrates on the hardest negatives, a high one treats all alike. The learned representation is evaluated with a linear probe or k-nearest neighbours on frozen features.

Lesson: [16 · Embeddings and representation learning](16_embeddings_and_representation_learning.ipynb)
</details>

**Q47. How does CLIP work, and how does it classify images zero-shot?**

<details><summary>Answer</summary>

An image encoder and a text encoder are trained together on hundreds of millions of (image, caption) pairs with a symmetric contrastive loss over each batch's $N \times N$ similarity matrix: every image must pick its own caption and every caption its image. Both then embed into one shared space. To classify zero-shot, embed a prompt per class ("a photo of a {class}") and assign the image to the most similar prompt, with no classifier training; prompt wording and ensembles change the accuracy.

Lesson: [16 · Embeddings and representation learning](16_embeddings_and_representation_learning.ipynb)
</details>

**Q48. What is an autoencoder, and how does a linear autoencoder relate to PCA?**

<details><summary>Answer</summary>

An encoder compresses the input into a low-dimensional code and a decoder reconstructs the input from it; training minimises reconstruction error without labels. Uses include non-linear dimensionality reduction, denoising (train on corrupted inputs to output clean ones), anomaly detection by reconstruction error, and learned latent spaces. With linear layers and squared error, the optimum spans the same subspace as the top principal components, so a linear autoencoder can at best match PCA; non-linear layers let it follow curved data and do better at the same code size.

Lesson: [17 · Autoencoders and VAEs](17_autoencoders_and_vaes.ipynb)
</details>

**Q49. Explain the VAE: its loss, the KL term, and the reparameterisation trick.**

<details><summary>Answer</summary>

The encoder outputs a Gaussian $q(z \mid x) = \mathcal{N}(\mu, \sigma^2)$ instead of a point, the decoder reconstructs $x$ from a sample $z$, and the loss is the negative ELBO: reconstruction error plus $\text{KL}(q \,\|\, \mathcal{N}(0, I)) = \tfrac12\sum(\mu^2 + \sigma^2 - 1 - \log\sigma^2)$, which packs codes into the prior's region so that sampling $z \sim \mathcal{N}(0, I)$ generates data. Sampling is not differentiable, so $z$ is written as $\mu + \sigma\varepsilon$ with $\varepsilon \sim \mathcal{N}(0, I)$, which lets gradients reach $\mu$ and $\sigma$. VAE samples are smooth but blurry.

Lesson: [17 · Autoencoders and VAEs](17_autoencoders_and_vaes.ipynb)
</details>

**Q50. How is a GAN trained, and what is mode collapse?**

<details><summary>Answer</summary>

A generator maps noise to samples and a discriminator classifies real versus generated; they alternate gradient steps, the discriminator on binary cross-entropy, the generator on the non-saturating loss $-\log D(G(z))$. With an optimal discriminator the original objective equals $2\,\text{JS}(p_\text{data} \| p_g) - \log 4$. Mode collapse is when the generator produces only a few kinds of samples that fool the current discriminator, often hopping between modes as the discriminator adapts; gradient penalties (R1, WGAN-GP), spectral normalisation and balanced learning rates reduce it.

Lesson: [18 · GANs](18_gans.ipynb)
</details>

**Q51. Compare VAEs, GANs and diffusion models.**

<details><summary>Answer</summary>

VAEs: stable training, an encoder, a likelihood bound and smooth latent spaces, but blurry samples. GANs: sharp samples in one forward pass, but unstable adversarial training, mode collapse and no likelihood or encoder. Diffusion and flow-matching models learn to remove noise step by step with a simple regression loss: stable, excellent quality and coverage, easy text conditioning and good scaling, at the price of iterative sampling (much reduced by better samplers and distillation). As of November 2026 diffusion and flow models lead image, video and audio generation, usually in a VAE-style latent space, with adversarial losses used to sharpen autoencoders and distilled samplers.

Lesson: [18 · GANs](18_gans.ipynb)
</details>

---

## 9. Practical deep learning (lesson 19)

**Q52. Your network's loss does not decrease. How do you debug it?**

<details><summary>Answer</summary>

Simple to complex, one change at a time. Look at the data and labels; check that the initial loss is about $\ln K$ for $K$ classes; overfit one small batch with regularisation off (failure means a bug: softmax before cross-entropy, missing `step()` or `zero_grad()`, detached tensors, misaligned labels, broadcasting in a custom loss); log per-layer gradient norms to find dead or exploding layers; then sweep the learning rate and compare with a simple baseline.

Lesson: [19 · Practical deep learning](19_practical_deep_learning.ipynb)
</details>

**Q53. Explain mixed precision training and the difference between float16 and bfloat16.**

<details><summary>Answer</summary>

Most arithmetic (matrix multiplies, convolutions) runs in 16-bit floats for speed and memory bandwidth, while float32 master weights, the optimiser update and sensitive operations (reductions, softmax, losses) stay in float32; `torch.autocast` picks the precision per operation. float16 has 10 mantissa but only 5 exponent bits (maximum 65 504), so small gradients underflow and the loss must be scaled (`GradScaler`). bfloat16 keeps float32's 8 exponent bits with only 7 mantissa bits: less precise, same range, no scaling needed, and the default where hardware supports it.

Lesson: [19 · Practical deep learning](19_practical_deep_learning.ipynb)
</details>

**Q54. How much memory does training a model with $N$ parameters need, and how do you reduce it?**

<details><summary>Answer</summary>

With Adam in float32, about 16 bytes per parameter (weight, gradient and two moments, 4 bytes each), so 112 GB for a 7-billion-parameter model, plus activations that grow with batch size, sequence length and depth. Mixed precision with float32 master weights does not shrink the optimiser part, mainly activations and bandwidth. Reduce memory with smaller micro-batches and gradient accumulation, activation checkpointing, optimiser-state and parameter sharding across GPUs (ZeRO, FSDP), 8-bit optimisers, or parameter-efficient fine-tuning. Find speed bottlenecks separately, by profiling data loading, forward, backward and optimiser time.

Lesson: [19 · Practical deep learning](19_practical_deep_learning.ipynb)
</details>
