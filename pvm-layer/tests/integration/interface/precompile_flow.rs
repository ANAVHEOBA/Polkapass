use pvm_layer::modules::interface;

#[test]
fn test_precompile_entry_point_flow() {
    let mut input = Vec::new();
    
    // New Selector: 0x6a14a842
    input.extend_from_slice(&[0x6a, 0x14, 0xa8, 0x42]);
    
    // Offsets for 4 dynamic params (PK, CD, AD, Sig)
    // Word 0 (PK offset), 1 (CD offset), 2 (AD offset), 3 (Sig offset)
    // Starts at index 4.
    let offsets = [128u32, 192u32, 256u32, 320u32];
    for &off in &offsets {
        input.extend_from_slice(&[0u8; 28]);
        input.extend_from_slice(&off.to_be_bytes());
    }

    // PK (33 bytes)
    input.extend_from_slice(&[0u8; 28]);
    input.extend_from_slice(&33u32.to_be_bytes());
    input.extend_from_slice(&[0x02u8; 33]);
    input.extend_from_slice(&[0u8; 31]); // padding

    // CD (4 bytes)
    input.extend_from_slice(&[0u8; 28]);
    input.extend_from_slice(&4u32.to_be_bytes());
    input.extend_from_slice(b"test");
    input.extend_from_slice(&[0u8; 28]);

    // AD (37 bytes)
    input.extend_from_slice(&[0u8; 28]);
    input.extend_from_slice(&37u32.to_be_bytes());
    let mut auth_data = vec![0u8; 37];
    auth_data[32] = 0x01;
    input.extend_from_slice(&auth_data);
    input.extend_from_slice(&[0u8; 27]);

    // Sig (64 bytes)
    input.extend_from_slice(&[0u8; 28]);
    input.extend_from_slice(&64u32.to_be_bytes());
    input.extend_from_slice(&[0u8; 64]);

    let result = interface::call_precompile(&input);
    assert!(result.is_ok());
}
