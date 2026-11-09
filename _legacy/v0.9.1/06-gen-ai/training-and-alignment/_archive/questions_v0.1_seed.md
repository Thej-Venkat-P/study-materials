<!-- kb_id: genai-train-interview | version: 1.0 | status: active | added: 2026-07-19 -->
# Interview Questions — Training & Alignment
Levels: **Basic** · **Intermediate** · **Advanced** · **Stretch**

### Q1. Pretrain vs SFT vs RLHF/DPO?
**Level:** Intermediate  
**Tags:** stack  
**Answer:** Pretrain: next-token on huge corpora. SFT: imitate instruction demos. Preference methods align to human/AI preferences (RLHF uses RL; DPO optimizes preferences more directly).

**Self-check:** What fails if you only SFT?

### Q2. Explain LoRA.
**Level:** Intermediate  
**Tags:** lora  
**Answer:** Freeze base weights; train low-rank adapter matrices — cheaper fine-tunes, modular. QLoRA: quantized base + LoRA.

**Self-check:** When full FT instead?

### Q3. PEFT families?
**Level:** Advanced  
**Tags:** peft  
**Answer:** LoRA/adapters/prefix-tuning etc. Choose by VRAM, quality, multi-task serving (swap adapters).

**Self-check:** Multi-tenant adapter serving idea?

<!-- superseded -->
