use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chacha20poly1305::{
    ChaCha20Poly1305, Nonce,
    aead::{Aead, KeyInit},
};
use eyre::{Result, eyre};
use rand::RngExt;
use sha2::{Digest, Sha256};

const NONCE_LEN: usize = 12;

/// Encrypts and authenticates a value with a key derived from `secret` and `purpose`.
pub fn seal(secret: &str, purpose: &str, plaintext: &str) -> Result<String> {
    let nonce: [u8; NONCE_LEN] = rand::rng().random();
    let mut sealed = nonce.to_vec();
    sealed.extend(
        cipher(secret, purpose)
            .encrypt(&Nonce::from(nonce), plaintext.as_bytes())
            .map_err(|_| eyre!("encryption failed"))?,
    );
    Ok(URL_SAFE_NO_PAD.encode(sealed))
}

/// Reverses [`seal`]; fails when the value was tampered with or sealed for another purpose.
pub fn open(secret: &str, purpose: &str, sealed: &str) -> Result<String> {
    let bytes = URL_SAFE_NO_PAD.decode(sealed)?;
    if bytes.len() <= NONCE_LEN {
        return Err(eyre!("sealed value too short"));
    }
    let (nonce, ciphertext) = bytes.split_at(NONCE_LEN);
    let nonce: [u8; NONCE_LEN] = nonce.try_into()?;
    let plaintext = cipher(secret, purpose)
        .decrypt(&Nonce::from(nonce), ciphertext)
        .map_err(|_| eyre!("decryption failed"))?;
    Ok(String::from_utf8(plaintext)?)
}

fn cipher(secret: &str, purpose: &str) -> ChaCha20Poly1305 {
    let key: [u8; 32] = Sha256::new()
        .chain_update(purpose)
        .chain_update(b":")
        .chain_update(secret)
        .finalize()
        .into();
    ChaCha20Poly1305::new(&key.into())
}
