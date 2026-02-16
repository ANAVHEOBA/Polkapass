#[derive(Debug, PartialEq)]
pub enum EngineError {
    InvalidSignature,
    InvalidPublicKey,
    MalformedSignature,
    MalformedPublicKey,
    CurveError,
}

pub type EngineResult<T> = Result<T, EngineError>;
