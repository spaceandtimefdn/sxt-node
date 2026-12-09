//! THIS FILE WAS AUTO-GENERATED USING THE SUBSTRATE BENCHMARK CLI VERSION 43.0.0
//! DATE: 2026-12-09 (Y/M/D)
//! HOSTNAME: `jay-benchmark`, CPU: `AMD EPYC 7763 64-Core Processor`
//!
//! SHORT-NAME: `extrinsic`, LONG-NAME: `ExtrinsicBase`, RUNTIME: `Development`
//! WARMUPS: `10`, REPEAT: `100`
//! WEIGHT-PATH: `/tmp/w-slh-dsa128s`
//! WEIGHT-METRIC: `Average`, WEIGHT-MUL: `1.0`, WEIGHT-ADD: `0`

// Executed Command:
//   ./target/release/sxt-node
//   benchmark
//   overhead
//   --chain
//   dev
//   --base-path
//   /tmp/b-slh-dsa128s
//   --benchmark-signature
//   slh-dsa128s
//   --warmup
//   10
//   --repeat
//   100
//   --weight-path
//   /tmp/w-slh-dsa128s

use polkadot_sdk::frame_support::parameter_types;
use polkadot_sdk::frame_support::weights::constants::WEIGHT_REF_TIME_PER_NANOS;
use polkadot_sdk::frame_support::weights::Weight;

parameter_types! {
    /// Time to execute a NO-OP extrinsic, for example `System::remark`.
    /// Calculated by multiplying the *Average* with `1.0` and adding `0`.
    ///
    /// Stats nanoseconds:
    ///   Min, Max: 1_069_358, 1_110_498
    ///   Average:  1_081_993
    ///   Median:   1_077_668
    ///   Std-Dev:  10447.67
    ///
    /// Percentiles nanoseconds:
    ///   99th: 1_109_409
    ///   95th: 1_101_470
    ///   75th: 1_087_585
    pub const ExtrinsicBaseWeight: Weight =
        Weight::from_parts(WEIGHT_REF_TIME_PER_NANOS.saturating_mul(1_081_993), 0);
}

#[cfg(test)]
mod test_weights {
    use polkadot_sdk::frame_support::weights::constants;

    /// Checks that the weight exists and is sane.
    // NOTE: If this test fails but you are sure that the generated values are fine,
    // you can delete it.
    //
    // The upper bound is raised from the generated default of 1ms, since this weight is
    // benchmarked with SLH-DSA-SHA2-128s (FIPS 205) verification, which alone takes just over
    // 1ms. See `ExtrinsicBaseWeight`'s doc comment for the benchmark this value comes from.
    #[test]
    fn sane() {
        let w = super::ExtrinsicBaseWeight::get();

        // At least 10 µs.
        assert!(
            w.ref_time() >= 10u64 * constants::WEIGHT_REF_TIME_PER_MICROS,
            "Weight should be at least 10 µs."
        );
        // At most 5 ms.
        assert!(
            w.ref_time() <= 5u64 * constants::WEIGHT_REF_TIME_PER_MILLIS,
            "Weight should be at most 5 ms."
        );
    }
}
