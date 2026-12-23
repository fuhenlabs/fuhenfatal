#!/usr/bin/env bash
# Checks the facade's public API matrix from a consumer's point of view.
#
# The probe crate is generated under .temporary/ and depends only on the local
# facade. It is not a product crate and is deleted with the other ephemera.
# Positive cases must compile; negative cases must fail for the named item or
# with the facade's declared compile_error!. The probe depends only on the local
# facade; no test-only dependency is involved.

set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
PROBE="$ROOT/.temporary/facade-api-probe"
mkdir -p "$PROBE/src" "$ROOT/.temporary/facade-api-logs"
export RUSTUP_TOOLCHAIN=stable CARGO_BUILD_JOBS=2
failures=0

probe() {
  local name="$1" features="$2" source="$3" expected="$4" needle="${5:-}"
  printf '%s\n' \
    '[package]' \
    'name = "facade-api-probe"' \
    'version = "0.0.0"' \
    'edition = "2024"' \
    '' \
    '[dependencies]' \
    "fuhenfatal = { path = \"$ROOT/crates/fuhenfatal\", default-features = false, features = [$features] }" \
    '' \
    '[workspace]' \
    > "$PROBE/Cargo.toml"
  printf '%s\n' "$source" > "$PROBE/src/main.rs"
  local log="$ROOT/.temporary/facade-api-logs/$name.log"
  cargo check --manifest-path "$PROBE/Cargo.toml" > "$log" 2>&1
  local rc=$?
  if [ "$expected" = pass ]; then
    if [ "$rc" -ne 0 ]; then
      printf 'FAIL %s: expected a successful build, rc=%s\n' "$name" "$rc" >&2
      failures=$((failures + 1))
      return
    fi
  else
    if [ "$rc" -eq 0 ]; then
      printf 'FAIL %s: the disabled API unexpectedly compiled\n' "$name" >&2
      failures=$((failures + 1))
      return
    fi
    if [ -n "$needle" ] && ! grep -qF "$needle" "$log"; then
      printf 'FAIL %s: expected diagnostic containing: %s\n' "$name" "$needle" >&2
      failures=$((failures + 1))
      return
    fi
  fi
  printf 'ok %s (%s)\n' "$name" "$expected"
}

probe default-contract '' \
  $'use fuhenfatal::{Abort, AbortReason, abort_with, blocks};\nstruct B;\nimpl Abort for B { fn abort(_: AbortReason) -> ! { loop {} } }\nfn main() { let _ = blocks::CORE; let _ = abort_with::<B>; }' \
  pass

probe std-backend-present '"std"' \
  $'use fuhenfatal::{AbortReason, StdAbort, abort};\nfn main() { let _ = StdAbort; let _ = abort as fn(AbortReason) -> !; }' \
  pass

probe baremetal-backend-present '"baremetal"' \
  $'use fuhenfatal::{AbortReason, TrapAbort, abort};\nfn main() { let _ = TrapAbort; let _ = abort as fn(AbortReason) -> !; }' \
  pass

probe default-has-no-std-backend '' \
  $'fn main() { let _ = fuhenfatal::StdAbort; }' \
  fail 'StdAbort'

probe default-has-no-trap-backend '' \
  $'fn main() { let _ = fuhenfatal::TrapAbort; }' \
  fail 'TrapAbort'

probe default-has-no-direct-abort '' \
  $'fn main() { let _ = fuhenfatal::abort; }' \
  fail 'abort'

probe std-has-no-trap-backend '"std"' \
  $'fn main() { let _ = fuhenfatal::TrapAbort; }' \
  fail 'TrapAbort'

probe baremetal-has-no-std-backend '"baremetal"' \
  $'fn main() { let _ = fuhenfatal::StdAbort; }' \
  fail 'StdAbort'

probe mutually-exclusive-backends '"std", "baremetal"' \
  $'fn main() {}' \
  fail 'features `std` and `baremetal` are mutually exclusive in `fuhenfatal`'

if [ "$failures" -ne 0 ]; then
  printf 'facade API matrix: %s failure(s)\n' "$failures" >&2
  exit 1
fi
printf 'facade API matrix: all probes passed\n'