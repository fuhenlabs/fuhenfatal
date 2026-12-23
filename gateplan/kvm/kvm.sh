#!/bin/bash
# KVM-backed verification for this workspace.
#
# Builds and tests the workspace inside the owner-managed guests (FreeBSD cloud
# image, macOS and Windows), and on FreeBSD/macOS also refreshes the schema 2
# stable register through fuhenaudit from the guest PATH. The VMs are started and
# stopped by the owner; this script only drives what happens inside them —
# gateplan/kvm/guest.sh does the work with plain argv. It never prints or
# consumes credentials: SSH host keys are already provisioned and always
# verified.
#
# Defaults match the owner's guest scripts and are overridable from the
# environment:
#   FREEBSD_VM_HOST (127.0.0.1) FREEBSD_VM_PORT (10122) FREEBSD_VM_USER (freebsd)
#   MACOS_VM_HOST (127.0.0.1) MACOS_VM_PORT (10222) MACOS_VM_USER (macos)
#   WINDOWS_VM_HOST (127.0.0.1) WINDOWS_VM_PORT (13222) WINDOWS_VM_USER (docker)
#   GUEST_ROOT_FREEBSD (/home/freebsd/fuhenfatal-kvm)
#   GUEST_ROOT_MACOS (/Users/macos/fuhenfatal-kvm)
#   GUEST_ROOT_WINDOWS (C:/Users/docker/fuhenfatal-kvm)
#   MSYS2_ROOT (/c/Users/docker/fuhenfatal-kvm)
#   WINDOWS_MSYS2_BASH (C:/msys64/usr/bin/bash.exe)
# SSH configuration and authentication remain external; no identity file is
# selected here. -F /dev/null avoids the host's invalid system SSH config, not
# its known_hosts policy.
set -euo pipefail

VM="${1:?usage: kvm.sh <freebsd|macos|windows> <action>}"
ACTION="${2:?usage: kvm.sh <freebsd|macos|windows> <action>}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
GUEST_SCRIPT="gateplan/kvm/guest.sh"

fs_ssh() {
  ssh -F /dev/null -o BatchMode=yes -o ConnectTimeout=15 -o StrictHostKeyChecking=yes \
    -p "${FREEBSD_VM_PORT:-10122}" "${FREEBSD_VM_USER:-freebsd}@${FREEBSD_VM_HOST:-127.0.0.1}" "$1"
}

mac_ssh() {
  ssh -F /dev/null -o BatchMode=yes -o ConnectTimeout=15 -o StrictHostKeyChecking=yes \
    -p "${MACOS_VM_PORT:-10222}" "${MACOS_VM_USER:-macos}@${MACOS_VM_HOST:-127.0.0.1}" "$1"
}

win_ssh() {
  ssh -F /dev/null -o BatchMode=yes -o ConnectTimeout=15 -o StrictHostKeyChecking=yes \
    -p "${WINDOWS_VM_PORT:-13222}" "${WINDOWS_VM_USER:-docker}@${WINDOWS_VM_HOST:-127.0.0.1}" "$1"
}

GUEST_ROOT_FREEBSD="${GUEST_ROOT_FREEBSD:-/home/freebsd/fuhenfatal-kvm}"
GUEST_ROOT_MACOS="${GUEST_ROOT_MACOS:-/Users/macos/fuhenfatal-kvm}"
GUEST_ROOT_WINDOWS="${GUEST_ROOT_WINDOWS:-C:/Users/docker/fuhenfatal-kvm}"
MSYS2_ROOT="${MSYS2_ROOT:-/c/Users/docker/fuhenfatal-kvm}"
WINDOWS_MSYS2_BASH="${WINDOWS_MSYS2_BASH:-C:/msys64/usr/bin/bash.exe}"

case "$VM" in
  freebsd) SSH=fs_ssh; GUEST_ROOT="$GUEST_ROOT_FREEBSD" ;;
  macos) SSH=mac_ssh; GUEST_ROOT="$GUEST_ROOT_MACOS" ;;
  windows) SSH=win_ssh; GUEST_ROOT="$GUEST_ROOT_WINDOWS" ;;
  *) echo "unknown vm: $VM (expected freebsd, macos or windows)" >&2; exit 2 ;;
