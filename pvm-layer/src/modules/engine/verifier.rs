use p256::ecdsa::signature::hazmat::PrehashVerifier;
use super::curve;
use super::signature;
use super::error::EngineResult;

pub fn verify(
    public_key: &[u8],
    message_hash: &[u8],
    signature_bytes: &[u8],
) -> EngineResult<bool> {
    // 1. Decode public key (handles compression automatically)
    let verifying_key = curve::decode_public_key(public_key)?;

    // 2. Parse and validate signature
    let sig = signature::parse_signature(signature_bytes)?;

    // 3. Enforce low-S malleability protection
    if !signature::is_low_s(&sig) {
        return Ok(false);
    }

    // 4. Perform cryptographic verification
    match verifying_key.verify_prehash(message_hash, &sig) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}
