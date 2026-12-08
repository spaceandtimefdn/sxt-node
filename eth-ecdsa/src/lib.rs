#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// Ethereum-compatible ECDSA signature implementation.
mod signature;
pub use signature::{EthEcdsaSignature, EthEcdsaSigner};

/// SLH-DSA-SHA2-128s signature implementation.
mod slh_dsa;
pub use slh_dsa::{SlhDsa128sSignature, SlhDsa128sSigner};

/// Multi-signature support for combining multiple signature types.
mod multi_signature;
pub use multi_signature::MultiSignature;
