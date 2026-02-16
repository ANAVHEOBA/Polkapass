use pvm_layer::modules::parser;

#[test]
fn test_client_data_wrong_origin() {
    let client_data_json = r#"{
        "type": "webauthn.get",
        "challenge": "Y2hhbGxlbmdlX2RhdGE",
        "origin": "https://evil-phishing-site.com"
    }"#;
    
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "challenge_data", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_err(), "Should reject mismatched origin");
}

#[test]
fn test_client_data_wrong_challenge() {
    let client_data_json = r#"{
        "type": "webauthn.get",
        "challenge": "d3JvbmdfY2hhbGxlbmdl",
        "origin": "https://polkapass.io"
    }"#;
    
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "correct_challenge", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_err(), "Should reject mismatched challenge");
}

#[test]
fn test_client_data_malformed_json() {
    let client_data_json = r#"{ "type": "webauthn.get", "challenge": "invalid"#;
    
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "test", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_err(), "Should reject malformed JSON");
}

#[test]
fn test_client_data_wrong_type() {
    let client_data_json = r#"{
        "type": "webauthn.create",
        "challenge": "Y2hhbGxlbmdlX2RhdGE",
        "origin": "https://polkapass.io"
    }"#;
    
    // We expect authentication (get) but JSON contains registration (create)
    let result = parser::parse_client_data_json(
        client_data_json.as_bytes(), 
        "challenge_data", 
        "https://polkapass.io",
        "webauthn.get"
    );
    assert!(result.is_err(), "Should reject incorrect WebAuthn type");
}
