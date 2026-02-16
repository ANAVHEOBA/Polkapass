use pvm_layer::modules::parser;

#[test]
fn test_client_data_extremely_large() {
    let padding = "A".repeat(10000);
    let client_data_json = format!(r#"{{
        "type": "webauthn.get",
        "challenge": "Y2hhbGxlbmdlX2RhdGE",
        "origin": "https://polkapass.io",
        "padding": "{}"
    }}"#, padding);
    
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "challenge_data", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_ok(), "Should handle large JSON with unexpected fields");
}

#[test]
fn test_auth_data_with_attested_credential_data() {
    // Flag 0x41: UP (1) | AT (40)
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x41; 

    // Attested Data: 16 bytes AAGUID
    auth_data.extend_from_slice(&[0u8; 16]);
    // 2 bytes Length for CredID (say 8 bytes)
    auth_data.extend_from_slice(&[0, 8]);
    // 8 bytes CredID
    auth_data.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    
    // Minimal COSE Public Key (CBOR Map {1: 2}) -> 0xA1 (Map 1), 0x01 (Key 1), 0x02 (Value 2)
    auth_data.extend_from_slice(&[0xA1, 0x01, 0x02]);

    let result = parser::parse_authenticator_data(&auth_data);
    assert!(result.is_ok(), "Should parse authData with valid CBOR public key");
}

#[test]
fn test_client_data_json_order_independence() {
    let client_data_json = r#"{
        "origin": "https://polkapass.io",
        "type": "webauthn.get",
        "challenge": "Y2hhbGxlbmdlX2RhdGE"
    }"#;
    
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "challenge_data", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_ok(), "JSON parser should be independent of key order");
}
