#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// Ethereum-compatible ECDSA signature implementation.
mod signature;
pub use signature::{EthEcdsaSignature, EthEcdsaSigner};

/// Post-quantum ML-DSA-44 signature implementation.
mod ml_dsa;
pub use ml_dsa::{MlDsa44Signature, MlDsa44Signer};

/// Multi-signature support for combining multiple signature types.
mod multi_signature;
pub use multi_signature::MultiSignature;
