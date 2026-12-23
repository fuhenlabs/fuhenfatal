// SPDX-License-Identifier: Apache-2.0
//! Feature combinations that must compile.

/// One combination that must compile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Possible {
    /// The combination, read as one phrase of the domain.
    pub name: &'static str,
    /// The features it switches on.
    pub features: &'static [&'static str],
    /// Why this combination is useful.
    pub rationale: &'static str,
    /// The environment it addresses, when target-specific.
    pub target: Option<&'static str>,
}

/// The three valid ways to consume the facade.
pub const POSSIBLE: &[Possible] = &[
    Possible {
        name: "the shared contract",
        features: &[],
        rationale: "A consumer supplies its own Abort implementation and calls abort_with without selecting a bundled backend",
        target: None,
    },
    Possible {
        name: "the hosted backend",
        features: &["std"],
        rationale: "The direct abort entry point delegates to std::process::abort through StdAbort",
        target: Some(
            "unix or wasm32 or x86_64-pc-windows or i686-pc-windows or aarch64-pc-windows",
        ),
    },
    Possible {
        name: "the trap backend",
        features: &["baremetal"],
        rationale: "The direct abort entry point executes the measured trap through TrapAbort",
        target: Some(
            "x86_64 or x86 or aarch64 or arm or riscv32 or riscv64 or loongarch64 or powerpc64 or s390x or wasm32",
        ),
    },
];
