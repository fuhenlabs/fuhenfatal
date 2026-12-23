// SPDX-License-Identifier: Apache-2.0
//! The bare-metal backend's portability contract, exercised through its
//! **public API only**.
//!
//! Why this file exists next to `trap_executes.rs`: that test proves the trap
//! *executes*, and it needs a process to kill, so it is unix-only. This one
//! needs a process and no operating system, so it runs on every target that
//! carries `std` — host, Windows and WASI all report a real count instead of
//! zero. The targets without `std` (bare metal, wasm without an OS) run the
//! `baremetal` harness instead, which is `no_std` by construction.
//!
//! What it does not prove: that the instruction stops a CPU. That is the
//! evidence the bare-metal harness records per target in the crate's platform
//! register, where the emulator's exception log is the witness.

use fuhenfatal_abort::{Abort, AbortReason, TrapAbort, abort_with, blocks};

/// A backend that records nothing and unwinds, so the dispatch is observable
/// without ending the run: the observable middle of a `-> !` signature. This
/// crate has one dispatch case only, so no shared state is needed to keep two
/// cases from talking over each other.
struct RecordingAbort;

impl Abort for RecordingAbort {
    fn abort(_reason: AbortReason) -> ! {
        panic!("recording backend: the dispatch was reached, unwinding on purpose");
    }
}

#[test]
fn the_backend_satisfies_the_contract() {
    // A type check the compiler performs: `TrapAbort` is a backend of this
    // contract, so `abort_with::<TrapAbort>` compiles as the shim a consumer
    // calls. The call itself is never made here — this test has no CPU to stop.
    fn takes_backend<A: Abort>(_: A) {}
    takes_backend(TrapAbort);
    let _ = fuhenfatal_abort::abort as fn(AbortReason) -> !;
}

#[test]
fn the_re_exported_map_is_the_reserved_one() {
    assert_eq!(blocks::CORE, 0);
    assert_eq!(blocks::ALLOC, 1000);
    assert_eq!(blocks::BUS, 2000);
    assert_eq!(blocks::EXEC, 3000);
    assert_eq!(blocks::UNASSIGNED, 9000);
    assert_eq!(AbortReason::Unspecified.code(), blocks::CORE);
    assert_eq!(AbortReason::AllocPoolExhausted.code(), blocks::ALLOC);
    assert_eq!(AbortReason::AllocCorruptHeader.code(), blocks::ALLOC + 1);
}

/// Unwinding again: the dispatch case is compiled out on the wasm family, where
/// a panic aborts the instance and there is nothing to catch.
#[cfg(not(target_os = "wasi"))]
#[test]
fn abort_with_dispatches_through_the_re_export() {
    let outcome = std::panic::catch_unwind(|| {
        abort_with::<RecordingAbort>(AbortReason::AllocPoolExhausted);
    });
    assert!(
        outcome.is_err(),
        "the recording backend unwinds once the dispatch reaches it"
    );
}

#[test]
fn the_trap_is_selected_by_the_target_and_not_by_a_feature() {
    // A compile-time witness: `trap` is a private function chosen by
    // `cfg(target_arch)`, so the only way to reach another architecture's
    // instruction is to build for that architecture. There is no feature to
    // switch, and that is the point: an architecture is not a compilation mode a
    // consumer picks.
    let backend_is_unit = size_of::<TrapAbort>() == 0;
    assert!(
        backend_is_unit,
        "the backend carries no state: which instruction runs is the target's business"
    );
}
