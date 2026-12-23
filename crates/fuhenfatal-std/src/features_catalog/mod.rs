// SPDX-License-Identifier: Apache-2.0
//! The crate's **feature catalogue**.
//!
//! `fuhenfatal-std` is the *hosted backend*: it implements the abort contract a
//! consumer reaches through this crate. It declares **no capability** to switch
//! on — the whole crate is the `SIGABRT` stop — so:
//!
//! - [`features::FEATURES`] is **empty**, and that emptiness is checked against
//!   the manifest (`default = []` and nothing else);
//! - [`possible::POSSIBLE`] records the one combination this crate offers — the
//!   backend alone;
//! - [`impossible::IMPOSSIBLE`] is **empty**: with no capabilities there is no
//!   disjunction and no mutual exclusion to declare.
//!
//! `std` and `alloc` are *environment requirements*, not capabilities, and this
//! crate is the hosted half: it always links the standard library, and that is
//! its nature rather than a switch a consumer turns on, so neither appears as a
//! feature. When a capability appears, it is added here **and** classified in
//! the same act: an unclassified feature is a defect, not an exception.
//!
//! The catalogue is the single source of the crate's feature matrix (step 7 of
//! the daily protocol) and of the list published in
//! `package.metadata.docs.rs`. While the quality suite does not implement the
//! catalogue checks, it is maintained **by hand** — the rule is in force now,
//! not when the tool lands.

pub mod features;
pub mod impossible;
pub mod possible;

pub use features::{Class, FEATURES, Feature};
pub use impossible::{IMPOSSIBLE, Impossible};
pub use possible::{POSSIBLE, Possible};
