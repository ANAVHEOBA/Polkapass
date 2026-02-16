pub mod auth_data;
pub mod client_data;
pub mod error;

pub use auth_data::{parse as parse_authenticator_data, AuthenticatorData};
pub use client_data::verify as parse_client_data_json;
pub use error::{ParserError, ParserResult};
