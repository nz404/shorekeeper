use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("Master key hex tidak valid (wajib 64 karakter hex untuk 32 bytes): {0}")]
    InvalidKey(String),

    #[error("Format ciphertext v1 tidak valid")]
    InvalidCiphertextFormat,

    #[error("Gagal melakukan enkripsi: {0}")]
    EncryptionFailed(String),

    #[error("Gagal melakukan dekripsi: {0}")]
    DecryptionFailed(String),
}

pub fn encrypt_secret(plaintext: &str, master_key_hex: &str) -> Result<String, CryptoError> {
    let key_bytes =
        hex::decode(master_key_hex.trim()).map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
    if key_bytes.len() != 32 {
        return Err(CryptoError::InvalidKey(format!(
            "Panjang key adalah {} bytes, wajib 32 bytes",
            key_bytes.len()
        )));
    }

    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| CryptoError::EncryptionFailed(e.to_string()))?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| CryptoError::EncryptionFailed(e.to_string()))?;

    Ok(format!(
        "v1:{}:{}",
        hex::encode(nonce_bytes),
        hex::encode(ciphertext)
    ))
}

pub fn decrypt_secret(
    stored_value: &str,
    master_key_hex: &Option<String>,
) -> Result<String, CryptoError> {
    if !stored_value.starts_with("v1:") {
        // Data lama masih plaintext, kembalikan apa adanya (graceful migration)
        return Ok(stored_value.to_string());
    }

    let key_hex = master_key_hex.as_deref().ok_or_else(|| {
        CryptoError::InvalidKey("SK_MASTER_KEY tidak diset di environment".to_string())
    })?;

    let key_bytes =
        hex::decode(key_hex.trim()).map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
    if key_bytes.len() != 32 {
        return Err(CryptoError::InvalidKey(
            "SK_MASTER_KEY harus 32 bytes hex".to_string(),
        ));
    }

    let parts: Vec<&str> = stored_value.split(':').collect();
    if parts.len() != 3 {
        return Err(CryptoError::InvalidCiphertextFormat);
    }

    let nonce_bytes = hex::decode(parts[1]).map_err(|_| CryptoError::InvalidCiphertextFormat)?;
    let ciphertext_bytes =
        hex::decode(parts[2]).map_err(|_| CryptoError::InvalidCiphertextFormat)?;

    if nonce_bytes.len() != 12 {
        return Err(CryptoError::InvalidCiphertextFormat);
    }

    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| CryptoError::DecryptionFailed(e.to_string()))?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let decrypted_bytes = cipher
        .decrypt(nonce, ciphertext_bytes.as_slice())
        .map_err(|e| CryptoError::DecryptionFailed(e.to_string()))?;

    String::from_utf8(decrypted_bytes).map_err(|e| CryptoError::DecryptionFailed(e.to_string()))
}
