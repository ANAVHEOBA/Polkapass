use super::abi::{decode_verify_params, encode_bool};
use super::error::{InterfaceError, InterfaceResult};
use crate::modules::engine;
use crate::modules::parser;
use sha2::{Sha256, Digest};

pub fn handle_verify(input: &[u8]) -> InterfaceResult<Vec<u8>> {
    let params = decode_verify_params(input).map_err(|_| InterfaceError::DecodingFailed)?;

    let _auth_data = match parser::parse_authenticator_data(&params.auth_data) {
        Ok(data) => data,
        Err(_) => return Ok(encode_bool(false).to_vec()),
    };

    let client_data_hash = Sha256::digest(&params.client_data_json);
    
    let mut signature_base = Vec::new();
    signature_base.extend_from_slice(&params.auth_data);
    signature_base.extend_from_slice(&client_data_hash);
    
    let message_hash = Sha256::digest(&signature_base);

    let is_valid = match engine::verify_p256_signature(
        &params.public_key,
        &message_hash,
        &params.signature
    ) {
        Ok(valid) => valid,
        Err(_) => false,
    };

    Ok(encode_bool(is_valid).to_vec())
}
