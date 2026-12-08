use codec::{Decode, Encode, MaxEncodedLen};
use ml_dsa::{MlDsa44, Signature, VerifyingKey};
use polkadot_sdk::sp_core::RuntimeDebug;
use polkadot_sdk::sp_io::hashing::blake2_256;
use polkadot_sdk::sp_runtime::traits::{IdentifyAccount, Lazy, Verify};
use polkadot_sdk::sp_runtime::AccountId32;
use scale_info::TypeInfo;

/// Wrapper type over an ML-DSA-44 signature (2420 bytes, plus the public key for verification).
#[derive(Eq, PartialEq, Clone, Encode, Decode, MaxEncodedLen, RuntimeDebug, TypeInfo)]
pub struct MlDsa44Signature {
    /// ML-DSA-44 public key.
    pub signer: MlDsa44Signer,
    /// ML-DSA-44 signature, with an empty context string.
    pub signature: [u8; 2420],
}

/// Wrapper type over an ML-DSA-44 public key.
#[derive(
    Eq, PartialEq, Ord, PartialOrd, Clone, Encode, Decode, MaxEncodedLen, RuntimeDebug, TypeInfo,
)]
pub struct MlDsa44Signer(pub [u8; 1312]);

impl From<&MlDsa44Signer> for AccountId32 {
    fn from(signer: &MlDsa44Signer) -> Self {
        blake2_256(&signer.0).into()
    }
}

impl IdentifyAccount for MlDsa44Signer {
    type AccountId = AccountId32;
    fn into_account(self) -> AccountId32 {
        (&self).into()
    }
}

impl Verify for MlDsa44Signature {
    type Signer = MlDsa44Signer;
    fn verify<L: Lazy<[u8]>>(&self, mut msg: L, signer: &AccountId32) -> bool {
        let Some(signature) = Signature::<MlDsa44>::decode(&self.signature.into()) else {
            return false;
        };

        let verifying_key = VerifyingKey::<MlDsa44>::decode(&self.signer.0.into());
        if !verifying_key.verify_with_context(msg.get(), &[], &signature) {
            return false;
        }

        &AccountId32::from(&self.signer) == signer
    }
}

#[cfg(test)]
mod tests {
    use ml_dsa::signature::{Keypair, Signer};
    use ml_dsa::SigningKey;

    use super::*;

    #[test]
    fn we_can_identify_account_id() {
        let key = SigningKey::<MlDsa44>::from_seed(&[1; 32].into());

        let verifying_key = key.verifying_key().encode();

        let signer = MlDsa44Signer(verifying_key.into());

        let expected_account_id = AccountId32::new(blake2_256(&verifying_key));

        assert_eq!(signer.into_account(), expected_account_id)
    }

    fn valid_verification_input() -> (MlDsa44Signature, Vec<u8>, AccountId32) {
        let signer = SigningKey::<MlDsa44>::from_seed(&[1; 32].into());
        let message = b"Hello World!";

        let verifying_key = signer.verifying_key().encode();

        let account_id = AccountId32::new(blake2_256(&verifying_key));

        let signature = signer.sign(message);

        let ml_dsa_44_signature = MlDsa44Signature {
            signer: MlDsa44Signer(verifying_key.into()),
            signature: signature.encode().into(),
        };

        (ml_dsa_44_signature, message.to_vec(), account_id)
    }

    #[test]
    fn we_can_verify_signature() {
        let (signature, message, account_id) = valid_verification_input();

        assert!(signature.verify(&message[..], &account_id));
    }

    #[test]
    fn we_cannot_verify_signature_with_wrong_message() {
        let (signature, _, account_id) = valid_verification_input();

        assert!(!signature.verify(&b"Goodbye."[..], &account_id));
    }

    #[test]
    fn we_cannot_verify_signature_with_wrong_account() {
        let (signature, message, mut account_id) = valid_verification_input();

        let account_id_array = <AccountId32 as AsMut<[u8]>>::as_mut(&mut account_id);
        account_id_array[0] = account_id_array[0].wrapping_add(1);
        assert!(!signature.verify(&message[..], &account_id));
    }

    #[test]
    fn we_cannot_verify_signature_from_another_key() {
        let (mut signature, message, account_id) = valid_verification_input();

        let other_signer = SigningKey::<MlDsa44>::from_seed(&[2; 32].into());
        signature.signature = other_signer.sign(&message).encode().into();
        assert!(!signature.verify(&message[..], &account_id));
    }

    #[test]
    fn we_cannot_verify_malformed_signature() {
        let (mut signature, message, account_id) = valid_verification_input();

        signature.signature = [0xff; 2420];
        assert!(!signature.verify(&message[..], &account_id));
    }
}
