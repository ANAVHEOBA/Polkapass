#[derive(Debug, PartialEq)]
pub enum InterfaceError {
    InvalidSelector,
    BufferTooShort,
    InvalidOffset,
    InvalidLength,
    OffsetOutOfBounds,
    DecodingFailed,
    EngineError,
    ParserError,
}

pub type InterfaceResult<T> = Result<T, InterfaceError>;
