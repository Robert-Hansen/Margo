//! How OBS checks a password without hearing it.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};

fn hash(parts: [&str; 2]) -> String {
    STANDARD.encode(Sha256::digest(parts.concat()))
}

/// The answer OBS expects, made from the password and two values it sent.
pub fn proof(password: &str, salt: &str, challenge: &str) -> String {
    hash([&hash([password, salt]), challenge])
}
