//! SLIP-132 traits.

use crate::error::Error;

/// Trait for building standard BIP32 extended keys from SLIP132 variant.
pub trait FromSlip132 {
    /// Constructs standard BIP32 extended key from SLIP132 string.
    fn from_slip132(key: &str) -> Result<Self, Error>
    where
        Self: Sized;
}
