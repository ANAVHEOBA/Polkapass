use super::error::{SecurityError, SecurityResult};

pub fn verify_challenge(received: &[u8], expected: &[u8]) -> SecurityResult<()> {
    if received.is_empty() {
        return Err(SecurityError::ChallengeEmpty);
    }
    
    if received == expected {
        Ok(())
    } else {
        Err(SecurityError::ChallengeMismatch)
    }
}
