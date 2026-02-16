use p256::ecdsa::Signature;
use p256::elliptic_curve::ff::PrimeField;
use super::error::{EngineError, EngineResult};

pub fn parse_signature(sig_bytes: &[u8]) -> EngineResult<Signature> {
    if sig_bytes.len() != 64 {
        return Err(EngineError::MalformedSignature);
    }
    
    Signature::from_slice(sig_bytes).map_err(|_| EngineError::MalformedSignature)
}

pub fn is_low_s(sig: &Signature) -> bool {
    let s = sig.s();
    
    // The order n of the secp256r1 curve
    // n = FFFFFFFF 00000000 FFFFFFFF FFFFFFFF BCE6FAAD A7179E84 F3B9CAC2 FC632551
    // n/2 = 7FFFFFFF 80000000 7FFFFFFF 7FFFFFFF DE737D56 D38BCE42 79DCE561 7E3192A8
    
    let n_half_bytes = [
        0x7f, 0xff, 0xff, 0xff, 0x80, 0x00, 0x00, 0x00, 
        0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 
        0xde, 0x73, 0x7d, 0x56, 0xd3, 0x8b, 0xce, 0x42, 
        0x79, 0xdc, 0xe5, 0x61, 0x7e, 0x31, 0x92, 0xa8
    ];

    let s_bytes = s.to_repr();
    
    // Lexicographical comparison for fixed-size big-endian bytes
    for (s_byte, n_half_byte) in s_bytes.iter().zip(n_half_bytes.iter()) {
        if s_byte < n_half_byte {
            return true;
        }
        if s_byte > n_half_byte {
            return false;
        }
    }
    
    true // Equal is considered low-S
}
