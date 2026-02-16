use pvm_layer::modules::interface;

fn construct_abi_buffer(
    pk: &[u8],
    client_data: &[u8],
    auth_data: &[u8],
    sig: &[u8],
) -> Vec<u8> {
    let mut buffer = Vec::new();
    // Selector: 0..4
    buffer.extend_from_slice(&[0x6a, 0x14, 0xa8, 0x42]);

    // Offsets for 4 dynamic params (Word size = 32)
    // There are 4 words of offsets starting after the 4-byte selector.
    // Static part ends at index 4 + (4 * 32) = 132
    
    let offset_pk = 128u32; // First byte of data starts 128 bytes after the static part begins
    let pk_len_padded = ((pk.len() + 31) / 32) * 32;
    let offset_cd = offset_pk + 32 + pk_len_padded as u32;
    let cd_len_padded = ((client_data.len() + 31) / 32) * 32;
    let offset_ad = offset_cd + 32 + cd_len_padded as u32;
    let ad_len_padded = ((auth_data.len() + 31) / 32) * 32;
    let offset_sig = offset_ad + 32 + ad_len_padded as u32;

    for &off in &[offset_pk, offset_cd, offset_ad, offset_sig] {
        buffer.extend_from_slice(&[0u8; 28]);
        buffer.extend_from_slice(&off.to_be_bytes());
    }

    // Data blocks start at index 132
    for &data in &[pk, client_data, auth_data, sig] {
        buffer.extend_from_slice(&[0u8; 28]);
        buffer.extend_from_slice(&(data.len() as u32).to_be_bytes());
        buffer.extend_from_slice(data);
        let padding = (32 - (data.len() % 32)) % 32;
        buffer.extend_from_slice(&vec![0u8; padding]);
    }
    buffer
}

#[test]
fn test_decode_production_abi_buffer_compressed() {
    let pk = vec![0x02u8; 33];
    let cd = b"test";
    let ad = vec![0x01u8; 37];
    let sig = vec![0xAAu8; 64];

    let input = construct_abi_buffer(&pk, cd, &ad, &sig);
    let params = interface::decode_verify_params(&input).unwrap();
    
    assert_eq!(params.public_key, pk);
    assert_eq!(params.client_data_json, cd);
}
