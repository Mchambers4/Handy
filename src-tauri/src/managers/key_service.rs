use chacha20poly1305::aead::AeadCore;
use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    XChaCha20Poly1305,
};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use hkdf::Hkdf;
use keyring::Entry;
use rand::RngCore;
use rusqlite::Connection;
use secrecy::{ExposeSecret, Secret};
use sha2::Sha256;
use zeroize::Zeroize;

#[derive(Debug)]
pub enum KeyServiceError {
    KeyringError(keyring::Error),
    InvalidKey,
}

impl From<keyring::Error> for KeyServiceError {
    fn from(e: keyring::Error) -> Self {
        KeyServiceError::KeyringError(e)
    }
}

#[derive(Debug)]
pub enum CryptoError {
    InvalidWrappedKey,
    EncryptionError,
    InvalidContainer,
    UnsupportedVersion,
}

impl From<chacha20poly1305::Error> for CryptoError {
    fn from(_: chacha20poly1305::Error) -> Self {
        CryptoError::EncryptionError
    }
}

pub struct KeyService {
    master_key: Secret<[u8; 32]>,
}

impl KeyService {
    pub fn initialize() -> Result<Self, KeyServiceError> {
        let entry = Entry::new("handy-app", "master-key")?;
        match entry.get_password() {
            Ok(encoded) => {
                let bytes = BASE64.decode(&encoded).map_err(|_| KeyServiceError::InvalidKey)?;
                Ok(Self {
                    master_key: Secret::new(
                        bytes.try_into().map_err(|_| KeyServiceError::InvalidKey)?,
                    ),
                })
            }
            Err(keyring::Error::NoEntry) => {
                let mut mk = [0u8; 32];
                rand::thread_rng().fill_bytes(&mut mk);
                let encoded = BASE64.encode(&mk);
                entry.set_password(&encoded)?;
                Ok(Self {
                    master_key: Secret::new(mk),
                })
            }
            Err(e) => Err(KeyServiceError::KeyringError(e)),
        }
    }

    pub fn derive_db_key(&self) -> [u8; 32] {
        self.derive(b"db-v1")
    }

    pub fn derive_recording_kek(&self) -> [u8; 32] {
        self.derive(b"rec-v1")
    }

    fn derive(&self, context: &[u8]) -> [u8; 32] {
        let hk = Hkdf::<Sha256>::new(None, self.master_key.expose_secret());
        let mut out = [0u8; 32];
        hk.expand(context, &mut out)
            .expect("32 bytes is a valid HKDF-SHA256 output length");
        out
    }

    pub fn generate_wrapped_dek(&self) -> Result<([u8; 32], Vec<u8>), CryptoError> {
        let mut dek = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut dek);
        let kek = self.derive_recording_kek();
        let cipher = XChaCha20Poly1305::new((&kek).into());
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let wrapped = cipher
            .encrypt(&nonce, dek.as_ref())
            .map_err(|_| CryptoError::EncryptionError)?;
        let mut result = nonce.to_vec();
        result.extend_from_slice(&wrapped);
        let mut kek = kek;
        kek.zeroize();
        Ok((dek, result))
    }

    pub fn unwrap_dek(&self, wrapped: &[u8]) -> Result<[u8; 32], CryptoError> {
        if wrapped.len() < 24 {
            return Err(CryptoError::InvalidWrappedKey);
        }
        let (nonce_bytes, ciphertext) = wrapped.split_at(24);
        let kek = self.derive_recording_kek();
        let cipher = XChaCha20Poly1305::new((&kek).into());
        let nonce = chacha20poly1305::XNonce::from_slice(nonce_bytes);
        let dek_bytes = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| CryptoError::InvalidWrappedKey)?;
        let mut dek = [0u8; 32];
        dek.copy_from_slice(&dek_bytes);
        Ok(dek)
    }
}

pub fn open_encrypted_db(
    path: &std::path::Path,
    key_service: &KeyService,
) -> anyhow::Result<Connection> {
    let conn = Connection::open(path)?;
    let db_key = key_service.derive_db_key();
    let hex_key = hex::encode(&db_key);
    conn.pragma_update(None, "key", &format!("x'{}'", hex_key))?;
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    conn.pragma_update(None, "secure_delete", "ON")?;
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
        .map_err(|_| anyhow::anyhow!("Wrong database key"))?;
    Ok(conn)
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_db_key_is_deterministic() {
        let ks = KeyService::initialize().expect("init");
        let key1 = ks.derive_db_key();
        let key2 = ks.derive_db_key();
        assert_eq!(key1, key2);
    }

    #[test]
    fn derive_db_key_and_recording_kek_are_different() {
        let ks = KeyService::initialize().expect("init");
        let db_key = ks.derive_db_key();
        let kek = ks.derive_recording_kek();
        assert_ne!(db_key, kek);
    }

    #[test]
    fn generate_and_unwrap_dek_roundtrip() {
        let ks = KeyService::initialize().expect("init");
        let (plaintext_dek, wrapped_dek) = ks.generate_wrapped_dek().expect("generate");
        let unwrapped = ks.unwrap_dek(&wrapped_dek).expect("unwrap");
        assert_eq!(plaintext_dek, unwrapped);
    }

    #[test]
    fn unwrap_dek_with_corrupted_data_fails() {
        let ks = KeyService::initialize().expect("init");
        let corrupted = vec![0u8; 48];
        assert!(ks.unwrap_dek(&corrupted).is_err());
    }
}
