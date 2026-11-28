# Toukenizer 🦀🔤

A from-scratch **Byte-Pair Encoding (BPE)** tokenizer built in Rust.

This project was built as an educational deep-dive into:
1. **Rust systems programming**: memory ownership, zero-copy slices, thread-safe asynchronous concurrency (`Arc<RwLock<T>>`), and serde serialization.
2. **Byte-level tokenization**: how modern Large Language Models (like GPT and LLaMA) break text down into tokens without ever encountering an Out-Of-Vocabulary (OOV) error.

---

## 💡 How It Works

Toukenizer implements **byte-level BPE**:

1. **Base Vocabulary ($0 \dots 255$)**:
   Instead of splitting words or characters, the vocabulary is initialized with all 256 possible byte values (`u8`). This guarantees that *any* text, emoji, or arbitrary byte sequence can be represented.

2. **Training (Learning Merges by Frequency)**:
   - Scans the corpus byte sequence.
   - Counts the frequency of all adjacent token pairs `(A, B)`.
   - Selects the most frequent pair, creates a new token ID (`256`, `257`, etc.), and records an ordered `MergeRule`.
   - Rewrites occurrences of that pair in the sequence and repeats until reaching the target vocabulary size.

3. **Encoding (Applying Merges by Rank)**:
   - Converts the incoming text into raw byte IDs.
   - Applies the learned `MergeRule`s in priority order, merging adjacent pairs into higher-level tokens.

4. **Decoding (ID $\rightarrow$ Bytes $\rightarrow$ String)**:
   - Looks up each token ID in the vocabulary table.
   - Concatenates the underlying bytes and reconstructs the UTF-8 string.

---

## 📂 Project Structure

```text
src/
├── core/            # Core data models: Vocabulary, MergeRule, Tokenizer
├── training/        # BPE training loop, pair counting, frequency ranking
├── encoding/        # BPE encoder (applies merge rules in priority order)
├── decoding/        # BPE decoder (maps IDs to byte sequences and UTF-8 text)
├── artifact/        # Serialization / deserialization to JSON
├── api/             # Axum HTTP REST server & route handlers
├── cli/             # CLI argument parser & command dispatcher
└── main.rs          # Entry point
```

---

## 🚀 Getting Started

### Prerequisites
- [Rust](https://www.rust-lang.org/) (2024 edition or newer)

### Build
```bash
cargo build --release
```

---

## 🛠️ Usage

Toukenizer provides both a **CLI** and an **HTTP API server**.

### 1. Train a Tokenizer (CLI)
You can let Toukenizer automatically infer the optimal vocabulary size based on the corpus size, or pass an explicit number:

```bash
# Auto-inferred target vocab size (recommended):
cargo run --release -- train <input_file> <output_artifact>

# Or with an explicit vocab size:
cargo run --release -- train <input_file> <target_vocab_size> <output_artifact>
```

**Examples:**
```bash
# Auto mode:
cargo run --release -- train data/operating.txt artifacts/tokenizer.json

# Explicit vocab size:
cargo run --release -- train data/operating.txt 1500 artifacts/tokenizer.json
```

This trains the tokenizer and exports the learned vocabulary and merge rules as a JSON artifact into `artifacts/tokenizer.json`.

---

### 2. Encode & Decode via CLI

Quickly encode text into IDs:
```bash
cargo run -- encode artifacts/tokenizer.json "the cat sat"
# Output: [264, 32, 99, 97, 116, 32, 115, 97, 116]
```

Decode IDs back into text:
```bash
cargo run -- decode artifacts/tokenizer.json "264,32,99,97,116,32,115,97,116"
# Output: the cat sat
```

---

### 3. Run the HTTP API Server

Start the REST API server loaded with your trained artifact:

```bash
cargo run -- serve 127.0.0.1:3000 artifacts/tokenizer.json
```

---

## 📡 API Endpoints

Once the server is running on `http://127.0.0.1:3000`:

### `GET /health`
Health check endpoint.
```bash
curl http://127.0.0.1:3000/health
# Response: ok
```

### `POST /encode`
Encode raw text into token IDs.
```bash
curl -X POST http://127.0.0.1:3000/encode \
  -H "Content-Type: application/json" \
  -d '{"text": "the cat"}'
```
**Response:**
```json
{
  "ids": [264, 32, 99, 97, 116]
}
```

### `POST /decode`
Decode a list of token IDs back into the original string.
```bash
curl -X POST http://127.0.0.1:3000/decode \
  -H "Content-Type: application/json" \
  -d '{"ids": [264, 32, 99, 97, 116]}'
```
**Response:**
```json
{
  "text": "the cat"
}
```

### `POST /train`
Dynamically retrain the in-memory tokenizer over HTTP.
```bash
curl -X POST http://127.0.0.1:3000/train \
  -H "Content-Type: application/json" \
  -d '{"text": "new training data here", "vocab_size": 280}'
```
**Response:**
```json
{
  "vocab_size": 280
}
```

---

## 🧠 Key Learnings

- **Frequency vs. Rank**: During *training*, pair frequencies in the corpus decide which merge rule to learn next. During *encoding*, the input text's frequencies are irrelevant—merges are applied strictly by their learned priority (*rank*).
- **Byte Level vs. Character Level**: Operating on raw bytes eliminates out-of-vocabulary (`<UNK>`) tokens while naturally supporting arbitrary Unicode / UTF-8.
- **Thread-safe State in Axum**: Managing shared, mutable application state across async request workers with `Arc<tokio::sync::RwLock<Tokenizer>>`.
