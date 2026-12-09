//! Setup code for [`super::command`] which would otherwise bloat that module.
//!
//! Should only be used for benchmarking as it may break in other contexts.

use std::sync::Arc;
use std::time::Duration;

use multi_signature::SlhDsa128sKeyring;
use polkadot_sdk::sc_cli::Result;
use polkadot_sdk::sc_client_api::BlockBackend;
use polkadot_sdk::sp_core::Encode;
use polkadot_sdk::sp_inherents::{InherentData, InherentDataProvider};
use polkadot_sdk::sp_keyring::Sr25519Keyring;
use polkadot_sdk::sp_runtime::{OpaqueExtrinsic, SaturatedConversion};
use polkadot_sdk::{
    frame_benchmarking_cli,
    frame_system,
    pallet_transaction_payment,
    sp_runtime,
    sp_timestamp,
};
use runtime::{AccountId, Balance, BalancesCall, SystemCall};
use sxt_runtime as runtime;

use crate::service::FullClient;

/// Signature scheme used to sign the extrinsics built for benchmarking.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum BenchmarkSignature {
    /// Sr25519, the scheme used by the stock substrate benchmarks.
    #[default]
    Sr25519,
    /// Post-quantum SLH-DSA-SHA2-128s.
    SlhDsa128s,
}

impl BenchmarkSignature {
    fn bob_account_id(self) -> AccountId {
        match self {
            Self::Sr25519 => Sr25519Keyring::Bob.to_account_id(),
            Self::SlhDsa128s => SlhDsa128sKeyring::Bob.to_account_id(),
        }
    }

    fn sign_as_bob(self, payload: &[u8]) -> runtime::Signature {
        match self {
            Self::Sr25519 => runtime::Signature::Sr25519(Sr25519Keyring::Bob.sign(payload)),
            Self::SlhDsa128s => {
                runtime::Signature::SlhDsa128s(Box::new(SlhDsa128sKeyring::Bob.sign(payload)))
            }
        }
    }
}

/// Generates extrinsics for the `benchmark overhead` command.
///
/// Note: Should only be used for benchmarking.
pub struct RemarkBuilder {
    client: Arc<FullClient>,
    signature: BenchmarkSignature,
}

impl RemarkBuilder {
    /// Creates a new [`Self`] from the given client, signing with the given scheme.
    pub fn new(client: Arc<FullClient>, signature: BenchmarkSignature) -> Self {
        Self { client, signature }
    }
}

impl frame_benchmarking_cli::ExtrinsicBuilder for RemarkBuilder {
    fn pallet(&self) -> &str {
        "system"
    }

    fn extrinsic(&self) -> &str {
        "remark"
    }

    fn build(&self, nonce: u32) -> std::result::Result<OpaqueExtrinsic, &'static str> {
        let acc = self.signature;
        let extrinsic: OpaqueExtrinsic = create_benchmark_extrinsic(
            self.client.as_ref(),
            acc,
            SystemCall::remark { remark: vec![] }.into(),
            nonce,
        )
        .into();

        Ok(extrinsic)
    }
}

/// Generates `Balances::TransferKeepAlive` extrinsics for the benchmarks.
///
/// Note: Should only be used for benchmarking.
pub struct TransferKeepAliveBuilder {
    client: Arc<FullClient>,
    dest: AccountId,
    value: Balance,
}

impl TransferKeepAliveBuilder {
    /// Creates a new [`Self`] from the given client.
    pub fn new(client: Arc<FullClient>, dest: AccountId, value: Balance) -> Self {
        Self {
            client,
            dest,
            value,
        }
    }
}

impl frame_benchmarking_cli::ExtrinsicBuilder for TransferKeepAliveBuilder {
    fn pallet(&self) -> &str {
        "balances"
    }

    fn extrinsic(&self) -> &str {
        "transfer_keep_alive"
    }

    fn build(&self, nonce: u32) -> std::result::Result<OpaqueExtrinsic, &'static str> {
        let acc = BenchmarkSignature::Sr25519;
        let extrinsic: OpaqueExtrinsic = create_benchmark_extrinsic(
            self.client.as_ref(),
            acc,
            BalancesCall::transfer_keep_alive {
                dest: self.dest.clone().into(),
                value: self.value,
            }
            .into(),
            nonce,
        )
        .into();

        Ok(extrinsic)
    }
}

/// Create a transaction using the given `call`.
///
/// Note: Should only be used for benchmarking.
pub fn create_benchmark_extrinsic(
    client: &FullClient,
    sender: BenchmarkSignature,
    call: runtime::RuntimeCall,
    nonce: u32,
) -> runtime::UncheckedExtrinsic {
    let genesis_hash = client
        .block_hash(0)
        .ok()
        .flatten()
        .expect("Genesis block exists; qed");
    let best_hash = client.chain_info().best_hash;
    let best_block = client.chain_info().best_number;

    let period = runtime::BlockHashCount::get()
        .checked_next_power_of_two()
        .map(|c| c / 2)
        .unwrap_or(2) as u64;
    let extra: runtime::SignedExtra = (
        frame_system::CheckNonZeroSender::<runtime::Runtime>::new(),
        frame_system::CheckSpecVersion::<runtime::Runtime>::new(),
        frame_system::CheckTxVersion::<runtime::Runtime>::new(),
        frame_system::CheckGenesis::<runtime::Runtime>::new(),
        frame_system::CheckEra::<runtime::Runtime>::from(sp_runtime::generic::Era::mortal(
            period,
            best_block.saturated_into(),
        )),
        frame_system::CheckNonce::<runtime::Runtime>::from(nonce),
        frame_system::CheckWeight::<runtime::Runtime>::new(),
        pallet_transaction_payment::ChargeTransactionPayment::<runtime::Runtime>::from(0),
    );

    let raw_payload = runtime::SignedPayload::from_raw(
        call.clone(),
        extra.clone(),
        (
            (),
            runtime::VERSION.spec_version,
            runtime::VERSION.transaction_version,
            genesis_hash,
            best_hash,
            (),
            (),
            (),
        ),
    );
    let signature = raw_payload.using_encoded(|e| sender.sign_as_bob(e));

    runtime::UncheckedExtrinsic::new_signed(call, sender.bob_account_id().into(), signature, extra)
}

/// Generates inherent data for the `benchmark overhead` command.
///
/// Note: Should only be used for benchmarking.
#[expect(
    clippy::result_large_err,
    reason = "sc_cli::Error is from substrate and cannot be modified"
)]
pub fn inherent_benchmark_data() -> Result<InherentData> {
    let mut inherent_data = InherentData::new();
    let d = Duration::from_millis(0);
    let timestamp = sp_timestamp::InherentDataProvider::new(d.into());

    futures::executor::block_on(timestamp.provide_inherent_data(&mut inherent_data))
        .map_err(|e| format!("creating inherent data: {:?}", e))?;
    Ok(inherent_data)
}
