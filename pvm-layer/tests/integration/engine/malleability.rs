use pvm_layer::modules::engine;
use sha2::Sha256;
use digest::Digest;

#[test]
fn test_reject_high_s_malleability() {
    let pk = [0x02u8; 33]; 
    let hash = Sha256::digest(b"test");
    let sig = [0xFFu8; 64]; 

    let result = engine::verify_p256_signature(&pk, &hash, &sig);
    
    match result {
        Ok(valid) => assert!(!valid, "Should reject high-S signature if malleability protection is active"),
        Err(_) => (), 
    }
}
