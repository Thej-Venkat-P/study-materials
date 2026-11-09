# 06 · Deep learning

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

Neural networks from scratch (your own small autograd engine) so backprop is no mystery, then training dynamics, PyTorch, CNNs, RNN/LSTM, attention and a tiny transformer, representation learning, VAEs and GANs. Everything runs on a CPU.

**Prerequisites:** [ML foundations](../05-machine-learning/README.md); linear algebra and derivatives from [math](../03-math/README.md).
**Format:** Jupyter notebooks (PyTorch CPU).

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 01 | Neurons and perceptrons | Core | notebook | perceptron; linear separability; the XOR problem (visual); from perceptron to MLP | planned |
| 02 | Activation functions | Core | notebook | sigmoid/tanh/ReLU/LeakyReLU/GELU/SiLU/softmax with derivatives (plots); why non-linearity matters; dead ReLUs | planned |
| 03 | Loss functions | Core | notebook | MSE/MAE/Huber; binary and categorical cross-entropy with softmax; loss surfaces | planned |
| 04 | Backpropagation from scratch | Core | notebook | computational graphs; the chain rule; a ~100-line micrograd-style autograd; gradient checking; training an MLP on 2-D data (decision-boundary plot) | planned |
| 05 | Optimizers | Core | notebook | SGD, momentum, Nesterov, AdaGrad, RMSProp, Adam, AdamW (trajectories on contours); Muon (dated note) | planned |
| 06 | Training dynamics | Core | notebook | LR schedules (warmup, cosine); batch size; Xavier/He initialisation (activation-histogram plots); vanishing/exploding gradients; clipping | planned |
| 07 | Regularization and normalization | Core | notebook | weight decay; dropout; early stopping; augmentation; BatchNorm vs LayerNorm vs RMSNorm (which axes are normalised — visual) | planned |
| 08 | PyTorch tensors and autograd | Core | notebook | tensors, dtypes, devices; broadcasting; `requires_grad`/`backward`; NumPy parity | planned |
| 09 | PyTorch training loop | Core | notebook | nn.Module; Dataset/DataLoader; the canonical loop; eval mode; checkpoints; reproducibility; training-curve plots | planned |
| 10 | Convolutions | Core | notebook | a kernel sliding over an image (visual); edge-detection demo; padding/stride; pooling; receptive fields; shape calculator | planned |
| 11 | CNN architectures and transfer learning | Core | notebook | LeNet → AlexNet → VGG → ResNet (skip-connection visual); MobileNet/EfficientNet briefly; fine-tuning recipe | planned |
| 12 | Recurrent neural networks | Core | notebook | the unrolled RNN (visual); BPTT; vanishing gradients through time | planned |
| 13 | LSTM and GRU | Core | notebook | gates (diagram); cell state; GRU; seq2seq encoder–decoder | planned |
| 14 | Attention mechanism | Core | notebook | the alignment problem; Bahdanau/Luong; scaled dot-product attention (heatmap); Q/K/V intuition | planned |
| 15 | Transformers from scratch | Core | notebook | self-attention; multi-head; positional encodings (plot); encoder/decoder blocks; masking; a tiny char-level transformer trained on CPU | planned |
| 16 | Embeddings and representation learning | Core | notebook | word2vec idea; embedding spaces (PCA plot); contrastive learning (SimCLR, CLIP idea); self-supervised learning overview | planned |
| 17 | Autoencoders and VAEs | Core | notebook | autoencoder latent space (plot); denoising AE; VAE and the reparameterisation trick; latent interpolation | planned |
| 18 | GANs | Stretch | notebook | the generator/discriminator game on a 2-D toy (visual); mode collapse; DCGAN/StyleGAN briefly; why diffusion won | planned |
| 19 | Practical deep learning | Core | notebook | debugging recipe (overfit one batch, check the initial loss); mixed precision; GPU/CUDA basics; experiment hygiene | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*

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
