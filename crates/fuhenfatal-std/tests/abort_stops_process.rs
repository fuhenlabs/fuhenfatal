// SPDX-License-Identifier: Apache-2.0
//! The hosted backend, exercised through its **public API only**.
//!
//! Two things this proves and one it does not.
//!
//! - The re-exported contract is reachable from this crate alone, exactly as
//!   a consumer uses it: `fuhenfatal_std::abort_with::<A>` with no import of
//!   `fuhenfatal-core` anywhere in the test.
//! - The stop is real: on unix the call runs in a child process and the parent
//!   asserts the child was **killed by SIGABRT**, not exited cleanly — the
//!   difference between a stop that cannot be continued past and a return.
//!
//! What it does not prove: that the `AbortReason` code survives the stop. This
//! backend documents that it cannot carry it — `std::process::abort()` takes no
//! payload — and the contract writes that obligation as *should* precisely so a
//! backend may say so. A platform that can carry the code has its own backend.

#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::process::Command;

use fuhenfatal_std::{Abort, AbortReason, abort_with, blocks};

/// The marker the parent sets so the re-executed child runs the stop.
const RUN_STOP: &str = "FUHENFATAL_STD_RUN_STOP";

/// The test the parent runs inside the child; it never returns.
const STOP_TEST: &str = "the_stop_never_returns";

/// A backend that records the reason and unwinds, like the contract test of the
/// `-core` crate: the observable middle of a `-> !` signature.
struct RecordingAbort;

impl Abort for RecordingAbort {
    fn abort(_reason: AbortReason) -> ! {
        panic!("recording backend: the dispatch was reached, unwinding on purpose");
    }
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

#[test]
fn the_backend_impls_the_trait_without_wrapping_it() {
    // A type check the compiler performs: `StdAbort` satisfies the contract and
    // `abort` specialises `abort_with` to it.
    fn takes_backend<A: Abort>(_: A) {}
    takes_backend(fuhenfatal_std::StdAbort);
    let _ = fuhenfatal_std::abort as fn(AbortReason) -> !;
}

/// Unwinding again: compiled out on the wasm family, where a panic aborts the
/// instance and there is nothing to catch.
#[cfg(not(target_os = "wasi"))]
#[test]
fn abort_with_dispatches_through_the_re_export() {
    let outcome = std::panic::catch_unwind(|| {
        abort_with::<RecordingAbort>(AbortReason::AllocCorruptHeader);
    });
    assert!(
        outcome.is_err(),
        "the recording backend unwinds once the dispatch reaches it"
    );
}

/// The emulator that runs this binary, when the host cannot execute it alone.
///
/// Under qemu-user the test binary belongs to another architecture, so the
/// child it re-executes has to go through the same emulator. The runner of the
/// plan exports it; on a native host the variable is absent and the child runs
/// directly, which is the ordinary case.
#[cfg(unix)]
fn emulator() -> Option<std::ffi::OsString> {
    std::env::var_os("FUHENFATAL_QEMU_USER")
}

#[test]
#[cfg(unix)]
fn the_stop_kills_the_process_with_sigabrt() {
    let exe = std::env::current_exe().expect("the child re-exec needs this test binary's path");
    let mut command = match emulator() {
        Some(qemu) => {
            let mut command = Command::new(qemu);
            command.arg(&exe);
            command
        }
        None => Command::new(&exe),
    };
    let child = command
        .args(["--exact", STOP_TEST, "--test-threads=1"])
        .env(RUN_STOP, "1")
        .output()
        .expect("this test binary is re-executable for the child run");
    let status = child.status;

    assert!(
        !status.success(),
        "the stop returned or exited cleanly; a stop that can be continued past is not a stop"
    );

    // Android's bionic libc routes a fatal signal through debuggerd, and under
    // qemu-user debuggerd cannot spawn its dispatch thread (measured: "failed to
    // spawn debuggerd dispatch thread: Invalid argument"), so SIGABRT is reported
    // as a plain exit status 1. The stop is real there — the child never reached
    // a test result — but the POSIX signal is not observable.
    #[cfg(target_os = "android")]
    assert!(
        !String::from_utf8_lossy(&child.stdout).contains("test result:"),
        "the child reached a test result, so the stop did not stop it before completion; it said {}",
        String::from_utf8_lossy(&child.stderr)
    );

    #[cfg(not(target_os = "android"))]
    assert_eq!(
        status.signal(),
        Some(6),
        "the child had to die from SIGABRT, the hosted abort; its status was {status:?} and it said {}",
        String::from_utf8_lossy(&child.stderr)
    );
}

/// Windows only: the wasm family has no process model at all, so neither the
/// signal nor the child exists there, and the case is compiled out rather than
/// failed on an impossibility.
#[test]
#[cfg(all(not(unix), not(target_family = "wasm")))]
fn the_stop_ends_the_child_without_success() {
    // Windows has no signal to observe and this crate documents that it carries
    // no payload there either; the honest assertion without a signal is that the
    // child did not exit successfully.
    let exe = std::env::current_exe().expect("the child re-exec needs this test binary's path");
    let child = Command::new(exe)
        .args(["--exact", STOP_TEST, "--test-threads=1"])
        .env(RUN_STOP, "1")
        .output()
        .expect("this test binary is re-executable for the child run");
    assert!(
        !child.status.success(),
        "the stop returned or exited cleanly; its status was {:?}",
        child.status
    );
}

/// The child: run the hosted stop and never come back.
///
/// Without the marker this is a no-op, so the test is harmless when the harness
/// runs it as part of the ordinary suite.
#[test]
fn the_stop_never_returns() {
    if std::env::var_os(RUN_STOP).is_none() {
        return;
    }
    fuhenfatal_std::abort(fuhenfatal_std::AbortReason::Unspecified)
}
