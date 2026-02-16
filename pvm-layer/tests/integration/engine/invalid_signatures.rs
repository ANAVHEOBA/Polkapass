use pvm_layer::modules::engine;
use p256::ecdsa::{signature::Signer, SigningKey, VerifyingKey, Signature};
use p256::elliptic_curve::rand_core::OsRng;
use sha2::Sha256;
use digest::Digest;

#[test]
fn test_verify_invalid_message_hash() {
    let signing_key = SigningKey::random(&mut OsRng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pk_bytes = verifying_key.to_encoded_point(true).as_bytes().to_vec();

    let message = b"original message";
    let tampered_hash = Sha256::digest(b"tampered message");
    let signature: Signature = signing_key.sign(message);
    let sig_normalized = signature.normalize_s().unwrap_or(signature);

    let result = engine::verify_p256_signature(&pk_bytes, &tampered_hash, &sig_normalized.to_bytes());
    assert!(!result.unwrap(), "Should reject tampered message hash");
}

#[test]
fn test_verify_wrong_public_key() {
    let signing_key_actual = SigningKey::random(&mut OsRng);
    let signing_key_attacker = SigningKey::random(&mut OsRng);
    let pk_attacker = VerifyingKey::from(&signing_key_attacker).to_encoded_point(true).as_bytes().to_vec();

    let message = b"secure message";
    let hash = Sha256::digest(message);
    let signature: Signature = signing_key_actual.sign(message);
    let sig_normalized = signature.normalize_s().unwrap_or(signature);

    let result = engine::verify_p256_signature(&pk_attacker, &hash, &sig_normalized.to_bytes());
    assert!(!result.unwrap(), "Should reject signature from different public key");
}

#[test]
fn test_verify_corrupted_signature_bytes() {
    let signing_key = SigningKey::random(&mut OsRng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pk_bytes = verifying_key.to_encoded_point(true).as_bytes().to_vec();

    let message = b"secure message";
    let hash = Sha256::digest(message);
    let signature: Signature = signing_key.sign(message);
    let mut signature_bytes = signature.normalize_s().unwrap_or(signature).to_bytes();
    
    if let Some(last) = signature_bytes.last_mut() {
        *last ^= 0xFF;
    }

    let result = engine::verify_p256_signature(&pk_bytes, &hash, &signature_bytes);
    match result {
        Ok(valid) => assert!(!valid, "Corrupted signature should be invalid"),
        Err(_) => (), 
    }
}
