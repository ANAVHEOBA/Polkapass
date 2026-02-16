use p256::ecdsa::VerifyingKey;
use super::error::{EngineError, EngineResult};

/// Decodes a SEC1-encoded public key (compressed or uncompressed).
/// Compressed: 33 bytes (0x02 or 0x03 prefix + X)
/// Uncompressed: 65 bytes (0x04 prefix + X + Y)
pub fn decode_public_key(encoded_key: &[u8]) -> EngineResult<VerifyingKey> {
    VerifyingKey::from_sec1_bytes(encoded_key)
        .map_err(|_| EngineError::InvalidPublicKey)
}

pub fn is_point_on_curve(encoded_key: &[u8]) -> bool {
    decode_public_key(encoded_key).is_ok()
}
