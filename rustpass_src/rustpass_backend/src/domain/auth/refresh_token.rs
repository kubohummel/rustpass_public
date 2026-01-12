use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

pub fn new_refresh_token() -> String {
    let mut buf = [0u8; 32];
    rand::fill(&mut buf[..]);
    URL_SAFE_NO_PAD.encode(buf)
}

pub fn hash_refresh_token(rt: &str) -> String {
    let mut h = Sha256::new();
    h.update(rt.as_bytes());
    hex::encode(h.finalize())
}
