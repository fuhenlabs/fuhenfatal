#!/usr/bin/env bash
# The linker wrapper of the static-musl cross target `powerpc64le-linux-musl`: `zig cc`
# links a position-independent, statically linked ELF the qemu-user emulator runs
# without a sysroot. The source of the wrapper lives here, under `gateplan/tools/`,
# so the plan names an artifact that is versioned rather than a step that only
# exists in a shell history. It is argv passed to the child as written; nothing
# is interpreted between the two.
#
# Measured on this host: riscv64gc-musl and powerpc64le-musl test binaries link
# through this wrapper and run to completion under qemu-riscv64 / qemu-ppc64le.
set -e
exec zig cc -target powerpc64le-linux-musl "$@"
