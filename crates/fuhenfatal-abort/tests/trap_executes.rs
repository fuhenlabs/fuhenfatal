// SPDX-License-Identifier: Apache-2.0
//! The trap instruction, **executed** instead of assumed: the abort call is run
//! in a child process, and the parent asserts the child died from this
//! architecture's fault instead of returning.
//!
//! # What this proves
//!
//! What a compile cannot: that the instruction is reachable through the public
//! API, and that the CPU refuses to continue past it — the process is killed by a
//! signal, so no code after the call ever runs and there is no fallback path.
//!
//! # What this does not prove
//!
//! It runs on the **host**, so it exercises this build's `target_arch` with the
//! host's process model. Bare metal has no process to be killed and no signal to
//! observe: there the evidence is the platform trap itself, taken by the
//! emulator or by the board.
//!
//! # Why a child process
//!
//! The call never returns by design, so it cannot be asserted in the same process
//! that observes the result: the parent re-executes this test binary, asks it for
//! the single test that runs the trap, and inspects how that child ended.

#![cfg(all(
    unix,
    any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "riscv32",
        target_arch = "riscv64",
        target_arch = "loongarch64",
        target_arch = "powerpc64",
        target_arch = "s390x",
    )
))]

use std::os::unix::process::ExitStatusExt;
use std::process::Command;

/// Tells the re-executed child to run the trap.
const RUN_TRAP: &str = "FUHENFATAL_ABORT_RUN_TRAP";

/// The test the parent runs in the child; it never returns.
const TRAP_TEST: &str = "trap_never_returns";

/// The fault the trap must raise, as its POSIX signal number.
///
/// `SIGILL` for the undefined-instruction and specification-fault encodings
/// (`ud2` on x86_64 and x86, `udf #0` on aarch64 and arm, `trap2` on s390x);
/// `SIGTRAP` for the breakpoint-style traps (`ebreak` on RISC-V, `break 0` on
/// loongarch64 and `trap` on powerpc64). Every number here was measured by
/// running the instruction under the target's emulator, not inferred from the
/// architecture manual.
#[cfg(all(
    not(target_os = "android"),
    any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "s390x",
    )
))]
const TRAP_SIGNAL: i32 = 4;

/// The fault the trap must raise, as its POSIX signal number.
#[cfg(all(
    not(target_os = "android"),
    any(
        target_arch = "riscv32",
        target_arch = "riscv64",
        target_arch = "loongarch64",
        target_arch = "powerpc64",
    )
))]
const TRAP_SIGNAL: i32 = 5;

/// The emulator that runs this binary, when the host cannot execute it alone.
///
/// Under qemu-user the test binary belongs to another architecture, so the
/// child it re-executes has to go through the same emulator. The runner of the
/// plan exports it; on a native host the variable is absent and the child runs
/// directly, which is the ordinary case.
fn emulator() -> Option<std::ffi::OsString> {
    std::env::var_os("FUHENFATAL_QEMU_USER")
}

#[test]
fn the_trap_kills_the_process() {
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
        .args(["--exact", TRAP_TEST, "--test-threads=1"])
        .env(RUN_TRAP, "1")
        .output()
        .expect("this test binary is re-executable for the child run");
    let status = child.status;

    assert!(
        !status.success(),
        "the abort returned or exited cleanly instead of faulting; a stop that can be continued past is not a stop"
    );

    // Android's bionic libc routes a fatal signal through debuggerd, and under
    // qemu-user debuggerd cannot spawn its dispatch thread (measured: "failed to
    // spawn debuggerd dispatch thread: Invalid argument"), so the fault that the
    // child did raise is reported as a plain exit status 1 instead of a signal.
    // The stop is real there — the child never reached a test result — but the
    // POSIX signal is not observable, which is the same situation the hosted
    // Windows case of the -std crate already documents.
    #[cfg(target_os = "android")]
    assert!(
        !String::from_utf8_lossy(&child.stdout).contains("test result:"),
        "the child reached a test result, so the abort did not stop it before completion; it said {}",
        String::from_utf8_lossy(&child.stderr)
    );

    #[cfg(not(target_os = "android"))]
    assert_eq!(
        status.signal(),
        Some(TRAP_SIGNAL),
        "the child had to die from this architecture's fault; its status was {status:?} and it said {}",
        String::from_utf8_lossy(&child.stderr)
    );
}

/// The child: run the abort and never come back.
///
/// Without the marker this is a no-op, so the test is harmless when the harness
/// runs it as part of the ordinary suite.
#[test]
fn trap_never_returns() {
    if std::env::var_os(RUN_TRAP).is_none() {
        return;
    }
    fuhenfatal_abort::abort(fuhenfatal_abort::AbortReason::Unspecified)
}
