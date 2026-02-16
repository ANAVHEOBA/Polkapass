use pvm_layer::modules::parser;

#[test]
fn test_parse_valid_client_data_json() {
    let client_data_json = r#"{
        "type": "webauthn.get",
        "challenge": "Y2hhbGxlbmdlX2RhdGE",
        "origin": "https://polkapass.io",
        "crossOrigin": false
    }"#;
    
    let expected_challenge = "challenge_data";
    let expected_origin = "https://polkapass.io";

    let result = parser::parse_client_data_json(client_data_json.as_bytes(), expected_challenge, expected_origin, "webauthn.get");
    assert!(result.is_ok(), "Failed to parse valid ClientDataJSON");
}

#[test]
fn test_parse_valid_authenticator_data() {
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x01; 
    
    let result = parser::parse_authenticator_data(&auth_data);
    assert!(result.is_ok(), "Failed to parse valid AuthenticatorData");
    let parsed = result.unwrap();
    assert!(parsed.user_presence);
    assert!(!parsed.user_verified);
}

#[test]
fn test_authenticator_data_with_user_verification() {
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x05; 
    
    let result = parser::parse_authenticator_data(&auth_data);
    let parsed = result.unwrap();
    assert!(parsed.user_presence);
    assert!(parsed.user_verified);
}
