#[derive(Debug, PartialEq)]
pub enum SecurityError {
    ChallengeMismatch,
    ChallengeEmpty,
    UserPresenceMissing,
    UserVerificationMissing,
    CounterRollback,
}

pub type SecurityResult<T> = Result<T, SecurityError>;
