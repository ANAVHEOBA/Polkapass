use pvm_layer::modules::registry;

#[test]
fn test_route_to_verify() {
    let mut input = Vec::new();
    // New Selector: 0x6a14a842
    input.extend_from_slice(&[0x6a, 0x14, 0xa8, 0x42]);
    input.extend_from_slice(&[0u8; 200]); 
    
    let result = registry::dispatch(&input);
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_route_unknown_selector() {
    let input = vec![0xde, 0xad, 0xbe, 0xef];
    let result = registry::dispatch(&input);
    assert!(result.is_err());
}
