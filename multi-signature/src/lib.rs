#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// Ethereum-compatible ECDSA signature implementation.
mod eth_ecdsa;
pub use eth_ecdsa::{EthEcdsaSignature, EthEcdsaSigner};

/// SLH-DSA-SHA2-128s signature implementation.
mod slh_dsa;
pub use slh_dsa::{SlhDsa128sKeyring, SlhDsa128sSignature, SlhDsa128sSigner};

/// Multi-signature support for combining multiple signature types.
mod multi_signature;
pub use multi_signature::MultiSignature;
