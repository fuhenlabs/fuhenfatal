#!/usr/bin/env bash
# The runner of the bare-metal harness: the plan points CARGO_TARGET_<T>_RUNNER
# at this file and cargo hands it the test binary it just built. No manual step
# runs outside the sweep that calls it.
#
# It reads the target triple out of the binary's path, picks the QEMU machine and
# the exception the harness declares it expects, and gates the exit status on the
# harness's OWN report: a `test result:` line with a real count, and — when the
# harness says its run ends at the trap — the platform exception in the emulator
# log. A silent binary is a failure here, by design.
#
# Logs land under <workspace>/.temporary/baremetal-logs, never in the tree.

set -u

BIN="$1"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
LOGDIR="$ROOT/.temporary/baremetal-logs"
mkdir -p "$LOGDIR"

TRIPLE="$(printf '%s\n' "$BIN" | sed -n 's#.*/target/\([^/]*\)/.*#\1#p')"
if [ -z "$TRIPLE" ]; then
  echo "harness-runner: cannot read the target triple from $BIN" >&2
  exit 1
fi

GDB_PORT=""
case "$TRIPLE" in
  thumbv6m-none-eabi)
    QEMU="qemu-system-arm"; MACHINE=(-M microbit); SEMIHOST=(-semihosting-config enable=on); EXPECT="Undefined Instruction" ;;
  thumbv7m-none-eabi)
    QEMU="qemu-system-arm"; MACHINE=(-M mps2-an385); SEMIHOST=(-semihosting-config enable=on); EXPECT="Undefined Instruction" ;;
  thumbv7em-none-eabihf)
    QEMU="qemu-system-arm"; MACHINE=(-M mps2-an500); SEMIHOST=(-semihosting-config enable=on); EXPECT="Undefined Instruction" ;;
  thumbv8m.main-none-eabihf)
    QEMU="qemu-system-arm"; MACHINE=(-M mps2-an505); SEMIHOST=(-semihosting); EXPECT="Undefined Instruction"; GDB_PORT=1239 ;;
  thumbv8m.base-none-eabi)
    QEMU="qemu-system-arm"; MACHINE=(-M mps2-an521); SEMIHOST=(-semihosting); EXPECT="Undefined Instruction"; GDB_PORT=1240 ;;
  aarch64-unknown-none|aarch64-unknown-none-softfloat)
    QEMU="qemu-system-aarch64"; MACHINE=(-M virt -cpu cortex-a53); SEMIHOST=(); EXPECT="Undefined Instruction" ;;
  riscv32im-unknown-none-elf|riscv32imac-unknown-none-elf|riscv32imc-unknown-none-elf|riscv32imafc-unknown-none-elf)
    QEMU="qemu-system-riscv32"; MACHINE=(-M virt -bios none); SEMIHOST=(); EXPECT="breakpoint" ;;
  riscv64gc-unknown-none-elf|riscv64imac-unknown-none-elf)
    QEMU="qemu-system-riscv64"; MACHINE=(-M virt -bios none); SEMIHOST=(); EXPECT="breakpoint" ;;
  *)
    echo "harness-runner: no machine declared for $TRIPLE" >&2
    exit 1 ;;
esac

OUT="$LOGDIR/$TRIPLE.out"
QLOG="$LOGDIR/$TRIPLE.int"
: > "$OUT"; : > "$QLOG"

TIMEOUT_S="${FUHEN_BARE_TIMEOUT:-300}"

NEEDS_GDB=0
case "$TRIPLE" in
  thumbv8m.main-none-eabihf|thumbv8m.base-none-eabi) NEEDS_GDB=1 ;;
esac

