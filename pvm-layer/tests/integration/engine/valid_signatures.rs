use pvm_layer::modules::engine;
use p256::ecdsa::{signature::Signer, SigningKey, VerifyingKey, Signature};
use p256::elliptic_curve::rand_core::OsRng;
use sha2::Sha256;
use digest::Digest;

#[test]
fn test_verify_valid_signature_uncompressed() {
    let signing_key = SigningKey::random(&mut OsRng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let message = b"test";
    let hash = Sha256::digest(message);
    
    // Explicit type for Signer trait call
    let signature: Signature = signing_key.sign(message);
    let signature = signature.normalize_s().unwrap_or(signature);

    // SEC1 Uncompressed (65 bytes)
    let public_key_bytes = verifying_key.to_encoded_point(false).as_bytes().to_vec();
    assert_eq!(public_key_bytes.len(), 65);

    let result = engine::verify_p256_signature(&public_key_bytes, &hash, &signature.to_bytes());
    assert!(result.unwrap());
}

#[test]
fn test_verify_valid_signature_compressed() {
    let signing_key = SigningKey::random(&mut OsRng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let message = b"test";
    let hash = Sha256::digest(message);
    
    let signature: Signature = signing_key.sign(message);
    let signature = signature.normalize_s().unwrap_or(signature);

    // SEC1 Compressed (33 bytes)
    let public_key_bytes = verifying_key.to_encoded_point(true).as_bytes().to_vec();
    assert_eq!(public_key_bytes.len(), 33);

    let result = engine::verify_p256_signature(&public_key_bytes, &hash, &signature.to_bytes());
    assert!(result.unwrap());
}
