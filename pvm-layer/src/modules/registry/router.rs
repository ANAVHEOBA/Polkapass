use super::error::{RegistryError, RegistryResult};
use crate::modules::interface;

pub fn dispatch(input: &[u8]) -> RegistryResult<Vec<u8>> {
    // 1. Basic sanity checks
    if input.is_empty() {
        return Err(RegistryError::DispatchFailed);
    }
    
    // Cap input size at 1MB to prevent DoS
    if input.len() > 1_000_000 {
        return Err(RegistryError::InputTooLarge);
    }

    // 2. Identify selector
    if input.len() < 4 {
        return Err(RegistryError::UnknownSelector);
    }
    
    let selector = &input[0..4];
    
    // 3. Route to handlers
    match selector {
        // verify(bytes,bytes,bytes,bytes)
        [0x6a, 0x14, 0xa8, 0x42] => {
            interface::call_precompile(input)
                .map_err(|_| RegistryError::ModuleError)
        },
        _ => Err(RegistryError::UnknownSelector),
    }
}
