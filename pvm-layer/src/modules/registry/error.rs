#[derive(Debug, PartialEq)]
pub enum RegistryError {
    UnknownSelector,
    InputTooLarge,
    DispatchFailed,
    ModuleError,
}

pub type RegistryResult<T> = Result<T, RegistryError>;