if [ "$NEEDS_GDB" = 1 ]; then
  ENTRY="$(nm -n "$BIN" | awk '$3 == "_start" { print "0x" $1; exit }')"
  STACK="$(nm -n "$BIN" | awk '$3 == "_stack_top" { print "0x" $1; exit }')"
  if [ -z "$ENTRY" ] || [ -z "$STACK" ]; then
    echo "harness-runner: $TRIPLE needs _start and _stack_top in $BIN" >&2
    exit 1
  fi
  # Both streams reach the same file on purpose: the serial console of the virt
  # machines writes to stdout and QEMU's semihosting output writes to stderr, and
  # the harness reports through whichever one its family uses.
  "$QEMU" "${MACHINE[@]}" "${SEMIHOST[@]}" -display none -serial stdio -S -d int -D "$QLOG" \
    -device loader,file="$BIN",addr=0x0 -gdb "tcp::$GDB_PORT" > "$OUT" 2>&1 &
  QPID=$!
  GDBPID=""
  cleanup() {
    if [ -n "$GDBPID" ]; then kill "$GDBPID" 2>/dev/null; wait "$GDBPID" 2>/dev/null; fi
    kill "$QPID" 2>/dev/null; wait "$QPID" 2>/dev/null
  }
  trap cleanup EXIT
  sleep 1
  gdb -q -nx -batch \
    -ex 'set architecture arm' \
    -ex "target remote 127.0.0.1:$GDB_PORT" \
    -ex "set \$pc=$ENTRY" \
    -ex "set \$sp=$STACK" \
    -ex 'set $xpsr=0x41000000' \
    -ex continue "$BIN" > /dev/null 2>&1 &
  GDBPID=$!
else
  # Both streams reach the same file on purpose: the serial console of the virt
  # machines writes to stdout and QEMU's semihosting output writes to stderr, and
  # the harness reports through whichever one its family uses.
  "$QEMU" "${MACHINE[@]}" "${SEMIHOST[@]}" -display none -serial stdio -d int -D "$QLOG" \
    -kernel "$BIN" > "$OUT" 2>&1 &
  QPID=$!
  cleanup() { kill "$QPID" 2>/dev/null; wait "$QPID" 2>/dev/null; }
  trap cleanup EXIT
fi

# Wait for the harness's own report line, bounded; a run that never reports is a
# failure, never a green. On a trap run the exception that follows the report
# is part of the evidence, so give it a bounded grace before judging.
elapsed=0
trap_wait=0
while [ "$elapsed" -lt "$TIMEOUT_S" ]; do
  if grep -q "test result:" "$OUT" 2>/dev/null; then
    mode_now="$(sed -n 's/^harness: mode=\([a-z]*\)$/\1/p' "$OUT" | head -1)"
    if [ "$mode_now" != "trap" ] || grep -q -F "$EXPECT" "$QLOG" 2>/dev/null; then
      break
    fi
    trap_wait=$((trap_wait + 1))
    if [ "$trap_wait" -ge 5 ]; then break; fi
  fi
  if ! kill -0 "$QPID" 2>/dev/null; then break; fi
  sleep 1
  elapsed=$((elapsed + 1))
done

MODE="$(sed -n 's/^harness: mode=\([a-z]*\)$/\1/p' "$OUT" | head -1)"
SUMMARY="$(grep "test result:" "$OUT" | tail -1)"
EXCEPTION="$(grep -m1 -F "$EXPECT" "$QLOG" 2>/dev/null || true)"

{
  echo "target: $TRIPLE"
  echo "runner: harness-runner (gateplan/baremetal)"
  echo "mode: $MODE"
  echo "summary: $SUMMARY"
  [ -n "$EXCEPTION" ] && echo "exception: $EXCEPTION"
} | tee "$LOGDIR/$TRIPLE.report"

if [ -z "$SUMMARY" ]; then
  echo "harness-runner: the harness reported no test result line" >&2
  exit 1
fi

PASSED="$(printf '%s\n' "$SUMMARY" | sed -n 's/.*\bok\. \([0-9][0-9]*\) passed;.*/\1/p')"
if [ -z "$PASSED" ] || [ "$PASSED" -lt 1 ]; then
  echo "harness-runner: the harness reported no passing case (0 passed is not T1+)" >&2
  exit 1
fi

if [ "$MODE" = "trap" ]; then
  if [ -z "$EXCEPTION" ]; then
    echo "harness-runner: the harness declared a trap run and the emulator log holds no $EXPECT" >&2
    exit 1
  fi
fi

echo "harness-runner: $PASSED cases passed on $TRIPLE$( [ "$MODE" = trap ] && echo ' and the trap was taken' )"
exit 0
