// SPDX-License-Identifier: MIT OR Apache-2.0
//! Node identity: Ed25519 keypair generation, signing/verification, and a
//! content-derived node ID. This is the Phase 1 minimal identity module;
//! multi-device identity and peer trust are hardened in Phase 2.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const NODE_ID_LEN: usize = 32;

/// A stable, content-derived identifier for a node (SHA-256 of the public key).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId([u8; NODE_ID_LEN]);

impl NodeId {
    pub fn from_bytes(b: [u8; NODE_ID_LEN]) -> Self {
        NodeId(b)
    }

    pub fn as_bytes(&self) -> &[u8; NODE_ID_LEN] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }
}

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "node:{}", self.to_hex())
    }
}

impl std::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NodeId({})", self.to_hex())
    }
}

/// An Ed25519 keypair bound to a [`NodeId`].
#[derive(Clone)]
pub struct KeyPair {
    signing: SigningKey,
    verifying: VerifyingKey,
    node_id: NodeId,
}

impl KeyPair {
    /// Generate a fresh keypair using the OS CSPRNG.
    pub fn generate() -> Self {
        let signing = SigningKey::generate(&mut OsRng);
        let verifying = signing.verifying_key();
        let node_id = derive_node_id(&verifying);
        KeyPair {
            signing,
            verifying,
            node_id,
        }
    }

    /// Reconstruct a keypair from its 32-byte seed (for persistence).
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        let node_id = derive_node_id(&verifying);
        KeyPair {
            signing,
            verifying,
            node_id,
        }
    }

    pub fn seed(&self) -> [u8; 32] {
        self.signing.to_bytes()
    }

    pub fn node_id(&self) -> NodeId {
        self.node_id
    }

    pub fn public_hex(&self) -> String {
        hex::encode(self.verifying.to_bytes())
    }

    /// Sign an arbitrary message.
    pub fn sign(&self, msg: &[u8]) -> Signature {
        self.signing.sign(msg)
    }

    /// Verify a signature against this node's public key.
    pub fn verify(&self, msg: &[u8], sig: &Signature) -> bool {
        self.verifying.verify(msg, sig).is_ok()
    }

    pub fn verifying_key(&self) -> &VerifyingKey {
        &self.verifying
    }
}

fn derive_node_id(verifying: &VerifyingKey) -> NodeId {
    let mut hasher = Sha256::new();
    hasher.update(verifying.to_bytes());
    let digest = hasher.finalize();
    let mut id = [0u8; NODE_ID_LEN];
    id.copy_from_slice(&digest[..NODE_ID_LEN]);
    NodeId(id)
}

/// Verify a detached signature given the signer's public key bytes and node id.
pub fn verify_detached(pub_key: &[u8; 32], node_id: &NodeId, msg: &[u8], sig: &[u8; 64]) -> bool {
    let Ok(verifying) = VerifyingKey::from_bytes(pub_key) else {
        return false;
    };
    if derive_node_id(&verifying) != *node_id {
        return false;
    }
    let Ok(signature) = Signature::from_slice(sig) else {
        return false;
    };
    verifying.verify(msg, &signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypair_roundtrip() {
        let kp = KeyPair::generate();
        let msg = b"hello wilds";
        let sig = kp.sign(msg);
        assert!(kp.verify(msg, &sig));
        assert!(!kp.verify(b"tampered", &sig));

        let seed = kp.seed();
        let restored = KeyPair::from_seed(seed);
        assert_eq!(kp.node_id(), restored.node_id());
        assert!(restored.verify(msg, &sig));
    }

    #[test]
    fn node_id_is_deterministic_from_key() {
        let kp = KeyPair::generate();
        let pub_bytes = {
            let mut b = [0u8; 32];
            b.copy_from_slice(&hex::decode(kp.public_hex()).unwrap());
            b
        };
        assert!(verify_detached(
            &pub_bytes,
            &kp.node_id(),
            b"x",
            &kp.sign(b"x").to_bytes()
        ));
    }
}
