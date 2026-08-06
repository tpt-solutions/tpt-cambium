// SPDX-License-Identifier: MIT OR Apache-2.0
//! RAG: embeddings + a local vector store over the Archive.
//!
//! The [`Embedder`] trait keeps the embedding backend swappable. The default
//! [`LocalEmbedder`] is a dependency-free offline bag-of-words model (good
//! enough to prove "a small model feels smart" on the single-node demo). For
//! production, implement [`Embedder`] over `candle` or a remote embedding
//! endpoint — the rest of the pipeline is unchanged.

use std::collections::HashMap;
use tpt_cambium_archive::Document;

pub trait Embedder {
    fn dim(&self) -> usize;
    fn embed(&self, text: &str) -> Vec<f32>;
}

/// Offline, deterministic bag-of-words embedder.
///
/// Hashes each token into `dim` buckets and stores a length-normalized count.
/// No model weights, no network — purely local.
pub struct LocalEmbedder {
    dim: usize,
}

impl LocalEmbedder {
    pub fn new(dim: usize) -> Self {
        LocalEmbedder { dim: dim.max(1) }
    }

    fn tokenize(text: &str) -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.len() >= 2)
            .map(|t| t.to_string())
            .collect()
    }
}

impl Embedder for LocalEmbedder {
    fn dim(&self) -> usize {
        self.dim
    }

    fn embed(&self, text: &str) -> Vec<f32> {
        let mut vec = vec![0.0f32; self.dim];
        let tokens = Self::tokenize(text);
        if tokens.is_empty() {
            return vec;
        }
        for tok in tokens {
            let h = hash_str(&tok);
            let idx = (h as usize) % self.dim;
            vec[idx] += 1.0;
        }
        normalize(&mut vec);
        vec
    }
}

/// A chunk retrieved from the vector store, with its similarity score.
#[derive(Clone, Debug)]
pub struct RetrievedChunk {
    pub doc_id: String,
    pub score: f32,
}

pub struct RagStore<E: Embedder> {
    embedder: E,
    index: Vec<(String, Vec<f32>)>,
}

impl<E: Embedder> RagStore<E> {
    pub fn new(embedder: E) -> Self {
        RagStore {
            embedder,
            index: Vec::new(),
        }
    }

    pub fn embedder(&self) -> &E {
        &self.embedder
    }

    /// Index a set of documents (title + body + tags are embedded together).
    pub fn index(&mut self, docs: &[Document]) {
        for doc in docs {
            let text = format!("{}\n{}\n{}", doc.title, doc.tags.join(" "), doc.body);
            let vec = self.embedder.embed(&text);
            self.index.push((doc.id.clone(), vec));
        }
    }

    /// Retrieve the `top_k` most similar documents to `query`.
    pub fn retrieve(&self, query: &str, top_k: usize) -> Vec<RetrievedChunk> {
        let q = self.embedder.embed(query);
        let mut scored: Vec<RetrievedChunk> = self
            .index
            .iter()
            .map(|(id, vec)| RetrievedChunk {
                doc_id: id.clone(),
                score: cosine(&q, vec),
            })
            .filter(|c| c.score > 0.0)
            .collect();
        scored.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        scored.truncate(top_k);
        scored
    }

    /// Format retrieved context for injection into a prompt.
    pub fn context_text(&self, docs: &[Document], query: &str, top_k: usize) -> String {
        let hits = self.retrieve(query, top_k);
        let by_id: HashMap<&str, &Document> = docs.iter().map(|d| (d.id.as_str(), d)).collect();
        let mut out = String::new();
        for hit in hits {
            if let Some(d) = by_id.get(hit.doc_id.as_str()) {
                out.push_str(&format!("# {}\n{}\n\n", d.title, d.body));
            }
        }
        out
    }
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

fn normalize(v: &mut [f32]) {
    let n: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        for x in v.iter_mut() {
            *x /= n;
        }
    }
}

fn hash_str(s: &str) -> u64 {
    // FNV-1a 64-bit
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Build a RAG-augmented prompt: retrieved context followed by the question.
pub fn build_rag_prompt(context: &str, question: &str) -> String {
    if context.trim().is_empty() {
        question.to_string()
    } else {
        format!(
            "Use the following knowledge from the local Archive to answer.\n\n{context}\n\nQuestion: {question}"
        )
    }
}
