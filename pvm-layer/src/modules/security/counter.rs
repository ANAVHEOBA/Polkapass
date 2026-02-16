use super::error::{SecurityError, SecurityResult};

pub fn verify_counter(last_counter: u32, new_counter: u32) -> SecurityResult<()> {
    if new_counter < last_counter {
        return Err(SecurityError::CounterRollback);
    }
    
    // Note: If new_counter > last_counter, it's a valid increment.
    // If new_counter == last_counter, it's also acceptable (some authenticators don't use counters).
    Ok(())
}
