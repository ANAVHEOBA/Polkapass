use super::error::{SecurityError, SecurityResult};
use crate::modules::parser::AuthenticatorData;

pub fn validate_flags(
    auth_data: &AuthenticatorData,
    require_up: bool,
    require_uv: bool,
) -> SecurityResult<()> {
    if require_up && !auth_data.user_presence {
        return Err(SecurityError::UserPresenceMissing);
    }
    
    if require_uv && !auth_data.user_verified {
        return Err(SecurityError::UserVerificationMissing);
    }
    
    Ok(())
}
