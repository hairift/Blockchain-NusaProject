# NusaChain (Blockchain-NusaProject)

> A high-performance, deterministic, educational blockchain engine built from scratch in **Rust**.

[![Rust](https://img.shields.io/badge/language-Rust_2021-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Build Status](https://img.shields.io/badge/build-passing-brightgreen.svg)]()

---

## Overview

**NusaChain** is an educational and modular blockchain implementation designed to demonstrate core distributed ledger concepts in clean, idiomatic Rust. It features a complete cryptographic foundation (SHA-256 and Ed25519 digital signatures), Proof-of-Work consensus with dynamic difficulty adjustment, an account-based state machine, an in-memory mempool, a local REST API node server powered by Axum/Tokio, and an interactive Web Block Explorer.

---

## Key Features

- **Robust Cryptographic Primitives**: SHA-256 block hashing and Ed25519 public-key cryptography for transaction signing and address verification.
- **Proof-of-Work Consensus**: Deterministic mining algorithm with configurable target difficulty and verification.
- **Account-Based State Ledger**: Account balances and transaction nonces to guarantee mass conservation and prevent replay attacks.
- **Asynchronous REST API Node**: High-throughput HTTP API powered by `axum` and `tokio` for querying blocks, balances, broadcasting transactions, and mining.
- **Interactive Web Explorer**: Modern web dashboard for inspecting block metadata, transaction details, and visualizing chain integrity.
- **Rigorous Clean Code Standards**: 100% deterministic serialization, comprehensive unit testing, adversarial test fixtures, and structured error handling without raw panics.

---

## Web Explorer Dashboard

![NusaChain Web Explorer](docs/WebApp.png)

---

## Architecture

```mermaid
graph LR
    subgraph Interfaces
        CLI[CLI Client]
        Web[Web Explorer]
    end

    subgraph Node Server
        API[Axum HTTP RPC]
        Mempool[Transaction Mempool]
    end

    subgraph Core Engine
        Consensus[Proof of Work Engine]
        State[Account State Machine]
        Chain[Blockchain Ledger]
        Crypto[SHA-256 & Ed25519]
    end

    CLI --> API
    Web --> API
    API --> Mempool
    API --> State
    API --> Chain
    Mempool --> Consensus
    Consensus --> Chain
    Chain --> Crypto
```

---

## Getting Started

### Prerequisites
- Rust & Cargo (version 1.75.0 or later)

### Installation & Execution

```bash
# Clone the repository
git clone https://github.com/your-repo/Blockchain-NusaProject.git
cd Blockchain-NusaProject

# Run the node server
cargo run

# Execute the test suite
cargo test

# Run the linter
cargo clippy -- -D warnings
```

---

## Project Structure

```
.
├── AGENT_SPEC.md              # Engineering specification & PRD
├── ARCHITECTURE.md            # Architectural Decision Records (ADRs)
├── SCHEMAS.md                 # Deterministic data serialization spec
├── STATE_MACHINE.md           # State transition & balance invariants
├── PROGRESS.md                # Real-time milestone tracker
├── DOKUMENTASI.md             # Complete documentation in Indonesian
├── README.md                  # Technical overview in English
├── src/
│   ├── main.rs                # Entrypoint & CLI runner
│   ├── blok.rs                # Block & Header data structures
│   ├── rantai.rs              # Blockchain ledger management
│   ├── konsensus.rs           # Proof-of-Work mining engine
│   ├── transaksi.rs           # Transaction & Coinbase structures
│   ├── status.rs              # Account ledger state machine
│   ├── dompet.rs              # Ed25519 keypair & signature verification
│   ├── api.rs                 # REST API node endpoints
│   ├── galat.rs               # Structured error types
│   └── kripto/
│       └── mod.rs             # SHA-256 hashing utilities
├── tests/
│   └── fixtures/
│       └── test_vectors.json  # Invariant test vectors
└── scripts/
    ├── verifikasi_konsensus.ps1
    └── simulasi_jaringan.ps1
```

---

## Documentation in Indonesian
For a detailed pedagogical guide written entirely in Bahasa Indonesia, please refer to [DOKUMENTASI.md](DOKUMENTASI.md).

---

## License
This project is licensed under the MIT License.
