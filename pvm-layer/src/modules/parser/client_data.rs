use super::error::{ParserError, ParserResult};
use serde::{Deserialize, Serialize};
use base64urlsafedata::Base64UrlSafeData;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientData {
    #[serde(rename = "type")]
    pub type_: String,
    pub challenge: String,
    pub origin: String,
    pub cross_origin: Option<bool>,
}

pub fn verify(
    json_bytes: &[u8],
    expected_challenge_raw: &str,
    expected_origin: &str,
    expected_type: &str,
) -> ParserResult<bool> {
    let client_data: ClientData = serde_json::from_slice(json_bytes)
        .map_err(|_| ParserError::MalformedJson)?;

    // 1. Verify Type
    if client_data.type_ != expected_type {
        return Err(ParserError::MismatchedType);
    }

    // 2. Verify Origin
    if client_data.origin != expected_origin {
        return Err(ParserError::MismatchedOrigin);
    }

    // 3. Verify Challenge (Decode from Base64URL)
    let decoded_challenge = Base64UrlSafeData::try_from(client_data.challenge.as_str())
        .map_err(|_| ParserError::InvalidClientData)?;
    
    let decoded_str = String::from_utf8(decoded_challenge.0.clone())
        .map_err(|_| ParserError::InvalidClientData)?;

    if decoded_str != expected_challenge_raw {
        return Err(ParserError::MismatchedChallenge);
    }

    Ok(true)
}
