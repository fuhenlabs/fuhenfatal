// SPDX-License-Identifier: Apache-2.0
//! The facade's feature catalogue.
//!
//! The shared abort contract is not a feature: it remains available in every
//! combination, including the empty default. The two optional entries are
//! environment requirements that select exactly one direct stop backend.

pub mod features;
pub mod impossible;
pub mod possible;

pub use features::{Class, FEATURES, Feature};
pub use impossible::{IMPOSSIBLE, Impossible};
pub use possible::{POSSIBLE, Possible};
