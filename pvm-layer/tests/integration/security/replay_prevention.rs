use pvm_layer::modules::security;

#[test]
fn test_counter_increment_valid() {
    let last_counter = 100;
    let new_counter = 101;
    
    let result = security::verify_counter(last_counter, new_counter);
    assert!(result.is_ok(), "Incrementing counter should be valid");
}

#[test]
fn test_counter_no_increment_valid() {
    // Note: Some authenticators don't increment the counter.
    // However, it should NEVER go backwards.
    let last_counter = 100;
    let new_counter = 100;
    
    let result = security::verify_counter(last_counter, new_counter);
    assert!(result.is_ok(), "Static counter is usually acceptable in WebAuthn");
}

#[test]
fn test_counter_rollback_rejected() {
    let last_counter = 100;
    let new_counter = 99;
    
    let result = security::verify_counter(last_counter, new_counter);
    assert!(result.is_err(), "Counter rollback must be rejected (Replay Attack)");
}

#[test]
fn test_counter_large_jump() {
    let last_counter = 100;
    let new_counter = 200;
    
    let result = security::verify_counter(last_counter, new_counter);
    assert!(result.is_ok(), "Large counter jumps are possible and should be allowed");
}
