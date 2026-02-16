#[derive(Debug, PartialEq)]
pub enum ParserError {
    InvalidAuthData,
    InvalidClientData,
    MalformedJson,
    MismatchedOrigin,
    MismatchedChallenge,
    MismatchedType,
    MissingUserPresence,
    BufferTooShort,
    InvalidCredentialIdLength,
    CoseParsingError,
}

pub type ParserResult<T> = Result<T, ParserError>;
