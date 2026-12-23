// SPDX-License-Identifier: Apache-2.0
//! The feature combinations the crate declares as **impossible**: they must
//! fail, each with the `compile_error!` this table names.

/// One combination that must fail, with the diagnostic it must produce.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Impossible {
    /// The combination, read as one phrase of the domain.
    pub name: &'static str,
    /// The features it switches on.
    pub features: &'static [&'static str],
    /// The message the crate's `compile_error!` must produce, naming the
    /// missing feature and how to resolve it.
    pub error: &'static str,
    /// The target the rejection is verified on, if it is not the host.
    pub target: Option<&'static str>,
}

/// The combinations that must fail.
///
/// **Empty by construction**: with no capabilities there is no disjunction
/// («this requires at least one of these two») and no mutual exclusion («these
/// two cannot coexist») to declare, so the crate has no `compile_error!` either.
/// The table is here so that the correspondence between it and the crate's own
/// `compile_error!` calls can be checked the day one is added.
pub const IMPOSSIBLE: &[Impossible] = &[];
