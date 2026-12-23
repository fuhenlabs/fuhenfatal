// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
// fuhenfatal/crates/fuhenfatal-std/src/lib.rs
//! `fuhenfatal-std` — the **hosted** backend of the abort contract.
//!
//! Hosted means there is an operating system underneath, so the conventional
//! answer is `SIGABRT` through [`std::process::abort`] — **not** the trap
//! instruction, which is a bare-metal tool: executing `ud2` in a hosted process
//! would raise `SIGILL` and buy nothing.
//!
//! [`std::process::abort`] takes no payload, so the [`AbortReason`] code is
//! **dropped** on this backend. That is a property of hosted `SIGABRT`, not an
//! omission: when a platform can carry the code, its own backend does (a
//! bare-metal trap leaves it in a register). The contract documents the
//! obligation as "should", precisely so a backend may say it cannot.
//!
//! The core's API is re-exported here, so a consumer never adds the `-core` crate
//! to its own manifest: this backend is the entry point it depends on.

#![deny(missing_docs)]

pub use fuhenfatal_core::*;

// This crate's own feature catalogue: it declares no capability, and saying so
// rather than leaving it implicit is what the catalogue checks rest on. It
// shadows the catalogue the glob above re-exports from the contract, which is
// the point: the table that describes this crate is this crate's.
pub mod features_catalog;

/// The hosted backend: stop the process with `std::process::abort()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct StdAbort;

impl Abort for StdAbort {
    /// Stops the process by raising `SIGABRT`.
    ///
    /// The `reason` code is not carried: see the module documentation.
    fn abort(_reason: AbortReason) -> ! {
        std::process::abort()
    }
}

/// Stop the process on the host: [`abort_with`] specialised to [`StdAbort`].
pub fn abort(reason: AbortReason) -> ! {
    abort_with::<StdAbort>(reason)
}
