// SPDX-License-Identifier: Apache-2.0
//! The classification of every feature the facade declares.

/// What a feature **is**: every feature belongs to exactly one class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    /// A capability the consumer asks for.
    Capacity,
    /// The choice of one implementation over another, named by the property the
    /// consumer is choosing — weight, resources, reach or availability on the
    /// target — never by the implementation's own name.
    ImplementationSelector,
    /// A requirement of the environment rather than a capability (`std`,
    /// `alloc`, a target or ISA requirement).
    Environment,
    /// Exists for the crate's test/verification battery; never a consumer
    /// capability.
    Test,
}

/// One feature, exactly as the facade declares it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Feature {
    /// The feature name, read as a sentence of the consumer's manifest.
    pub name: &'static str,
    /// Its single class.
    pub class: Class,
    /// The property this feature selects, when `class` is
    /// [`Class::ImplementationSelector`].
    pub selects: Option<&'static str>,
    /// Whether it belongs to the facade's `default`.
    pub default: bool,
    /// The environment that requires it, when applicable.
    pub target: Option<&'static str>,
}

/// Every optional feature the facade declares.
///
/// The contract itself is deliberately absent from this table: a seam needed to
/// implement a backend is not opt-in machinery.
pub const FEATURES: &[Feature] = &[
    Feature {
        name: "std",
        class: Class::Environment,
        selects: None,
        default: false,
        target: Some(
            "unix or wasm32 or x86_64-pc-windows or i686-pc-windows or aarch64-pc-windows",
        ),
    },
    Feature {
        name: "baremetal",
        class: Class::Environment,
        selects: None,
        default: false,
        target: Some(
            "x86_64 or x86 or aarch64 or arm or riscv32 or riscv64 or loongarch64 or powerpc64 or s390x or wasm32",
        ),
    },
];
