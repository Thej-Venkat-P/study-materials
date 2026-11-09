<!-- kb_id: dl-cnn-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — CNNs

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for CNNs.

### Q1. Why convolutions for images?
**Level:** Basic  
**Tags:** cnn

**Terms to know:**
- **Convolution:** Sliding filter computing local weighted sums.
- **Weight sharing:** Same filter reused across positions.

**Answer:**
Nearby pixels matter together; reusing filters detects the same pattern anywhere and uses fewer weights than dense layers on all pixels.

**Example:**
3x3 edge detector

**Self-check:** What is a receptive field?

### Q2. What do pooling layers do?
**Level:** Basic  
**Tags:** pool

**Terms to know:**
- **Pooling:** Downsampling feature maps (max/avg).

**Answer:**
Reduce spatial size and add some invariance; modern nets sometimes replace with strides.

**Example:**
2x2 max pool

**Self-check:** Downside of too much pooling?

### Q3. Padding and stride?
**Level:** Intermediate  
**Tags:** geom

**Terms to know:**
- **Padding:** Extra border pixels.
- **Stride:** Step size of the filter.

**Answer:**
Padding controls output size; stride >1 downsamples.

**Example:**
same padding keeps H,W roughly

**Self-check:** Compute output size intuition.

### Q4. Transfer learning?
**Level:** Intermediate  
**Tags:** transfer

**Terms to know:**
- **Pretrained model:** Network trained on a large dataset like ImageNet.

**Answer:**
Reuse early visual features; fine-tune later layers on your labels—critical with little data.

**Example:**
freeze backbone train head

**Self-check:** When train from scratch?

### Q5. Early vs late layers?
**Level:** Intermediate  
**Tags:** features

**Terms to know:**
- **Feature hierarchy:** Simple to complex features by depth.

**Answer:**
Early: edges/textures; late: object parts/concepts.

**Example:**
visualize filters

**Self-check:** Why freeze early layers first?

### Q6. CNN vs Transformer for vision?
**Level:** Advanced  
**Tags:** vit

**Terms to know:**
- **ViT:** Vision Transformer.

**Answer:**
CNNs inductive bias for locality; ViTs need more data/compute but scale well—know both exist.

**Example:**
ResNet vs ViT

**Self-check:** When CNN still great?

### Q7. Data augmentation why?
**Level:** Basic  
**Tags:** aug

**Terms to know:**
- **Augmentation:** Synthetic variants of training images.

**Answer:**
Improves generalization by teaching invariances (flip/crop/color).

**Example:**
random crop

**Self-check:** Can aug cause leakage?

### Q8. 1x1 convolution?
**Level:** Advanced  
**Tags:** 1x1

**Terms to know:**
- **1x1 conv:** Convolution with 1x1 kernels across channels.

**Answer:**
Mixes channels / changes channel depth cheaply.

**Example:**
bottleneck blocks

**Self-check:** Not a spatial filter—what does it mix?

### Q9. BatchNorm in CNNs?
**Level:** Intermediate  
**Tags:** bn

**Terms to know:**
- **BatchNorm:** Normalize activations using batch statistics.

**Answer:**
Stabilizes training; remember train vs eval modes.

**Example:**
model.eval()

**Self-check:** What differs at eval?

### Q10. Class imbalance in detection?
**Level:** Advanced  
**Tags:** tasks

**Terms to know:**
- **Object detection:** Find and classify objects with boxes.

**Answer:**
Many background windows; need specialized losses/sampling—not plain accuracy.

**Example:**
focal loss idea

**Self-check:** Why accuracy fails?

