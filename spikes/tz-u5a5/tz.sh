#!/usr/bin/env bash
# TrustZone board operations for the NUCLEO-U5A5ZJ-Q, via STM32CubeProgrammer's
# CLI (probe-rs cannot change STM32U5 option bytes).
#
#   ./tz.sh status    show the relevant option bytes (read-only)
#   ./tz.sh tz-on     !! ERASES ALL FLASH, then TZEN=1, bank 1 secure / bank 2
#                        non-secure, secure boot at 0x0C000000
#   ./tz.sh flash     write secure/out/secure.elf + the step2-ns-app image, reset
#   ./tz.sh tz-off    !! RDP regression 1 -> 0 with TZEN=0 (AN5347): ERASES ALL FLASH
#
# Option-byte values for tz-on come from ST's template README
# (STM32CubeU5 v1.9.0, Projects/NUCLEO-U5A5ZJ-Q/Templates/TrustZoneEnabled/README.md,
# "User Option Bytes requirement"):
#     TZEN=1, SECWM1_PSTRT=0x0 SECWM1_PEND=0xFF, SECWM2_PSTRT=0xFF SECWM2_PEND=0x0
# (that README says "128 pages"; on this 4 MB part a bank has 256 8-KB pages and
# 0x00..0xFF covers all of them). SECBOOTADD0=0x180000 is 0x0C000000 >> 7, the
# secure image's vector table (secure/secure.ld).
#
# Guards: every option-byte write goes through ob(), which refuses any RDP value
# other than 0xAA (level 0) / 0xDC (level 1) and any BOOT_LOCK change.
# Optional: ST-LINK serial number as SN=<serial>; CLI path as STM32_PROGRAMMER_CLI.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SECURE_ELF="$HERE/secure/out/secure.elf"
NS_ELF="$HERE/step2-ns-app/target/thumbv8m.main-none-eabihf/release/step2-ns-app"

CLI="${STM32_PROGRAMMER_CLI:-}"
if [ -z "$CLI" ]; then
  CLI="$(command -v STM32_Programmer_CLI || true)"
fi
if [ -z "$CLI" ]; then
  CLI="$(ls -d /Applications/STM32CubeIDE.app/Contents/Eclipse/plugins/*cubeprogrammer*/tools/bin/STM32_Programmer_CLI 2>/dev/null | sort | tail -1 || true)"
fi
[ -x "$CLI" ] || { echo "STM32_Programmer_CLI not found; set STM32_PROGRAMMER_CLI" >&2; exit 1; }

SNOPT=(); [ -n "${SN:-}" ] && SNOPT=("sn=$SN")
UR=(-c port=SWD ${SNOPT[@]+"${SNOPT[@]}"} mode=UR freq=100)
HOT=(-c port=SWD ${SNOPT[@]+"${SNOPT[@]}"} mode=HOTPLUG freq=100)

confirm() {
  echo "$1"
  read -r -p "Type ERASE to continue: " a
  [ "$a" = "ERASE" ] || { echo "aborted"; exit 1; }
}

# ob <connect-args...> -- <OPT=VAL...>
ob() {
  local conn=() opts=() seen=0 a
  for a in "$@"; do
    if [ "$a" = "--" ]; then seen=1; continue; fi
    if [ $seen = 0 ]; then conn+=("$a"); else opts+=("$a"); fi
  done
  for a in "${opts[@]}"; do
    case "$a" in
      RDP=0xAA|RDP=0xDC) ;;
      RDP=*) echo "refusing $a: only RDP=0xAA or RDP=0xDC are allowed here" >&2; exit 1 ;;
      BOOT_LOCK=*|boot_lock=*) echo "refusing $a: BOOT_LOCK is never changed by this script" >&2; exit 1 ;;
    esac
  done
  echo "+ STM32_Programmer_CLI ${conn[*]} -ob ${opts[*]}"
  "$CLI" "${conn[@]}" -ob "${opts[@]}"
}

status() {
  "$CLI" "${HOT[@]}" -ob displ | sed 's/\x1b\[[0-9;]*m//g' |
    grep -E "^\s*(RDP|TZEN|SECBOOTADD0|NSBOOTADD[01]|BOOT_LOCK|SWAP_BANK|DUALBANK|SECWM[12]_P(STRT|END)|nSWBOOT0|nBOOT0|IWDG_STOP)\b"
}

case "${1:-}" in
  status)
    status ;;
  tz-on)
    confirm "This sets TZEN=1 (TrustZone on), makes flash bank 1 secure and bank 2
non-secure, sets the secure boot address to 0x0C000000 and erases the whole
internal flash. Turning TrustZone off again needs './tz.sh tz-off', which needs
an RDP regression and also erases everything."
    # Erase first, while TZEN=0: then nothing runs between the option-byte
    # loads (an old image could otherwise enter Stop and block the next connect).
    "$CLI" "${UR[@]}" -e all
    ob "${UR[@]}" -- TZEN=1
    ob "${UR[@]}" -- SECWM1_PSTRT=0x0 SECWM1_PEND=0xFF SECWM2_PSTRT=0xFF SECWM2_PEND=0x0 SECBOOTADD0=0x180000
    status ;;
  flash)
    [ -f "$SECURE_ELF" ] || { echo "missing $SECURE_ELF: make -C secure" >&2; exit 1; }
    [ -f "$NS_ELF" ] || { echo "missing $NS_ELF: (cd step2-ns-app && cargo build --release)" >&2; exit 1; }
    "$CLI" "${UR[@]}" -w "$SECURE_ELF" -v
    # STM32_Programmer_CLI only accepts known extensions; cargo's output has none.
    cp "$NS_ELF" "$NS_ELF.elf"
    "$CLI" "${UR[@]}" -w "$NS_ELF.elf" -v
    "$CLI" "${HOT[@]}" -rst ;;
  tz-off)
    confirm "This turns TrustZone off. Per ST AN5347 it needs an RDP regression
(level 0 -> 1 -> 0 with TZEN=0), which mass-erases the internal flash.
ST's template README notes that in RDP level 1 only a hot-plug connection works
while the non-secure application runs, and recommends powering the board from a
supply other than the ST-LINK for this step."
    ob "${UR[@]}" -- RDP=0xDC
    ob "${HOT[@]}" -- RDP=0xAA TZEN=0
    status ;;
  *)
    sed -n '2,10p' "$0"; exit 1 ;;
esac
