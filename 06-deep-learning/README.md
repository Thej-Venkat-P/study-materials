# 06 · Deep learning

> **Status: complete (2026-11-28).** All 19 lessons and the interview bank (54 questions) are written, executed and checked; every lesson follows the [lesson format](../README.md#how-lessons-work) and links to the next one. Everything runs on a CPU in under a minute per notebook, with offline data (scikit-learn's digits, synthetic sets and Python's bundled help text); torchvision is not needed — its pretrained-model recipe is shown as code that is not run.

Neural networks from scratch (your own small autograd engine) so backprop is no mystery, then training dynamics, PyTorch, CNNs, RNN/LSTM, attention and a tiny transformer, representation learning, VAEs and GANs. Everything runs on a CPU.

**Prerequisites:** [ML foundations](../05-machine-learning/README.md); linear algebra and derivatives from [math](../03-math/README.md).
**Format:** Jupyter notebooks (PyTorch CPU).

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | [Neurons and perceptrons](01_neurons_and_perceptrons.ipynb) | Core | notebook | perceptron; linear separability; the XOR problem (visual); from perceptron to MLP | ready |
| 02 | [Activation functions](02_activation_functions.ipynb) | Core | notebook | sigmoid/tanh/ReLU/LeakyReLU/GELU/SiLU/softmax with derivatives (plots); why non-linearity matters; dead ReLUs | ready |
| 03 | [Loss functions](03_loss_functions.ipynb) | Core | notebook | MSE/MAE/Huber; binary and categorical cross-entropy with softmax; loss surfaces | ready |
| 04 | [Backpropagation from scratch](04_backpropagation_from_scratch.ipynb) | Core | notebook | computational graphs; the chain rule; a ~100-line micrograd-style autograd; gradient checking; training an MLP on 2-D data (decision-boundary plot) | ready |
| 05 | [Optimizers](05_optimizers.ipynb) | Core | notebook | SGD, momentum, Nesterov, AdaGrad, RMSProp, Adam, AdamW (trajectories on contours); Muon (dated note) | ready |
| 06 | [Training dynamics](06_training_dynamics.ipynb) | Core | notebook | LR schedules (warmup, cosine); batch size; Xavier/He initialisation (activation-histogram plots); vanishing/exploding gradients; clipping | ready |
| 07 | [Regularization and normalization](07_regularization_and_normalization.ipynb) | Core | notebook | weight decay; dropout; early stopping; augmentation; BatchNorm vs LayerNorm vs RMSNorm (which axes are normalised — visual) | ready |
| 08 | [PyTorch tensors and autograd](08_pytorch_tensors_and_autograd.ipynb) | Core | notebook | tensors, dtypes, devices; broadcasting; `requires_grad`/`backward`; NumPy parity | ready |
| 09 | [PyTorch training loop](09_pytorch_training_loop.ipynb) | Core | notebook | nn.Module; Dataset/DataLoader; the canonical loop; eval mode; checkpoints; reproducibility; training-curve plots | ready |
| 10 | [Convolutions](10_convolutions.ipynb) | Core | notebook | a kernel sliding over an image (visual); edge-detection demo; padding/stride; pooling; receptive fields; shape calculator | ready |
| 11 | [CNN architectures and transfer learning](11_cnn_architectures_and_transfer_learning.ipynb) | Core | notebook | LeNet → AlexNet → VGG → ResNet (skip-connection visual); MobileNet/EfficientNet briefly; fine-tuning recipe | ready |
| 12 | [Recurrent neural networks](12_recurrent_neural_networks.ipynb) | Core | notebook | the unrolled RNN (visual); BPTT; vanishing gradients through time | ready |
| 13 | [LSTM and GRU](13_lstm_and_gru.ipynb) | Core | notebook | gates (diagram); cell state; GRU; seq2seq encoder–decoder | ready |
| 14 | [Attention mechanism](14_attention_mechanism.ipynb) | Core | notebook | the alignment problem; Bahdanau/Luong; scaled dot-product attention (heatmap); Q/K/V intuition | ready |
| 15 | [Transformers from scratch](15_transformers_from_scratch.ipynb) | Core | notebook | self-attention; multi-head; positional encodings (plot); encoder/decoder blocks; masking; a tiny char-level transformer trained on CPU | ready |
| 16 | [Embeddings and representation learning](16_embeddings_and_representation_learning.ipynb) | Core | notebook | word2vec idea; embedding spaces (PCA plot); contrastive learning (SimCLR, CLIP idea); self-supervised learning overview | ready |
| 17 | [Autoencoders and VAEs](17_autoencoders_and_vaes.ipynb) | Core | notebook | autoencoder latent space (plot); denoising AE; VAE and the reparameterisation trick; latent interpolation | ready |
| 18 | [GANs](18_gans.ipynb) | Stretch | notebook | the generator/discriminator game on a 2-D toy (visual); mode collapse; DCGAN/StyleGAN briefly; why diffusion won | ready |
| 19 | [Practical deep learning](19_practical_deep_learning.ipynb) | Core | notebook | debugging recipe (overfit one batch, check the initial loss); mixed precision; GPU/CUDA basics; experiment hygiene | ready |

## Track files

- [`interview.md`](interview.md) — 54 interview questions in 9 groups (foundations → optimisation and training dynamics → regularisation and normalisation → PyTorch → CNNs → sequence models → attention and transformers → representation learning and generative models → practical deep learning), with collapsible answers, each linked to the lesson that teaches it

## Sources and further study

Links are checked online before the track is marked complete.

- [Karpathy — Neural Networks: Zero to Hero](https://karpathy.ai/zero-to-hero.html)
- [Dive into Deep Learning](https://d2l.ai/)
- [Understanding Deep Learning (Prince)](https://udlbook.github.io/udlbook/)
- [fast.ai course](https://course.fast.ai/)
- [CS231n notes](https://cs231n.github.io/)
- [Deep Learning book](https://www.deeplearningbook.org/)
- [Neural Networks and Deep Learning (Nielsen)](http://neuralnetworksanddeeplearning.com/)
- [PyTorch tutorials](https://pytorch.org/tutorials/)
- [Distill](https://distill.pub/)
- [Karpathy — A Recipe for Training NNs](https://karpathy.github.io/2019/04/25/recipe/)
