// SPDX-License-Identifier: MIT OR Apache-2.0
//! Content-addressed storage layout for the Archive.
//!
//! Blobs (document bodies) are stored by SHA-256 in the underlying
//! [`LocalStore`]; document metadata is kept in the key/value overlay under
//! `doc:<id>`. All heavy assets stay out of git (see `docs/MODEL_FETCH.md`).

use crate::knowledge::{seed, Document};
use serde::Serialize;
use std::path::Path;
use tpt_cambium_core::error::Result;
use tpt_cambium_core::store::{ContentHash, LocalStore};

pub struct Archive {
    store: LocalStore,
}

impl Archive {
    /// Open (or initialize) an archive rooted at `root`. On first use the seed
    /// knowledge base is indexed automatically.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let store = LocalStore::open(root)?;
        let archive = Archive { store };
        if archive.store.kv_get("seed:done").is_none() {
            for doc in seed() {
                archive.put(&doc)?;
            }
            archive.store.kv_put("seed:done", b"1");
        }
        Ok(archive)
    }

    /// In-memory archive pre-seeded with the knowledge base (useful for tests
    /// and for the single-node demo).
    pub fn memory() -> Result<Self> {
        let store = LocalStore::memory();
        let archive = Archive { store };
        for doc in seed() {
            archive.put(&doc)?;
        }
        Ok(archive)
    }

    /// Index a document: store its body by content hash and its metadata by id.
    pub fn put(&self, doc: &Document) -> Result<ContentHash> {
        let hash = self.store.put_blob(doc.body.as_bytes());
        let meta = DocMeta {
            id: doc.id.clone(),
            title: doc.title.clone(),
            hash,
            tags: doc.tags.clone(),
        };
        let json = serde_json::to_vec(&meta)?;
        self.store.kv_put(&format!("doc:{}", doc.id), &json);
        self.track(&doc.id);
        Ok(hash)
    }

    /// Fetch a document by its stable id.
    pub fn get(&self, id: &str) -> Result<Option<Document>> {
        let Some(meta_json) = self.store.kv_get(&format!("doc:{id}")) else {
            return Ok(None);
        };
        let meta: DocMeta = serde_json::from_slice(&meta_json)?;
        let Some(body) = self.store.get_blob(&meta.hash) else {
            return Ok(None);
        };
        Ok(Some(Document {
            id: meta.id,
            title: meta.title,
            body: String::from_utf8_lossy(&body).into_owned(),
            tags: meta.tags,
        }))
    }

    /// List all indexed documents (metadata only; bodies fetched on demand).
    pub fn list(&self) -> Vec<Document> {
        // Reconstruct from stored blobs is expensive; for the seed-scale archive
        // we iterate known ids by reading metadata keys lazily via get().
        // Simpler: keep an index key.
        let index = self.store.kv_get("doc:index");
        let ids: Vec<String> = match index {
            Some(b) => serde_json::from_slice(&b).unwrap_or_default(),
            None => Vec::new(),
        };
        ids.iter()
            .filter_map(|id| self.get(id).ok().flatten())
            .collect()
    }

    /// Naive substring search across title, body, and tags.
    pub fn search(&self, query: &str) -> Vec<Document> {
        let q = query.to_lowercase();
        self.list()
            .into_iter()
            .filter(|d| {
                d.title.to_lowercase().contains(&q)
                    || d.body.to_lowercase().contains(&q)
                    || d.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    }
}

impl Archive {
    fn track(&self, id: &str) {
        let mut ids: Vec<String> = self
            .store
            .kv_get("doc:index")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if !ids.contains(&id.to_string()) {
            ids.push(id.to_string());
            let _ = serde_json::to_vec(&ids).map(|v| self.store.kv_put("doc:index", &v));
        }
    }
}

#[derive(Serialize, serde::Deserialize)]
struct DocMeta {
    id: String,
    title: String,
    hash: ContentHash,
    tags: Vec<String>,
}
