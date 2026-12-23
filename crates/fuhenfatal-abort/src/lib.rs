// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
// fuhenfatal/crates/fuhenfatal-abort/src/lib.rs
//! `fuhenfatal-abort` — the **bare-metal abort backend**: the trap
//! instruction of the architecture this build targets.
//!
//! # Why this is one crate and not one crate per architecture
//!
//! Every architecture here implements the *same* contract ([`Abort`]) and exposes
//! the *same* API; the only thing that changes is which instruction the core
//! executes. A **crate** is what has its own contract, its own public API or an
//! independent life; a **feature** is a compilation mode of the same contract.
//! Nothing in this set has an independent life — the `x86_64` trap is never used
//! *from* an `aarch64` build, and no consumer chooses an architecture, the target
//! does. So it is **one crate with `cfg`**, and per-architecture crates would be
//! ten members that differ by one instruction or safe intrinsic.
//!
//! # The instructions, measured before being written down
//!
//! | `target_arch` | instruction | why that one |
//! |---|---|---|
//! | `x86_64` | `ud2` | architecturally undefined: the CPU faults (`#UD`) |
//! | `x86` | `ud2` | the same `0F 0B` encoding is undefined in 32-bit mode; executed |
//! | `aarch64` | `udf #0` | permanently undefined encoding (not a breakpoint) |
//! | `arm` | `udf #0` | measured on both ARMv6-M and ARMv7E-M; see the note below |
//! | `riscv32`, `riscv64` | `ebreak` | the approved instruction; `unimp` measured too — see below |
//! | `loongarch64` | `break 0` | breakpoint exception (`BRK`); executed |
//! | `powerpc64` | `trap` | the `tw 31,0,0` alias; executed |
//! | `s390x` | `trap2` | encodes `01 FF`; executed |
//! | `wasm32` | `core::arch::wasm32::unreachable()` | no inline assembly at all: `core` exposes it as a safe function, so this path has no `unsafe` |
//!
//! Alternatives that were measured and **not** chosen, so a later change is a
//! one-line edit rather than a new round of cross-compiling: `brk #0` (AArch64)
//! and `bkpt #0` (ARM) also assemble, but they raise a *breakpoint*, which a
//! debugger can in principle carry past; `ebreak` on RISC-V has that same
//! character and `unimp` (illegal instruction) is the stricter alternative — the
//! approved design says `ebreak`, so that is what runs, and the difference is
//! recorded rather than hidden. Nothing in the table above was written before it
//! was compiled for its target: every assembly instruction, and every alternative
//! named here, was assembled with this crate's own build command for that target;
//! the `wasm32` row uses the safe intrinsic `core::arch::wasm32::unreachable()`.
//! The four later rows needed no alternative — `ud2`, `break 0`, `trap` and `trap2`
//! assembled on the first try — and each one was also **executed**: a static
//! `-nostdlib` `_start` holding only that instruction was run under `qemu-i386`,
//! `qemu-loongarch64`, `qemu-ppc64le` and `qemu-s390x`, where the process died
//! from `SIGILL` (x86 and s390x) or `SIGTRAP` (loongarch64 and powerpc64)
//! instead of returning.
//!
//! An architecture outside that set stops the build with a named
//! `compile_error!` below, instead of failing later with a cryptic assembler
//! message or — worse — silently compiling to nothing.
//!
//! **ARMv6-M, executed rather than inferred:** `udf #0` *assembles* for
//! `thumbv6m-none-eabi`, which is `target_arch = "arm"`, and it is the
//! permanently undefined encoding on ARMv6-M. That used to be an architectural
//! reading; it is now a measured one — the instruction is reached on an emulated
//! Cortex-M0 board (`qemu-system-arm -M microbit`), where the run reports the
//! undefined-instruction exception and never returns.
//!
//! # The code is not carried
//!
//! A trap takes no payload, so [`AbortReason`] is dropped here — the same
//! obligation `fuhenfatal-std` documents for `SIGABRT`. The contract writes it as
//! *should*, precisely so a backend may say it cannot. What this backend does
//! guarantee is the property the crate exists for: stopping needs no allocation,
//! no lock and no fallible call — it is one instruction.
//!
//! Hosted is a different question: on an OS the conventional stop is `SIGABRT`
//! (`fuhenfatal-std`), not a trap that would read as `SIGILL`. This crate is the
//! bare-metal half; the consumer names the one it wants.
//!
//! The assembly lives here and nowhere else: the portable contract stays free of
//! `unsafe`, so the stop instruction belongs to a backend, never to the contract.
//!
//! The core's API is re-exported below, so a consumer never adds the `-core`
//! crate to its own manifest: this backend is the entry point it depends on.

#![no_std]
#![deny(missing_docs)]

pub use fuhenfatal_core::*;

