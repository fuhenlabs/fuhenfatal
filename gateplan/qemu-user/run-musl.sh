#!/bin/sh
# Runs a musl test binary of another architecture under qemu-user.
#
# The binary is statically linked: Rust's own musl sysroot provides the libc
# and `rust-lld` performs the link, so no target sysroot is needed on this host.
# The runtime is qemu-user — the same fidelity the cross rows declare — and the
# exit status is the test binary's own.
#
# Cargo calls the runner with the binary as its only argument, so the target
# comes from the environment (`CARGO_BUILD_TARGET`) or from the triple that
# the build path carries under target/.
#
# The emulator is also exported, because a test that re-executes its own
# binary as a child needs it: the host cannot exec a binary of another
# architecture on its own.
set -eu

TARGET="${CARGO_BUILD_TARGET:-}"
if [ -z "$TARGET" ]; then
  # The build path is target/<triple>/debug/...: walk it up and keep the
  # segment that names a Linux triple.
  DIR=$(dirname "$1")
  while [ "$DIR" != "/" ] && [ "$DIR" != "." ]; do
    case "$(basename "$DIR")" in
      *-linux-musl|*-linux-gnu) TARGET=$(basename "$DIR"); break ;;
    esac
    DIR=$(dirname "$DIR")
  done
fi

case "$TARGET" in
  aarch64-unknown-linux-musl) QEMU=qemu-aarch64 ;;
  powerpc64le-unknown-linux-musl) QEMU=qemu-ppc64le ;;
  riscv64gc-unknown-linux-musl) QEMU=qemu-riscv64 ;;
  x86_64-unknown-linux-musl) QEMU=qemu-x86_64 ;;
  i686-unknown-linux-musl) QEMU=qemu-i386 ;;
  *) echo "no qemu-user runner for target: ${TARGET:-unknown}" >&2; exit 2 ;;
esac

BIN="${1:?no binary given}"

# A process that dies from a signal leaves a core dump, and qemu-user writes it
# in the working directory of the process it emulates. The working directory of
# a cargo test is the crate's directory, so the core would land in the tree: the
# runner changes to the ephemeral directory first, and the core —evidence of the
# trap, never a source file— stays out of the source tree.
CORE_DIR="${FUHENFATAL_CORE_DIR:-/tmp/fuhenfatal-core}"
mkdir -p "$CORE_DIR" 2>/dev/null || CORE_DIR=/tmp
cd "$CORE_DIR" || CORE_DIR=/tmp

FUHENFATAL_QEMU_USER="$QEMU"
export FUHENFATAL_QEMU_USER

exec "$QEMU" "$BIN"
