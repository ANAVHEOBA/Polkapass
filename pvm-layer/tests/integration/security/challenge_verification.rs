use pvm_layer::modules::security;

#[test]
fn test_verify_challenge_match() {
    let received_challenge = b"correct_challenge_123";
    let stored_challenge = b"correct_challenge_123";
    
    let result = security::verify_challenge(received_challenge, stored_challenge);
    assert!(result.is_ok(), "Challenges should match");
}

#[test]
fn test_verify_challenge_mismatch() {
    let received_challenge = b"wrong_challenge";
    let stored_challenge = b"expected_challenge";
    
    let result = security::verify_challenge(received_challenge, stored_challenge);
    assert!(result.is_err(), "Should reject mismatched challenges");
}

#[test]
fn test_verify_empty_challenge() {
    let received_challenge = b"";
    let stored_challenge = b"something";
    
    let result = security::verify_challenge(received_challenge, stored_challenge);
    assert!(result.is_err(), "Should reject empty challenges");
}
