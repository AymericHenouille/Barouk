use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

fn generate_random_secret() -> String {
    let bytes: [u8; 32] = rand::random();
    URL_SAFE_NO_PAD.encode(bytes)
}

fn generate_code_challenge(verifier: &str) -> String {
    let bytes = verifier.as_bytes();
    let hash = Sha256::digest(bytes);
    URL_SAFE_NO_PAD.encode(hash)
}

pub(super) struct PkceChallenge {
    pub verifier: String,
    pub challenge: String,
    pub state: String,
}

impl PkceChallenge {
    pub fn new() -> Self {
        let state = generate_random_secret();
        let verifier = generate_random_secret();
        let challenge = generate_code_challenge(&verifier);
        Self {
            verifier,
            challenge,
            state,
        }
    }
}
