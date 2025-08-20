//! Implementation of [SLIP-132](https://github.com/satoshilabs/slips/blob/master/slip-0132.md).
//!
//! <https://github.com/satoshilabs/slips/blob/master/slip-0132.md>

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rustdoc::bare_urls)]

pub mod constant;
pub mod error;
mod parser;
pub mod prelude;
pub mod traits;
