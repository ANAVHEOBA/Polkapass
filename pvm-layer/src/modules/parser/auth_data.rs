use super::error::{ParserError, ParserResult};

#[derive(Debug)]
pub struct AttestedCredentialData {
    pub aaguid: [u8; 16],
    pub credential_id: Vec<u8>,
    pub credential_public_key: Vec<u8>, // Raw COSE encoded public key
}

#[derive(Debug)]
pub struct AuthenticatorData {
    pub rp_id_hash: [u8; 32],
    pub flags: u8,
    pub counter: u32,
    pub user_presence: bool,
    pub user_verified: bool,
    pub attested_credential_data: Option<AttestedCredentialData>,
    pub extensions: Option<Vec<u8>>,
}

pub fn parse(data: &[u8]) -> ParserResult<AuthenticatorData> {
    if data.len() < 37 {
        return Err(ParserError::BufferTooShort);
    }

    let mut rp_id_hash = [0u8; 32];
    rp_id_hash.copy_from_slice(&data[0..32]);

    let flags = data[32];
    let counter = u32::from_be_bytes([data[33], data[34], data[35], data[36]]);

    let user_presence = (flags & 0x01) != 0;
    let user_verified = (flags & 0x04) != 0;
    let attested_data_present = (flags & 0x40) != 0;
    let extensions_present = (flags & 0x80) != 0;

    if !user_presence {
        return Err(ParserError::MissingUserPresence);
    }

    let mut offset = 37;
    let mut attested_credential_data = None;

    if attested_data_present {
        if data.len() < offset + 18 {
            return Err(ParserError::BufferTooShort);
        }

        let mut aaguid = [0u8; 16];
        aaguid.copy_from_slice(&data[offset..offset + 16]);
        offset += 16;

        let credential_id_len = u16::from_be_bytes([data[offset], data[offset + 1]]) as usize;
        offset += 2;

        if data.len() < offset + credential_id_len {
            return Err(ParserError::InvalidCredentialIdLength);
        }

        let credential_id = data[offset..offset + credential_id_len].to_vec();
        offset += credential_id_len;

        let mut reader = &data[offset..];
        let _value: ciborium::value::Value = ciborium::from_reader(&mut reader)
            .map_err(|_| ParserError::CoseParsingError)?;
        
        let pub_key_end = data.len() - reader.len();
        let credential_public_key = data[offset..pub_key_end].to_vec();
        offset = pub_key_end;

        attested_credential_data = Some(AttestedCredentialData {
            aaguid,
            credential_id,
            credential_public_key,
        });
    }

    // Strict Enforcement of Extension Flag
    if extensions_present && offset >= data.len() {
        return Err(ParserError::InvalidAuthData);
    }

    let extensions = if extensions_present {
        Some(data[offset..].to_vec())
    } else {
        None
    };

    Ok(AuthenticatorData {
        rp_id_hash,
        flags,
        counter,
        user_presence,
        user_verified,
        attested_credential_data,
        extensions,
    })
}