esac

guest_call() { # guest_call <guest-action>
  if [ "$VM" = windows ]; then
    win_ssh "$WINDOWS_MSYS2_BASH $MSYS2_ROOT/$GUEST_SCRIPT $1"
  else
    "$SSH" "sh $GUEST_ROOT/$GUEST_SCRIPT $1"
  fi
}

# Exclude by component, not by anchored path: nested target/ dirs carry artifacts too.
tar_excludes=( --exclude='target' --exclude='.temporary' --exclude='.git' --exclude='*.core' )

case "$ACTION" in
  status)
    "$SSH" 'echo guest-ok'
    if [ "$VM" != windows ]; then
      guest_call audit-version
    fi
    ;;
  distribute)
    # The guest tree is scratch: wipe only the dedicated, guarded directory so stale
    # files never contaminate the checksum or build.
    case "$GUEST_ROOT" in */fuhenfatal-kvm) ;; *) echo "refusing to wipe: $GUEST_ROOT" >&2; exit 2 ;; esac
    if [ "$VM" = windows ]; then
      tar --sort=name --owner=0 --group=0 --numeric-owner "${tar_excludes[@]}" -cf - -C "$REPO_ROOT" . \
        | win_ssh "$WINDOWS_MSYS2_BASH -c \"/c/msys64/usr/bin/rm.exe -rf $MSYS2_ROOT && /c/msys64/usr/bin/mkdir.exe -p $MSYS2_ROOT && /c/msys64/usr/bin/tar.exe -xf - -C $MSYS2_ROOT && echo extracted\""
    else
      tar --sort=name --owner=0 --group=0 --numeric-owner "${tar_excludes[@]}" -cf - -C "$REPO_ROOT" . \
        | "$SSH" "rm -rf $GUEST_ROOT && mkdir -p $GUEST_ROOT && tar -xf - -C $GUEST_ROOT && echo extracted"
    fi
    HOST_LIST=$(cd "$REPO_ROOT" && find . \( -name target -o -name .temporary -o -name .git \) -prune -o -name '*.core' -prune -o -type f -print | LC_ALL=C sort | xargs sha256sum)
    GUEST_LIST=$(guest_call checksum)
    GUEST_LIST=${GUEST_LIST//$'\r'/}
    if [ "$HOST_LIST" = "$GUEST_LIST" ]; then
      echo "checksum: ok ($(printf '%s\n' "$HOST_LIST" | wc -l) files)"
    else
      echo 'checksum mismatch: the guest tree does not match this one' >&2
      mkdir -p "$REPO_ROOT/.temporary"
      TMP_HOST=$(mktemp "$REPO_ROOT/.temporary/checksum-host.XXXXXX")
      TMP_GUEST=$(mktemp "$REPO_ROOT/.temporary/checksum-guest.XXXXXX")
      printf '%s\n' "$HOST_LIST" > "$TMP_HOST"
      printf '%s\n' "$GUEST_LIST" > "$TMP_GUEST"
      diff "$TMP_HOST" "$TMP_GUEST" | head -40 >&2
      rm -f "$TMP_HOST" "$TMP_GUEST"
      exit 1
    fi
    ;;
  build|test|sweep)
    guest_call "$ACTION"
    ;;
  fetch)
    if [ "$VM" = windows ]; then
      echo 'fetch is FreeBSD/macOS-only: the Windows flow writes no registers' >&2
      exit 2
    fi
    for c in fuhenfatal-core fuhenfatal-abort fuhenfatal-std fuhenfatal; do
      mkdir -p "$REPO_ROOT/crates/$c/.fuhenaudit/platforms"
      "$SSH" "cat $GUEST_ROOT/crates/$c/.fuhenaudit/platforms/stable.toml" > "$REPO_ROOT/crates/$c/.fuhenaudit/platforms/stable.toml"
      echo "fetched $c: $(sha256sum "$REPO_ROOT/crates/$c/.fuhenaudit/platforms/stable.toml" | cut -d' ' -f1)"
    done
    ;;
  *)
    echo "unknown action: $ACTION (status|distribute|build|test|sweep|fetch)" >&2
    exit 2
    ;;
esac