// This crate's own feature catalogue: it declares no capability, and saying so
// rather than leaving it implicit is what the catalogue checks rest on. It
// shadows the catalogue the glob above re-exports from the contract, which is
// the point: the table that describes this crate is this crate's.
pub mod features_catalog;

// One list, used twice: here for the diagnostic, and in `trap` for the last
// arm of the `cfg` chain. Written out instead of hidden behind a `cfg` alias
// because a reader has to be able to see, in one place, which architectures this
// crate claims.
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "aarch64",
    target_arch = "arm",
    target_arch = "riscv32",
    target_arch = "riscv64",
    target_arch = "loongarch64",
    target_arch = "powerpc64",
    target_arch = "s390x",
    target_arch = "wasm32",
)))]
compile_error!(
    "`fuhenfatal-abort` knows the trap of x86_64, x86, aarch64, arm, riscv32, riscv64, \
     loongarch64, powerpc64, s390x and wasm32; this target is none of them, so there \
     is no instruction to execute. Measure this architecture's trap — assembling it \
     for its target counts as measuring — and add it to `trap`, next to the arms \
     already there."
);

/// The bare-metal backend: stop the process with this architecture's trap.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrapAbort;

impl Abort for TrapAbort {
    /// Executes the trap instruction of the architecture being compiled.
    ///
    /// The `reason` code is not carried: see the module documentation.
    fn abort(_reason: AbortReason) -> ! {
        trap()
    }
}

/// Stop the process on bare metal: [`abort_with`] specialised to [`TrapAbort`].
pub fn abort(reason: AbortReason) -> ! {
    abort_with::<TrapAbort>(reason)
}

/// Executes the trap instruction of the architecture this build targets.
///
/// Selecting by `#[cfg]` on the *target* — never by a feature — is deliberate: an
/// architecture is not a compilation mode a consumer picks, and a feature would
/// let a manifest switch a build to another architecture's instruction.
#[inline(always)]
fn trap() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: `ud2` is architecturally undefined: the CPU faults instead of continuing, as `options(noreturn)` asserts.
        unsafe { core::arch::asm!("ud2", options(noreturn)) }
    }

    #[cfg(target_arch = "x86")]
    {
        // Measured: `0F 0B` under `qemu-i386` dies from `SIGILL`.
        // SAFETY: the same encoding is undefined in 32-bit mode: the CPU faults instead of continuing (`options(noreturn)`).
        unsafe { core::arch::asm!("ud2", options(noreturn)) }
    }

    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: `udf #0` is permanently undefined: the core takes an undefined-instruction exception (`options(noreturn)`).
        unsafe { core::arch::asm!("udf #0", options(noreturn)) }
    }

    #[cfg(target_arch = "arm")]
    {
        // SAFETY: `udf #0` is permanently undefined on both measured ARM profiles: the core faults (`options(noreturn)`).
        unsafe { core::arch::asm!("udf #0", options(noreturn)) }
    }

    #[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
    {
        // SAFETY: `ebreak` raises a breakpoint exception: the core stops instead of continuing, as `options(noreturn)` asserts.
        unsafe { core::arch::asm!("ebreak", options(noreturn)) }
    }

    #[cfg(target_arch = "loongarch64")]
    {
        // Measured: `00 00 2A 00` under `qemu-loongarch64` dies from `SIGTRAP`.
        // SAFETY: `break 0` raises the breakpoint exception: the core stops instead of continuing (`options(noreturn)`).
        unsafe { core::arch::asm!("break 0", options(noreturn)) }
    }

    #[cfg(target_arch = "powerpc64")]
    {
        // Measured: `08 00 E0 7F` under `qemu-ppc64le` dies from `SIGTRAP`.
        // SAFETY: `trap` (`tw 31,0,0`) raises the trap exception: the core stops instead of continuing (`options(noreturn)`).
        unsafe { core::arch::asm!("trap", options(noreturn)) }
    }

    #[cfg(target_arch = "s390x")]
    {
        // Measured: `01 FF` under `qemu-s390x` dies from `SIGILL`.
        // SAFETY: `trap2` raises the specification exception: the core stops instead of continuing (`options(noreturn)`).
        unsafe { core::arch::asm!("trap2", options(noreturn)) }
    }

    #[cfg(target_arch = "wasm32")]
    {
        // No `unsafe` on this arm: `core` exposes `unreachable` as a safe function.
        core::arch::wasm32::unreachable()
    }

    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "arm",
        target_arch = "riscv32",
        target_arch = "riscv64",
        target_arch = "loongarch64",
        target_arch = "powerpc64",
        target_arch = "s390x",
        target_arch = "wasm32",
    )))]
    {
        // The crate-level `compile_error!` has already stopped this build with a
        // named diagnostic; this keeps the function well typed on an architecture
        // that has no trap here yet, instead of adding a second, cryptic error.
        loop {
            core::hint::spin_loop();
        }
    }
}
