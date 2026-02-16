use pvm_layer::modules::interface;

#[test]
fn test_invalid_function_selector() {
    let input = vec![0xFF, 0xFF, 0xFF, 0xFF]; // Unknown selector
    let result = interface::call_precompile(&input);
    // Should probably return an error or a specific "Not Handled" code
    assert!(result.is_err());
}

#[test]
fn test_input_too_large() {
    // Prevent DoS by capping input size
    let input = vec![0u8; 1_000_001]; 
    let result = interface::call_precompile(&input);
    assert!(result.is_err());
}

#[test]
fn test_missing_dynamic_data() {
    let mut input = Vec::new();
    input.extend_from_slice(&[0x01, 0x02, 0x03, 0x04]);
    input.extend_from_slice(&[0u8; 64]); // X and Y
    input.extend_from_slice(&[0, 0, 0, 100]); // Offset to data that doesn't exist
    
    let result = interface::decode_verify_params(&input);
    assert!(result.is_err());
}
