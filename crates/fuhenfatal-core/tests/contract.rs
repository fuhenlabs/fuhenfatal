// SPDX-License-Identifier: Apache-2.0
//! The contract of the crate, exercised through its **public API only**.
//!
//! What this proves: the abort-code map is the one this contract reserves, the
//! numeric codes that survive in a fault report are the ones the enum declares,
//! and `abort_with` dispatches to the backend type the consumer names — no
//! lookup, no global, no fallback path.
//!
//! What this does not prove: that any platform stops the process. That is the
//! backend's business and its evidence is per target: `fuhenfatal-std` on a
//! host, `fuhenfatal-abort` on bare metal, each recorded in the platform
//! register of its crate. A `-> !` function cannot be observed returning, so the
//! dispatch case runs the call with a recording backend that stores the reason
//! and then unwinds, and the test catches the unwind.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU32, Ordering};

use fuhenfatal_core::{Abort, AbortReason, abort_with, blocks};

/// A backend that records what it was asked to stop for and then unwinds.
///
/// It exists so the dispatch can be observed: the trait's `!` return means a
/// backend that returned quietly would prove nothing, and one that stopped the
/// process would end the test run. Recording and unwinding is the observable
/// middle, and the unwind itself is caught by the caller.
///
/// One recorder per case, each with its own state: the tests run in parallel
/// threads, and a single shared counter is a race between them — the reason of
/// one case is not the reason of another.
macro_rules! recorder {
    ($name:ident, $state:ident) => {
        struct $name;
        static $state: AtomicU32 = AtomicU32::new(u32::MAX);
        impl Abort for $name {
            fn abort(reason: AbortReason) -> ! {
                $state.store(reason.code(), Ordering::SeqCst);
                panic!("recording backend: the reason is stored, unwinding on purpose");
            }
        }
        impl $name {
            fn recorded() -> u32 {
                $state.load(Ordering::SeqCst)
            }
        }
    };
}

recorder!(RecordingPoolExhausted, RECORDED_POOL_EXHAUSTED);
recorder!(RecordingDefault, RECORDED_DEFAULT);

/// Runs `f` and returns whether it panicked.
///
/// It deliberately does NOT swap the panic hook: the tests run in parallel
/// threads, and a hook taken by one is another's to restore — the swap is a
/// race, and the recording backend's message is honest output anyway.
fn panicked(f: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(f)).is_err()
}

#[test]
fn the_thousand_wide_blocks_are_the_reserved_map() {
    assert_eq!(blocks::CORE, 0, "the primitive's own block starts at zero");
    assert_eq!(
        blocks::ALLOC,
        1000,
        "the allocation family takes the first thousand"
    );
    assert_eq!(
        blocks::BUS,
        2000,
        "the bus family takes the second thousand"
    );
    assert_eq!(
        blocks::EXEC,
        3000,
        "the execution family takes the third thousand"
    );
    assert_eq!(
        blocks::UNASSIGNED,
        9000,
        "the first unassigned code stays at the top"
    );
}

#[test]
fn the_known_reasons_carry_the_codes_the_map_declares() {
    assert_eq!(AbortReason::Unspecified.code(), blocks::CORE);
    assert_eq!(AbortReason::AllocPoolExhausted.code(), blocks::ALLOC);
    assert_eq!(AbortReason::AllocCorruptHeader.code(), blocks::ALLOC + 1);
}

#[test]
fn the_code_is_a_compile_time_constant() {
    // A `const fn` the map can rely on: the code must exist in a fault report
    // before any runtime exists to compute it.
    const UNSPECIFIED: u32 = AbortReason::Unspecified.code();
    assert_eq!(UNSPECIFIED, 0);
}

#[test]
fn no_two_reasons_share_a_code() {
    let known = [
        AbortReason::Unspecified.code(),
        AbortReason::AllocPoolExhausted.code(),
        AbortReason::AllocCorruptHeader.code(),
    ];
    for (index, code) in known.iter().enumerate() {
        assert!(
            !known[..index].contains(code),
            "code {code} is declared twice in the map"
        );
    }
}

/// The dispatch needs unwinding: this target family has none, so the case does
/// not fit here and the count on wasm is the data map's, smaller and honest.
#[cfg(not(target_os = "wasi"))]
#[test]
fn abort_with_dispatches_to_the_named_backend() {
    let before = RecordingPoolExhausted::recorded();
    let unwound =
        panicked(|| abort_with::<RecordingPoolExhausted>(AbortReason::AllocPoolExhausted));
    assert!(
        unwound,
        "the recording backend unwinds after storing the reason"
    );
    assert_ne!(
        RecordingPoolExhausted::recorded(),
        before,
        "the dispatch reached the backend"
    );
    assert_eq!(
        RecordingPoolExhausted::recorded(),
        blocks::ALLOC,
        "the reason the consumer named is the one the backend read"
    );
}

#[cfg(not(target_os = "wasi"))]
#[test]
fn a_backend_that_reads_nothing_specific_still_receives_the_default() {
    let unwound = panicked(|| abort_with::<RecordingDefault>(AbortReason::Unspecified));
    assert!(
        unwound,
        "the recording backend unwinds after storing the reason"
    );
    assert_eq!(
        RecordingDefault::recorded(),
        blocks::CORE,
        "the default reason keeps its code through the dispatch"
    );
}
