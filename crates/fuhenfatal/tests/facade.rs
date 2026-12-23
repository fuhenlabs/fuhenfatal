// SPDX-License-Identifier: Apache-2.0
//! Public consumption tests for the fuhenfatal facade.
//!
//! Every case imports the facade, never a backend crate directly. The two
//! stop paths run in a child process where the host supports that, so a direct
//! `abort` re-export is observed rather than merely type-checked.

use fuhenfatal::{Abort, AbortReason, abort_with, blocks};

/// A backend owned by the consumer, proving that the empty default is useful
/// without either bundled implementation.
struct ConsumerAbort;

impl Abort for ConsumerAbort {
    fn abort(_reason: AbortReason) -> ! {
        panic!("the consumer's own backend was reached");
    }
}

#[test]
fn the_contract_is_available_with_no_backend_selected() {
    assert_eq!(blocks::CORE, 0);
    assert_eq!(blocks::ALLOC, 1000);
    assert_eq!(AbortReason::Unspecified.code(), blocks::CORE);
    assert_eq!(AbortReason::AllocPoolExhausted.code(), blocks::ALLOC);
    fn accepts_backend<A: Abort>(_: A) {}
    accepts_backend(ConsumerAbort);
}

/// The wasm family has no unwinding to catch, so this case is hosted-only.
#[cfg(not(target_family = "wasm"))]
#[test]
fn abort_with_dispatches_to_the_consumers_backend() {
    let result = std::panic::catch_unwind(|| {
        abort_with::<ConsumerAbort>(AbortReason::AllocCorruptHeader);
    });
    assert!(result.is_err(), "the consumer's backend must be reached");
}

#[cfg(feature = "std")]
mod hosted {
    use super::AbortReason;

    #[test]
    fn std_backend_and_direct_abort_are_reexported() {
        fn accepts_backend<A: fuhenfatal::Abort>(_: A) {}
        accepts_backend(fuhenfatal::StdAbort);
        let _ = fuhenfatal::abort as fn(AbortReason) -> !;
    }

    #[cfg(all(unix, not(target_family = "wasm")))]
    #[test]
    fn direct_std_abort_kills_the_child_with_sigabrt() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::Command;

        let child = Command::new(std::env::current_exe().expect("test binary path"))
            .args([
                "--exact",
                "hosted::direct_std_abort_never_returns",
                "--test-threads=1",
            ])
            .env("FUHENFATAL_FACADE_RUN_STD_ABORT", "1")
            .output()
            .expect("the facade test binary is re-executable");
        assert!(!child.status.success());
        assert_eq!(child.status.signal(), Some(6), "status: {:?}", child.status);
    }

    #[test]
    fn direct_std_abort_never_returns() {
        if std::env::var_os("FUHENFATAL_FACADE_RUN_STD_ABORT").is_some() {
            fuhenfatal::abort(AbortReason::Unspecified);
        }
    }
}

#[cfg(feature = "baremetal")]
mod baremetal {
    use super::AbortReason;

    #[test]
    fn trap_backend_and_direct_abort_are_reexported() {
        fn accepts_backend<A: fuhenfatal::Abort>(_: A) {}
        accepts_backend(fuhenfatal::TrapAbort);
        let _ = fuhenfatal::abort as fn(AbortReason) -> !;
    }

    #[cfg(all(unix, not(target_family = "wasm")))]
    const EXPECTED_SIGNAL: i32 = if cfg!(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "s390x"
    )) {
        4
    } else {
        5
    };

    #[cfg(all(unix, not(target_family = "wasm")))]
    #[test]
    fn direct_trap_abort_kills_the_child_with_the_platform_trap() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::Command;

        let child = Command::new(std::env::current_exe().expect("test binary path"))
            .args([
                "--exact",
                "baremetal::direct_trap_abort_never_returns",
                "--test-threads=1",
            ])
            .env("FUHENFATAL_FACADE_RUN_TRAP_ABORT", "1")
            .output()
            .expect("the facade test binary is re-executable");
        assert!(!child.status.success());
        assert_eq!(
            child.status.signal(),
            Some(EXPECTED_SIGNAL),
            "status: {:?}",
            child.status
        );
    }

    #[test]
    fn direct_trap_abort_never_returns() {
        if std::env::var_os("FUHENFATAL_FACADE_RUN_TRAP_ABORT").is_some() {
            fuhenfatal::abort(AbortReason::Unspecified);
        }
    }
}
