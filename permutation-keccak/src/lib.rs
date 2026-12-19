//! Keccak-f and [keccak-p] permutations in the [`crypto-permutation`]
//! framework.
//!
//! `Keccak-p: Permutation`
//!
//! Uses the RustCrypto [`keccak` crate] internally for the actual permutation
//! invocation.
//!
//! [`crypto-permutation`]: https://crates.io/crates/crypto-permutation
//! [`keccak` crate]: https://crates.io/crates/keccak
//! [keccak-p]: https://keccak.team/keccakp.html

#![no_std]
#![allow(clippy::needless_lifetimes)]

use crypto_permutation::{Permutation, PermutationState};

mod state;
pub use state::KeccakState1600;

/// Keccak-f\[1600\] permutation (i.e. full 24 rounds Keccak-p).
pub type KeccakF1600 = KeccakP1600<24>;

/// Keccak-\[1600, ROUNDS\] permutation (i.e. `ROUNDS` rounds Keccak-p).
/// `ROUNDS` can be at most 24.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeccakP1600<const ROUNDS: usize> {
    backend: keccak::Keccak,
}

impl<const ROUNDS: usize> KeccakP1600<ROUNDS> {
    const _ROUNDS_CHECK: () = {
        assert!(ROUNDS > 0);
        assert!(ROUNDS <= 24);
    };

    pub fn new() -> Self {
        Self::default()
    }
}

impl<const ROUNDS: usize> Permutation for KeccakP1600<ROUNDS> {
    type State = KeccakState1600;

    fn apply(self, state: &mut Self::State) {
        self.backend
            .with_p1600::<ROUNDS>(|p1600| p1600(state.get_state_mut()));
    }
}
