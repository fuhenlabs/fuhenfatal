// SPDX-License-Identifier: Apache-2.0
//! Feature combinations that must fail with the declared diagnostic.

/// One combination that must fail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Impossible {
    /// The combination, read as one phrase of the domain.
    pub name: &'static str,
    /// The features it switches on.
    pub features: &'static [&'static str],
    /// The exact `compile_error!` message the build must produce.
    pub error: &'static str,
    /// The target the rejection is verified on, if it is not the host.
    pub target: Option<&'static str>,
}

#[cfg(all(feature = "std", feature = "baremetal"))]
compile_error!(
    "features `std` and `baremetal` are mutually exclusive in `fuhenfatal`: the direct `abort` entry \
        point would be ambiguous; disable one of them and select exactly one backend"
);

/// The ambiguous direct entry point the facade rejects.
pub const IMPOSSIBLE: &[Impossible] = &[Impossible {
    name: "two direct abort backends",
    features: &["std", "baremetal"],
    error: "features `std` and `baremetal` are mutually exclusive in `fuhenfatal`: the direct `abort` entry \
        point would be ambiguous; disable one of them and select exactly one backend",
    target: None,
}];
