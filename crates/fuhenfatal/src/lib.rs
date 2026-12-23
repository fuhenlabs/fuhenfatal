// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
//! `fuhenfatal` — the public entry point of the allocation-free abort contract.
//!
//! The shared contract is always available, including with `default = []`.
//! A consumer with its own runtime implements [`Abort`] and calls
//! [`abort_with`]; no backend is selected for it.
//!
//! # Explicit backend selection
//!
//! - `std` adds `StdAbort` and the direct `abort` function backed by
//!   `std::process::abort()`.
//! - `baremetal` adds `TrapAbort` and the direct `abort` function backed by
//!   the trap instruction measured for the compilation target.
//!
//! The two features are mutually exclusive because the direct function would
//! otherwise be ambiguous. No feature selects a backend through `target_os`,
//! and no implementation, unsafe block or assembly instruction is duplicated
//! here: those live in the backend crates.
#![no_std]
#![deny(missing_docs)]

pub use fuhenfatal_core::{Abort, AbortReason, abort_with, blocks};

pub mod features_catalog;

/// Pass-through module for the core contract: every public item of the core
/// is reachable here, so a new core type never forces an edit of this facade.
pub mod contract {
    pub use fuhenfatal_core::*;
}

#[cfg(all(feature = "std", not(feature = "baremetal")))]
pub use fuhenfatal_std::{StdAbort, abort};

#[cfg(all(feature = "baremetal", not(feature = "std")))]
pub use fuhenfatal_abort::{TrapAbort, abort};
