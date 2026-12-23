#!/bin/sh
# Runs a cross test binary through the emulator its image carries, and exports
# that emulator for the child the test re-executes.
#
# Two facts of this stack force this wrapper. First, the image already names a
# runner (/linux-runner <arch>) that invokes its own qemu-user-static; reusing
# it is not enough, because a test that re-executes itself as a child needs the
# emulator by name. Second, the guest cannot exec a binary of its own
# architecture on its own: the kernel has no binfmt registration inside the
# container (the host's /proc/sys/fs/binfmt_misc is root-owned and this session
# is uid 1000), so qemu-user's guest execve fails with ENOEXEC and the child
# died with status 127. Exporting the emulator makes the child go through the
# same qemu-user-static the parent went through, which is what the test's own
# escape hatch (FUHENFATAL_QEMU_USER) is for.
#
# This script runs INSIDE the container, where cargo does not set
# CARGO_BUILD_TARGET for the runner, so the triple is read from the path of the
# binary it is handed: the container's build tree is /target/<triple>/...
set -eu

TARGET="${CARGO_BUILD_TARGET:-}"
if [ -z "$TARGET" ]; then
  SEG=$(echo "$1" | cut -d/ -f3)
  case "/$SEG" in
    /*-*) TARGET="$SEG" ;;
  esac
fi

case "$TARGET" in
  aarch64-*) QEMU=qemu-aarch64-static ;;
  armv7-*|arm-*) QEMU=qemu-arm-static ;;
  riscv64*) QEMU=qemu-riscv64-static ;;
  s390x-*) QEMU=qemu-s390x-static ;;
  powerpc64le*) QEMU=qemu-ppc64le-static ;;
  x86_64-linux-android) QEMU=qemu-x86_64-static ;;
  i686-linux-android) QEMU=qemu-i386-static ;;
  *) echo "no cross emulator for target: $TARGET (binary $1)" >&2; exit 2 ;;
esac

FUHENFATAL_QEMU_USER="/usr/bin/$QEMU"
export FUHENFATAL_QEMU_USER

exec "/usr/bin/$QEMU" "$@"
