use alloc::boxed::Box;

use codec::{Decode, Encode, MaxEncodedLen};
use polkadot_sdk::sp_core::{ecdsa, ed25519, sr25519, RuntimeDebug};
use polkadot_sdk::sp_runtime;
use polkadot_sdk::sp_runtime::traits::{IdentifyAccount, Lazy, Verify};
use polkadot_sdk::sp_runtime::AccountId32;
use scale_info::TypeInfo;
use snafu::Snafu;

use crate::{EthEcdsaSignature, EthEcdsaSigner, MlDsa44Signature, MlDsa44Signer};

/// Signature verify that can work with any known signature types.
///
/// Implemented similarly to `sp_runtime::MultiSignature` but with extra variants `EthEcdsa` and `MlDsa44`.
#[derive(Eq, PartialEq, Clone, Encode, Decode, MaxEncodedLen, RuntimeDebug, TypeInfo)]
pub enum MultiSignature {
    /// An Ed25519 signature.
    Ed25519(ed25519::Signature),
    /// An Sr25519 signature.
    Sr25519(sr25519::Signature),
    /// An ECDSA/SECP256k1 signature.
    Ecdsa(ecdsa::Signature),
    /// An Eth ecdsa signature of EIP-191 data.
    EthEcdsa(EthEcdsaSignature),
    /// A post-quantum ML-DSA-44 signature, with its public key.
    MlDsa44(Box<MlDsa44Signature>),
}

/// Public key for any known crypto algorithm.
///
/// Implemented similarly to `sp_runtime::MultiSignature` but with extra variants `EthEcdsa` and `MlDsa44`.
#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Encode, Decode, RuntimeDebug, TypeInfo)]
pub enum MultiSigner {
    /// An Ed25519 identity.
    Ed25519(ed25519::Public),
    /// An Sr25519 identity.
    Sr25519(sr25519::Public),
    /// An SECP256k1/ECDSA identity (actually, the Blake2 hash of the compressed pub key).
    Ecdsa(ecdsa::Public),
    /// An Ethereum SECP256k1/ECDSA identity, with the ethereum account id prepended by 12 0-bytes.
    EthEcdsa(EthEcdsaSigner),
    /// A post-quantum ML-DSA-44 identity (actually, the Blake2 hash of the pub key).
    MlDsa44(Box<MlDsa44Signer>),
}

/// Encountered a variant that sp_runtime does not support.
#[derive(Debug, Snafu)]
#[snafu(display("encountered a variant that sp_runtime does not support"))]
pub struct NotSpRuntimeVariant;

impl From<sp_runtime::MultiSignature> for MultiSignature {
    fn from(value: sp_runtime::MultiSignature) -> Self {
        match value {
            sp_runtime::MultiSignature::Ed25519(signature) => MultiSignature::Ed25519(signature),
            sp_runtime::MultiSignature::Sr25519(signature) => MultiSignature::Sr25519(signature),
            sp_runtime::MultiSignature::Ecdsa(signature) => MultiSignature::Ecdsa(signature),
        }
    }
}

impl TryFrom<MultiSignature> for sp_runtime::MultiSignature {
    type Error = NotSpRuntimeVariant;

    fn try_from(value: MultiSignature) -> Result<Self, Self::Error> {
        match value {
            MultiSignature::Ed25519(signature) => {
                Ok(sp_runtime::MultiSignature::Ed25519(signature))
            }
            MultiSignature::Sr25519(signature) => {
                Ok(sp_runtime::MultiSignature::Sr25519(signature))
            }
            MultiSignature::Ecdsa(signature) => Ok(sp_runtime::MultiSignature::Ecdsa(signature)),
            MultiSignature::EthEcdsa(_) | MultiSignature::MlDsa44(_) => Err(NotSpRuntimeVariant),
        }
    }
}

impl From<sp_runtime::MultiSigner> for MultiSigner {
    fn from(value: sp_runtime::MultiSigner) -> Self {
        match value {
            sp_runtime::MultiSigner::Ed25519(signature) => MultiSigner::Ed25519(signature),
            sp_runtime::MultiSigner::Sr25519(signature) => MultiSigner::Sr25519(signature),
            sp_runtime::MultiSigner::Ecdsa(signature) => MultiSigner::Ecdsa(signature),
        }
    }
}

impl TryFrom<MultiSigner> for sp_runtime::MultiSigner {
    type Error = NotSpRuntimeVariant;

    fn try_from(value: MultiSigner) -> Result<Self, Self::Error> {
        match value {
            MultiSigner::Ed25519(signature) => Ok(sp_runtime::MultiSigner::Ed25519(signature)),
            MultiSigner::Sr25519(signature) => Ok(sp_runtime::MultiSigner::Sr25519(signature)),
            MultiSigner::Ecdsa(signature) => Ok(sp_runtime::MultiSigner::Ecdsa(signature)),
            MultiSigner::EthEcdsa(_) | MultiSigner::MlDsa44(_) => Err(NotSpRuntimeVariant),
        }
    }
}

