pub mod abi;
pub mod error;
pub mod handler;

pub use abi::{decode_verify_params, encode_bool as encode_bool_result};
pub use handler::handle_verify as call_precompile;
