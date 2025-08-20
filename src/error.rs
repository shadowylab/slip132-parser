//! Error

use std::fmt;

use bitcoin::{base58, bip32};

/// SKIP-132 error
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Base58 error
    Base58(base58::Error),
    /// BIP-32 error
    Bip32(bip32::Error),
    /// Missing SLIP-32 prefix
    MissingPrefix,
    /// Unknown SLIP-32 prefix
    UnknownPrefix,
}

impl std::error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Base58(e) => write!(f, "{e}"),
            Self::Bip32(e) => write!(f, "{e}"),
            Self::MissingPrefix => write!(f, "Missing SLIP-32 prefix"),
            Self::UnknownPrefix => write!(f, "Unknown SLIP-32 prefix"),
        }
    }
}

impl From<base58::Error> for Error {
    fn from(e: base58::Error) -> Self {
        Self::Base58(e)
    }
}

impl From<bip32::Error> for Error {
    fn from(e: bip32::Error) -> Self {
        Self::Bip32(e)
    }
}