impl IdentifyAccount for MultiSigner {
    type AccountId = AccountId32;
    fn into_account(self) -> AccountId32 {
        match self {
            MultiSigner::EthEcdsa(eth_ecdsa_signer) => eth_ecdsa_signer.into_account(),
            MultiSigner::MlDsa44(ml_dsa_44_signer) => (*ml_dsa_44_signer).into_account(),
            sp_signer => sp_runtime::MultiSigner::try_from(sp_signer)
                .expect("this is an sp_runtime variant")
                .into_account(),
        }
    }
}

impl Verify for MultiSignature {
    type Signer = MultiSigner;
    fn verify<L: Lazy<[u8]>>(&self, msg: L, signer: &AccountId32) -> bool {
        match self {
            Self::EthEcdsa(eth_ecdsa_sig) => eth_ecdsa_sig.verify(msg, signer),
            Self::MlDsa44(ml_dsa_44_sig) => ml_dsa_44_sig.verify(msg, signer),
            sp_signature => sp_runtime::MultiSignature::try_from(sp_signature.clone())
                .expect("this is an sp_runtime variant")
                .verify(msg, signer),
        }
    }
}

impl From<ed25519::Signature> for MultiSignature {
    fn from(x: ed25519::Signature) -> Self {
        sp_runtime::MultiSignature::from(x).into()
    }
}

impl From<ed25519::Public> for MultiSigner {
    fn from(x: ed25519::Public) -> Self {
        sp_runtime::MultiSigner::from(x).into()
    }
}

impl From<sr25519::Signature> for MultiSignature {
    fn from(x: sr25519::Signature) -> Self {
        sp_runtime::MultiSignature::from(x).into()
    }
}

impl From<sr25519::Public> for MultiSigner {
    fn from(x: sr25519::Public) -> Self {
        sp_runtime::MultiSigner::from(x).into()
    }
}

impl From<ecdsa::Signature> for MultiSignature {
    fn from(x: ecdsa::Signature) -> Self {
        sp_runtime::MultiSignature::from(x).into()
    }
}

impl From<ecdsa::Public> for MultiSigner {
    fn from(x: ecdsa::Public) -> Self {
        sp_runtime::MultiSigner::from(x).into()
    }
}

impl From<EthEcdsaSignature> for MultiSignature {
    fn from(x: EthEcdsaSignature) -> Self {
        MultiSignature::EthEcdsa(x)
    }
}

impl From<EthEcdsaSigner> for MultiSigner {
    fn from(x: EthEcdsaSigner) -> Self {
        MultiSigner::EthEcdsa(x)
    }
}

impl From<MlDsa44Signature> for MultiSignature {
    fn from(x: MlDsa44Signature) -> Self {
        MultiSignature::MlDsa44(Box::new(x))
    }
}

impl From<MlDsa44Signer> for MultiSigner {
    fn from(x: MlDsa44Signer) -> Self {
        MultiSigner::MlDsa44(Box::new(x))
    }
}

#[cfg(test)]
mod tests {
    use ml_dsa::signature::{Keypair, Signer};
    use ml_dsa::{MlDsa44, SigningKey};
    use polkadot_sdk::sp_core::Pair;

    use super::*;

    #[test]
    fn we_can_encode_sp_runtime_variants_identically() {
        let message = b"Hello World!";
        let signatures = [
            sp_runtime::MultiSignature::from(ed25519::Pair::from_seed(&[1; 32]).sign(message)),
            sp_runtime::MultiSignature::from(sr25519::Pair::from_seed(&[1; 32]).sign(message)),
            sp_runtime::MultiSignature::from(ecdsa::Pair::from_seed(&[1; 32]).sign(message)),
        ];

        for signature in signatures {
            assert_eq!(
                MultiSignature::from(signature.clone()).encode(),
                signature.encode()
            );
        }
    }

    fn ml_dsa_44_input() -> (MultiSignature, MultiSigner, Vec<u8>) {
        let key = SigningKey::<MlDsa44>::from_seed(&[1; 32].into());
        let message = b"Hello World!";

        let signer = MlDsa44Signer(key.verifying_key().encode().into());
        let signature = MlDsa44Signature {
            signer: signer.clone(),
            signature: key.sign(message).encode().into(),
        };

        (signature.into(), signer.into(), message.to_vec())
    }

    #[test]
    fn we_can_encode_and_decode_ml_dsa_44_at_index_4() {
        let (signature, signer, _) = ml_dsa_44_input();

        let encoded_signature = signature.encode();
        assert_eq!(encoded_signature[0], 4);
        assert_eq!(
            MultiSignature::decode(&mut &encoded_signature[..]).unwrap(),
            signature
        );

        let encoded_signer = signer.encode();
        assert_eq!(encoded_signer[0], 4);
        assert_eq!(
            MultiSigner::decode(&mut &encoded_signer[..]).unwrap(),
            signer
        );
    }

    #[test]
    fn we_can_verify_ml_dsa_44_signature() {
        let (signature, signer, message) = ml_dsa_44_input();

        let account_id = signer.into_account();

        assert!(signature.verify(&message[..], &account_id));
        assert!(!signature.verify(&b"Goodbye."[..], &account_id));
    }
}
