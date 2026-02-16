use pvm_layer::modules::parser;

#[test]
fn test_auth_data_too_short() {
    let auth_data = vec![0u8; 36]; // Minimum is 37 bytes
    let result = parser::parse_authenticator_data(&auth_data);
    assert!(result.is_err(), "Should reject authData that is too short");
}

#[test]
fn test_auth_data_missing_up_flag() {
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x00; // UP flag NOT set
    
    let result = parser::parse_authenticator_data(&auth_data);
    assert!(result.is_err(), "Should reject authData without User Presence flag");
}

#[test]
fn test_auth_data_invalid_extension_flag() {
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x81; // Extension flag set but no extension data provided
    
    let result = parser::parse_authenticator_data(&auth_data);
    // This might be an error depending on how strict the parser is
    assert!(result.is_err(), "Should reject inconsistent extension flags");
}
