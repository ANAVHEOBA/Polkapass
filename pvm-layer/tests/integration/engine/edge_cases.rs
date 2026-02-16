use pvm_layer::modules::engine;
use sha2::Sha256;
use digest::Digest;

#[test]
fn test_verify_empty_inputs() {
    let empty_pk = [0u8; 33];
    let hash = Sha256::digest(b"test");
    let sig = [0u8; 64];

    let result = engine::verify_p256_signature(&empty_pk, &hash, &sig);
    assert!(result.is_err() || !result.unwrap(), "Should reject empty/zero inputs");
}

#[test]
fn test_verify_malformed_public_key() {
    let malformed_pk = [0xFFu8; 33];
    let hash = Sha256::digest(b"test");
    let sig = [0xAAu8; 64];

    let result = engine::verify_p256_signature(&malformed_pk, &hash, &sig);
    assert!(result.is_err() || !result.unwrap(), "Should reject invalid curve points");
}

#[test]
fn test_verify_wrong_length_signature() {
    let pk = [0x02u8; 33];
    let hash = Sha256::digest(b"test");
    let short_sig = [0xAAu8; 32]; 

    let result = engine::verify_p256_signature(&pk, &hash, &short_sig);
    assert!(result.is_err(), "Should return error for incorrect signature length");
}
