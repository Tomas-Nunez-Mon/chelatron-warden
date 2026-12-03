use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("encryption failed")]
    EncryptionFailed,
    #[error("decryption failed")]
    DecryptionFailed,
    #[error("invalid base64 encoding")]
    InvalidEncoding,
    #[error("invalid nonce length")]
    InvalidNonce,
    #[error("password hashing failed")]
    PasswordHashFailed,
    #[error("key derivation failed")]
    KeyDerivationFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSecret {
    pub ciphertext_b64: String,
    pub nonce_b64: String,
}

pub fn generate_random_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    key
}

pub fn encrypt_password(plaintext: &str, key: &[u8; 32]) -> Result<EncryptedSecret, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::EncryptionFailed)?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|_| CryptoError::EncryptionFailed)?;

    Ok(EncryptedSecret {
        ciphertext_b64: BASE64.encode(ciphertext),
        nonce_b64: BASE64.encode(nonce_bytes),
    })
}

pub fn decrypt_password(secret: &EncryptedSecret, key: &[u8; 32]) -> Result<String, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| CryptoError::DecryptionFailed)?;
    let nonce_bytes = BASE64
        .decode(&secret.nonce_b64)
        .map_err(|_| CryptoError::InvalidEncoding)?;
    if nonce_bytes.len() != 12 {
        return Err(CryptoError::InvalidNonce);
    }

    let ciphertext = BASE64
        .decode(&secret.ciphertext_b64)
        .map_err(|_| CryptoError::InvalidEncoding)?;

    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
        .map_err(|_| CryptoError::DecryptionFailed)?;

    String::from_utf8(plaintext).map_err(|_| CryptoError::DecryptionFailed)
}

pub fn hash_login_password(password: &str) -> Result<String, CryptoError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| CryptoError::PasswordHashFailed)
}

pub fn verify_login_password(password: &str, hash: &str) -> Result<bool, CryptoError> {
    let parsed = PasswordHash::new(hash).map_err(|_| CryptoError::PasswordHashFailed)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

pub fn derive_key_from_master(master_password: &str, salt: &[u8]) -> Result<[u8; 32], CryptoError> {
    let mut output_key = [0u8; 32];
    Argon2::default()
        .hash_password_into(master_password.as_bytes(), salt, &mut output_key)
        .map_err(|_| CryptoError::KeyDerivationFailed)?;
    Ok(output_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_and_decrypt_roundtrip() {
        let key = generate_random_key();
        let original = "S3cur3!Passw0rd#2026";
        let encrypted = encrypt_password(original, &key).expect("encrypt should succeed");

        assert_ne!(encrypted.ciphertext_b64, original);
        let decrypted = decrypt_password(&encrypted, &key).expect("decrypt should succeed");
        assert_eq!(decrypted, original);
    }

    #[test]
    fn decrypt_with_wrong_key_fails() {
        let key1 = generate_random_key();
        let key2 = generate_random_key();
        let encrypted = encrypt_password("top-secret", &key1).unwrap();
        assert!(decrypt_password(&encrypted, &key2).is_err());
    }

    #[test]
    fn argon2_password_hash_and_verify() {
        let hash = hash_login_password("mi-password-maestra").unwrap();
        assert!(verify_login_password("mi-password-maestra", &hash).unwrap());
        assert!(!verify_login_password("otra-password", &hash).unwrap());
    }

    #[test]
    fn derive_key_is_deterministic_for_same_salt() {
        let salt = b"chelatron-salt-16";
        let k1 = derive_key_from_master("master-pass", salt).unwrap();
        let k2 = derive_key_from_master("master-pass", salt).unwrap();
        assert_eq!(k1, k2);
    }
}
