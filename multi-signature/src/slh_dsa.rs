use codec::{Decode, Encode, MaxEncodedLen};
use polkadot_sdk::sp_core::RuntimeDebug;
use polkadot_sdk::sp_runtime::traits::{IdentifyAccount, Lazy, Verify};
use polkadot_sdk::sp_runtime::AccountId32;
use scale_info::TypeInfo;
use slh_dsa::signature::Verifier;
use slh_dsa::{Sha2_128s, Signature, VerifyingKey};

/// Wrapper type over an SLH-DSA-SHA2-128s signature (7856 bytes as little-endian u64 words; polkadot-js caps fixed arrays at 2048 elements).
#[derive(Eq, PartialEq, Clone, Encode, Decode, MaxEncodedLen, RuntimeDebug, TypeInfo)]
pub struct SlhDsa128sSignature(pub [u64; 982]);

impl SlhDsa128sSignature {
    /// Wraps raw signature bytes as little-endian u64 words.
    pub fn from_bytes(bytes: [u8; 7856]) -> Self {
        let (chunks, _) = bytes.as_chunks::<8>();
        Self(core::array::from_fn(|i| u64::from_le_bytes(chunks[i])))
    }

    /// Converts little-endian u64 words into raw signature bytes.
    fn to_bytes(&self) -> [u8; 7856] {
        core::array::from_fn(|i| self.0[i / 8].to_le_bytes()[i % 8])
    }
}

/// Wrapper type over an SLH-DSA-SHA2-128s public key.
#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Encode, Decode, RuntimeDebug, TypeInfo)]
pub struct SlhDsa128sSigner(pub [u8; 32]);

impl IdentifyAccount for SlhDsa128sSigner {
    type AccountId = AccountId32;
    fn into_account(self) -> AccountId32 {
        self.0.into()
    }
}

impl Verify for SlhDsa128sSignature {
    type Signer = SlhDsa128sSigner;
    fn verify<L: Lazy<[u8]>>(&self, mut msg: L, signer: &AccountId32) -> bool {
        let Ok(signature) = Signature::<Sha2_128s>::try_from(&self.to_bytes()[..]) else {
            return false;
        };

        let Ok(verifying_key) = VerifyingKey::<Sha2_128s>::try_from(signer.as_ref()) else {
            return false;
        };

        verifying_key.verify(msg.get(), &signature).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use slh_dsa::signature::{Keypair, Signer};
    use slh_dsa::SigningKey;

    use super::*;

    #[test]
    fn we_can_identify_account_id() {
        let key = SigningKey::<Sha2_128s>::slh_keygen_internal(&[1; 16], &[1; 16], &[1; 16]);

        let verifying_key = key.verifying_key().to_bytes();

        let signer = SlhDsa128sSigner(verifying_key.into());

        let expected_account_id = AccountId32::new(verifying_key.into());

        assert_eq!(signer.into_account(), expected_account_id)
    }

    fn valid_verification_input() -> (SlhDsa128sSignature, Vec<u8>, AccountId32) {
        let signer = SigningKey::<Sha2_128s>::slh_keygen_internal(&[1; 16], &[1; 16], &[1; 16]);
        let message = b"Hello World!";

        let verifying_key = signer.verifying_key().to_bytes();

        let account_id = AccountId32::new(verifying_key.into());

        let signature = signer.sign(message);

        let slh_dsa_128s_signature = SlhDsa128sSignature::from_bytes(signature.to_bytes().into());

        (slh_dsa_128s_signature, message.to_vec(), account_id)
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
        let (_, message, account_id) = valid_verification_input();

        let other_signer =
            SigningKey::<Sha2_128s>::slh_keygen_internal(&[2; 16], &[2; 16], &[2; 16]);
        let signature =
            SlhDsa128sSignature::from_bytes(other_signer.sign(&message).to_bytes().into());
        assert!(!signature.verify(&message[..], &account_id));
    }

    #[test]
    fn we_cannot_verify_malformed_signature() {
        let (mut signature, message, account_id) = valid_verification_input();

        signature.0 = [u64::MAX; 982];
        assert!(!signature.verify(&message[..], &account_id));
    }
}
