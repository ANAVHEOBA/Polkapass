use pvm_layer::modules::registry;

#[test]
fn test_registry_resilience_malformed_abi() {
    // New Selector: 0x6a14a842
    let input = vec![0x6a, 0x14, 0xa8, 0x42, 0x00, 0x01]; 
    let result = registry::dispatch(&input);
    assert!(result.is_err());
}

#[test]
fn test_registry_oversized_input() {
    let input = vec![0u8; 2_000_000]; 
    let result = registry::dispatch(&input);
    assert!(result.is_err());
}
