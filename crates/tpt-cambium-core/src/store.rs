// SPDX-License-Identifier: MIT OR Apache-2.0
//! Minimal local-first store (pre-CRDT).
//!
//! Provides a content-addressed blob store (SHA-256) and a small key/value
//! overlay. This is intentionally simple: Phase 2 replaces the KV layer with
//! CRDT-based SYNC while keeping the content-addressed blob foundation.

use crate::error::{Error, Result};
use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A SHA-256 content hash, used to address blobs immutably.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentHash([u8; 32]);

impl ContentHash {
    pub fn from_bytes(b: [u8; 32]) -> Self {
        ContentHash(b)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    pub fn from_hex(s: &str) -> Result<Self> {
        let bytes = hex::decode(s).map_err(|e| Error::Encoding(e.to_string()))?;
        if bytes.len() != 32 {
            return Err(Error::Encoding("expected 32-byte hash".into()));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Ok(ContentHash(arr))
    }
}

impl std::fmt::Display for ContentHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

impl std::fmt::Debug for ContentHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ContentHash({})", self.to_hex())
    }
}

impl Serialize for ContentHash {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for ContentHash {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        ContentHash::from_hex(&text).map_err(DeError::custom)
    }
}

/// A content-addressed, optionally file-backed local store.
pub struct LocalStore {
    root: Option<PathBuf>,
    kv: Mutex<HashMap<String, Vec<u8>>>,
    blobs: Mutex<HashMap<ContentHash, Vec<u8>>>,
}

impl LocalStore {
    fn new(root: Option<PathBuf>) -> Self {
        LocalStore {
            root,
            kv: Mutex::new(HashMap::new()),
            blobs: Mutex::new(HashMap::new()),
        }
    }

    /// In-memory store (no persistence).
    pub fn memory() -> Self {
        LocalStore::new(None)
    }

    /// File-backed store rooted at `root` (created if missing).
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root).map_err(Error::Io)?;
        std::fs::create_dir_all(root.join("blobs")).map_err(Error::Io)?;
        Ok(LocalStore::new(Some(root)))
    }

    fn blob_path(&self, hash: &ContentHash) -> Option<PathBuf> {
        self.root
            .as_ref()
            .map(|r| r.join("blobs").join(hash.to_hex()))
    }

    /// Store a blob, returning its content hash.
    pub fn put_blob(&self, data: &[u8]) -> ContentHash {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let digest = hasher.finalize();
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&digest);
        let hash = ContentHash(arr);
        self.blobs.lock().unwrap().insert(hash, data.to_vec());
        if let Some(path) = self.blob_path(&hash) {
            if !path.exists() {
                std::fs::write(&path, data).ok();
            }
        }
        hash
    }

    /// Retrieve a blob by its content hash, if present.
    pub fn get_blob(&self, hash: &ContentHash) -> Option<Vec<u8>> {
        if let Some(b) = self.blobs.lock().unwrap().get(hash) {
            return Some(b.clone());
        }
        if let Some(path) = self.blob_path(hash) {
            if path.exists() {
                return std::fs::read(&path).ok();
            }
        }
        None
    }

    /// Put a key/value entry (overlay metadata, pre-CRDT).
    pub fn kv_put(&self, key: &str, value: &[u8]) {
        self.kv
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_vec());
    }

    /// Get a key/value entry.
    pub fn kv_get(&self, key: &str) -> Option<Vec<u8>> {
        self.kv.lock().unwrap().get(key).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_roundtrip_memory() {
        let s = LocalStore::memory();
        let h = s.put_blob(b"survive");
        assert_eq!(s.get_blob(&h).unwrap(), b"survive");
        assert!(s.get_blob(&ContentHash::from_bytes([9u8; 32])).is_none());
    }

    #[test]
    fn hash_hex_roundtrip() {
        let s = LocalStore::memory();
        let h = s.put_blob(b"x");
        let h2 = ContentHash::from_hex(&h.to_hex()).unwrap();
        assert_eq!(h, h2);
    }
}
