use pvm_layer::modules::security;
use pvm_layer::modules::parser::AuthenticatorData;

fn create_dummy_auth_data(up: bool, uv: bool) -> AuthenticatorData {
    AuthenticatorData {
        rp_id_hash: [0u8; 32],
        flags: 0, // Not used directly in the check if we pass the struct
        counter: 0,
        user_presence: up,
        user_verified: uv,
        attested_credential_data: None,
        extensions: None,
    }
}

#[test]
fn test_enforce_mandatory_up() {
    let auth_data = create_dummy_auth_data(true, false);
    // Security policy: UP must be true
    let result = security::validate_flags(&auth_data, true, false);
    assert!(result.is_ok());
}

#[test]
fn test_reject_missing_up() {
    let auth_data = create_dummy_auth_data(false, false);
    let result = security::validate_flags(&auth_data, true, false);
    assert!(result.is_err(), "Should reject if User Presence is missing when required");
}

#[test]
fn test_enforce_mandatory_uv() {
    let auth_data = create_dummy_auth_data(true, true);
    // Policy: UV must be true
    let result = security::validate_flags(&auth_data, true, true);
    assert!(result.is_ok());
}

#[test]
fn test_reject_missing_uv() {
    let auth_data = create_dummy_auth_data(true, false);
    let result = security::validate_flags(&auth_data, true, true);
    assert!(result.is_err(), "Should reject if User Verification is missing when required");
}
