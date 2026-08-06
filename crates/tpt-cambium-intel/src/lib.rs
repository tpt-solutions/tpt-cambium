// SPDX-License-Identifier: MIT OR Apache-2.0
//! Intelligence layer for TPT Cambium.
//!
//! - [`oracle`]: ORACLE — a client to any OpenAI-compatible local inference
//!   server (mistral.rs / Ollama / llama.cpp llama-server), with RAG over the
//!   Archive.
//! - [`rag`]: a local vector store + an embedder trait. The default embedder is
//!   a dependency-free offline bag-of-words model so the single-node demo works
//!   with no model weights; swap in a `candle`/remote embedder behind the
//!   [`rag::Embedder`] trait for production.
//! - [`eyes`]: EYES — local vision pipeline stub (wired to real consumers in
//!   Phase 4, e.g. clinic diagnostics / patch inspection).

pub mod eyes;
pub mod oracle;
pub mod rag;

pub use eyes::{Eyes, StubVision, VisionReport};
pub use oracle::{Message, Oracle, OracleConfig};
pub use rag::{Embedder, LocalEmbedder, RagStore, RetrievedChunk};
