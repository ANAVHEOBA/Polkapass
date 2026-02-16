use super::error::{InterfaceError, InterfaceResult};

#[derive(Debug)]
pub struct VerifyParams {
    pub public_key: Vec<u8>,
    pub client_data_json: Vec<u8>,
    pub auth_data: Vec<u8>,
    pub signature: Vec<u8>,
}

pub fn decode_verify_params(input: &[u8]) -> InterfaceResult<VerifyParams> {
    // Expected selector: 0x6a14a842
    if input.len() < 4 || &input[0..4] != [0x6a, 0x14, 0xa8, 0x42] {
        return Err(InterfaceError::InvalidSelector);
    }

    // Static part: 4 (Selector) + 4 parameters * 32 bytes = 132 bytes
    if input.len() < 132 {
        return Err(InterfaceError::BufferTooShort);
    }

    // Offsets are inside Word 0, 1, 2, 3 starting at index 4.
    // Word 0 (4..36): Offset to public_key
    let offset_pk = u32::from_be_bytes(input[32..36].try_into().unwrap()) as usize + 4;
    // Word 1 (36..68): Offset to client_data_json
    let offset_cd = u32::from_be_bytes(input[64..68].try_into().unwrap()) as usize + 4;
    // Word 2 (68..100): Offset to auth_data
    let offset_ad = u32::from_be_bytes(input[96..100].try_into().unwrap()) as usize + 4;
    // Word 3 (100..132): Offset to signature
    let offset_sig = u32::from_be_bytes(input[128..132].try_into().unwrap()) as usize + 4;

    let public_key = decode_bytes(input, offset_pk)?;
    let client_data_json = decode_bytes(input, offset_cd)?;
    let auth_data = decode_bytes(input, offset_ad)?;
    let signature = decode_bytes(input, offset_sig)?;

    Ok(VerifyParams {
        public_key,
        client_data_json,
        auth_data,
        signature,
    })
}

fn decode_bytes(input: &[u8], offset: usize) -> InterfaceResult<Vec<u8>> {
    if offset >= input.len() {
        return Err(InterfaceError::OffsetOutOfBounds);
    }
    
    if offset + 32 > input.len() {
        return Err(InterfaceError::BufferTooShort);
    }

    let length = u32::from_be_bytes(input[offset+28..offset+32].try_into().unwrap()) as usize;
    let data_start = offset + 32;
    let data_end = data_start + length;

    if data_end > input.len() {
        return Err(InterfaceError::InvalidLength);
    }

    Ok(input[data_start..data_end].to_vec())
}

pub fn encode_bool(result: bool) -> [u8; 32] {
    let mut output = [0u8; 32];
    if result {
        output[31] = 1;
    }
    output
}
