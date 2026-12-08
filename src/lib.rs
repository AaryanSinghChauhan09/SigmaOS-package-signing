#![forbid(unsafe_code)]
//! Package signing and verification for SigmaOS.
//!
//! Provides cryptographic signature generation and verification for package files.
//! Uses simple hash-based signatures for demo purposes (production should use
//! proper crypto like Ed25519). Dependency-free.

use std::collections::HashMap;
use std::fmt;

/// Errors for signing operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SigningError {
    EmptyData,
    InvalidSignature,
    UnknownKey(String),
    VerificationFailed,
}

impl fmt::Display for SigningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyData => write!(f, "data must not be empty"),
            Self::InvalidSignature => write!(f, "invalid signature format"),
            Self::UnknownKey(k) => write!(f, "unknown key: {k}"),
            Self::VerificationFailed => write!(f, "signature verification failed"),
        }
    }
}

impl std::error::Error for SigningError {}

/// Signature record.
#[derive(Debug, Clone, PartialEq)]
pub struct Signature {
    pub key_id: String,
    pub hash: String,
    pub signature: String,
}

/// Package signer and verifier.
#[derive(Debug, Clone, Default)]
pub struct PackageSigner {
    keys: HashMap<String, Vec<u8>>,
}

impl PackageSigner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_key(&mut self, key_id: impl Into<String>, key_material: Vec<u8>) {
        self.keys.insert(key_id.into(), key_material);
    }

    pub fn has_key(&self, key_id: &str) -> bool {
        self.keys.contains_key(key_id)
    }

    pub fn sign(&self, data: &[u8], key_id: &str) -> Result<Signature, SigningError> {
        if data.is_empty() {
            return Err(SigningError::EmptyData);
        }
        if !self.has_key(key_id) {
            return Err(SigningError::UnknownKey(key_id.to_string()));
        }

        let hash = self.compute_hash(data);
        let signature = self.compute_signature(&hash, key_id);

        Ok(Signature {
            key_id: key_id.to_string(),
            hash,
            signature,
        })
    }

    pub fn verify(&self, data: &[u8], sig: &Signature) -> Result<(), SigningError> {
        if data.is_empty() {
            return Err(SigningError::EmptyData);
        }
        if !self.has_key(&sig.key_id) {
            return Err(SigningError::UnknownKey(sig.key_id.clone()));
        }

        let expected_hash = self.compute_hash(data);
        if expected_hash != sig.hash {
            return Err(SigningError::VerificationFailed);
        }

        let expected_sig = self.compute_signature(&sig.hash, &sig.key_id);
        if expected_sig != sig.signature {
            return Err(SigningError::VerificationFailed);
        }

        Ok(())
    }

    fn compute_hash(&self, data: &[u8]) -> String {
        // Simple FNV-1a hash for demo
        let mut hash: u64 = 0xcbf29ce484222325;
        for &byte in data {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{:016x}", hash)
    }

    fn compute_signature(&self, hash: &str, key_id: &str) -> String {
        // Simple XOR-based signature for demo (NOT cryptographically secure)
        let key = self
            .keys
            .get(key_id)
            .map(|k| k.as_slice())
            .unwrap_or(b"default");
        let mut sig = String::new();
        for (i, ch) in hash.chars().enumerate() {
            let key_byte = key.get(i % key.len()).copied().unwrap_or(0);
            let xor = ch as u8 ^ key_byte;
            sig.push_str(&format!("{:02x}", xor));
        }
        sig
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_and_verify_aaa() {
        // Arrange
        let mut signer = PackageSigner::new();
        signer.add_key("key1", vec![1, 2, 3, 4]);
        let data = b"package data";

        // Act
        let sig = signer.sign(data, "key1").unwrap();
        let verify_result = signer.verify(data, &sig);

        // Assert
        assert!(verify_result.is_ok());
    }

    #[test]
    fn test_verify_tampered_data_fails_aaa() {
        // Arrange
        let mut signer = PackageSigner::new();
        signer.add_key("key1", vec![1, 2, 3, 4]);
        let data = b"package data";
        let sig = signer.sign(data, "key1").unwrap();

        // Act
        let tampered = b"tampered data";
        let verify_result = signer.verify(tampered, &sig);

        // Assert
        assert!(verify_result.is_err());
    }

    #[test]
    fn test_unknown_key_fails_aaa() {
        // Arrange
        let signer = PackageSigner::new();
        let data = b"package data";

        // Act
        let res = signer.sign(data, "unknown");

        // Assert
        assert!(res.is_err());
    }
}
