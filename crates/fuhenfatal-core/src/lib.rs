// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
// fuhenfatal/crates/fuhenfatal-core/src/lib.rs
//! `fuhenfatal-core` — the **allocation-free abort contract**.
//!
//! # Design rules
//!
//! - **No OS, no `std`, no allocator.** Stopping a process must not need
//!   anything the process may already have run out of: what lives here is a
//!   trait and an integer. The platform work belongs to a backend.
//! - **No `unsafe`, at all** (`#![forbid(unsafe_code)]`). Stopping a process is
//!   inherently privileged — a trap instruction, a syscall — so it belongs to a
//!   backend, never to this portable crate.
//! - **The choice of backend is a *type*, not a global.** A consumer names it
//!   (`CAbiAllocator<Heap, TrapAbort>`), so there is no `AtomicPtr` to mutate,
//!   no external symbol a build could forget to link, and no state to discover
//!   at run time.
//! - **Abort codes live here** ([`AbortReason`]), so no sibling crate invents a
//!   magic number and two crates never collide.
//!
//! # What it is for
//!
//! The immediate consumer is `fuhenalloc-c-abi`: its C border must stop the
//! process when the static pool is exhausted (a `NULL` would break the contract
//! its consumer signed up to) or when a block header is not its own. It used to
//! `panic!`; from here on it calls a backend of this contract, which stops the
//! process **without allocating** — the one thing a `panic!` cannot promise.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod features_catalog;

/// Reserved abort-code blocks, one per crate that shares this contract.
///
/// The code is the only thing a fault report or a core dump carries, so the map
/// is part of the contract. Each crate takes a **thousand-wide block**; a crate
/// that needs a code adds it to [`AbortReason`] inside its own block instead of
/// inventing a number somewhere else.
pub mod blocks {
    /// `fuhenfatal` itself: the primitive's own failures.
    pub const CORE: u32 = 0;
    /// `fuhenalloc` and its sibling crates.
    pub const ALLOC: u32 = 1000;
    /// `fuhenbus`.
    pub const BUS: u32 = 2000;
    /// `fuhenexec`.
    pub const EXEC: u32 = 3000;
    /// First code a project without a reserved block may use.
    pub const UNASSIGNED: u32 = 9000;
}

/// Why the process is being stopped.
///
/// The numeric value is part of the contract — it is what survives in a fault
/// report — so the map is stated once, here, and never at the call site.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum AbortReason {
    /// No more precise reason was available: the default for a caller that has
    /// nothing better to say.
    Unspecified = blocks::CORE,
    /// `fuhenalloc-c-abi`: the static pool had nothing left to serve, and
    /// returning `NULL` would have broken the C contract (that consumer cannot
    /// answer every request with `NULL`).
    AllocPoolExhausted = blocks::ALLOC,
    /// `fuhenalloc-c-abi`: a block header is not this allocator's — a foreign
    /// pointer or a double release. The pool's metadata is unusable, so nothing
    /// it reports can be trusted.
    AllocCorruptHeader = blocks::ALLOC + 1,
}

impl AbortReason {
    /// The stable numeric code this abort carries.
    #[must_use]
    pub const fn code(self) -> u32 {
        self as u32
    }
}

/// A platform backend for the abort primitive.
///
/// The three answers a backend gives are `std::process::abort()` (hosted, in
/// `fuhenfatal-std`), a trap instruction (`fuhenfatal-abort`, bare metal) and the
/// kernel runtime's own abort. Which one is in use is the **consumer's** typing
/// decision, never a run-time lookup.
pub trait Abort {
    /// Stop the process now, carrying `reason`.
    ///
    /// # Contract for implementors
    ///
    /// - **Must not return.** The `!` return type enforces it; there is no
    ///   fallback path, because a fallback would be a second way to continue.
    /// - **Must not allocate**, lock a contended lock, or call anything
    ///   fallible: it runs precisely when the process can no longer make
    ///   progress safely.
    /// - **Should leave `reason` where a fault report can read it**, when the
    ///   platform allows it. `std::process::abort()` raises `SIGABRT` and
    ///   carries no payload, so that backend documents the code as dropped.
    fn abort(reason: AbortReason) -> !;
}

/// Stop the process through `A` — the one-line shim a consumer calls.
///
/// `A` is the backend type the consumer chose, so this is a static call with no
/// dispatch and no state.
pub fn abort_with<A: Abort>(reason: AbortReason) -> ! {
    A::abort(reason)
}
