#!/usr/bin/env bash
# Board operations for the TrustZone steps, via STM32CubeProgrammer's CLI
# (probe-rs cannot change STM32U5 option bytes).
#
#   tfm/flash.sh status            show option bytes (read-only)
#   tfm/flash.sh tz-on             !! sets TZEN=1, removes WRP/HDP, ERASES ALL FLASH
#   tfm/flash.sh stock             write BL2 + TF-M secure + stock NS regression app
#   tfm/flash.sh ns <signed.bin>   write only the NS slot (step 2 Embassy image)
#   tfm/flash.sh tz-off            !! RDP 0 -> 1 -> 0 with TZEN=0, ERASES ALL FLASH
#
# Optional: ST-LINK serial number as SN=<serial> in the environment.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
API="$HERE/out/build_s/api_ns"
CLI="${STM32_PROGRAMMER_CLI:-STM32_Programmer_CLI}"
command -v "$CLI" >/dev/null || {
  echo "STM32_Programmer_CLI not on PATH. On macOS add:" >&2
  echo '  export PATH="/Applications/STMicroelectronics/STM32Cube/STM32CubeProgrammer/STM32CubeProgrammer.app/Contents/MacOs/bin:$PATH"' >&2
  exit 1; }
SNOPT=(); [ -n "${SN:-}" ] && SNOPT=("sn=$SN")
UR=(-c port=SWD "${SNOPT[@]}" mode=UR)
HOT=(-c port=SWD "${SNOPT[@]}" mode=HotPlug)

confirm() {
  echo "$1"
  read -r -p "Type ERASE to continue: " a
  [ "$a" = "ERASE" ] || { echo "aborted"; exit 1; }
}

postbuild() {
  # Patches the addresses from TF-M's flash_layout.h into regression.sh and TFM_UPDATE.sh.
  [ -x "$API/postbuild.sh" ] || { echo "run tfm/build-tfm.sh first" >&2; exit 1; }
  if ! grep -q '^slot1=0x' "$API/TFM_UPDATE.sh"; then
    (cd "$API" && ./postbuild.sh "$(dirname "$(command -v arm-none-eabi-gcc)")/")
  fi
}

case "${1:-}" in
  status)
    "$CLI" "${HOT[@]}" -ob displ | grep -E "RDP|TZEN|SECBOOTADD0|NSBOOTADD|DBANK|SWAP_BANK|SECWM|WRP|HDP|BOOT_LOCK" ;;
  tz-on)
    confirm "This sets TZEN=1 (TrustZone on), sets the secure boot address to BL2 and
erases the whole internal flash. Turning TrustZone off again needs 'tz-off',
which also erases everything."
    postbuild
    (cd "$API" && ./regression.sh ${SN:+"$SN"}) ;;
  stock)
    postbuild
    # TFM_UPDATE.sh copies ../../build_ns/bin/tfm_ns_signed.bin (the stock NS app) itself.
    (cd "$API" && ./TFM_UPDATE.sh ${SN:+"$SN"}) ;;
  ns)
    IMG="${2:?usage: flash.sh ns <signed.bin>}"
    postbuild
    SLOT1="$(sed -n 's/^slot1=\(0x[0-9a-fA-F]*\).*/\1/p' "$API/TFM_UPDATE.sh")"
    [ -n "$SLOT1" ] || { echo "slot1 address not found in TFM_UPDATE.sh" >&2; exit 1; }
    echo "writing $IMG to NS primary slot $SLOT1"
    "$CLI" "${UR[@]}" -d "$IMG" "$SLOT1" -v
    "$CLI" "${HOT[@]}" -rst ;;
  tz-off)
    confirm "This turns TrustZone off. Per ST AN5347 it needs an RDP regression
(level 0 -> 1 -> 0 with TZEN=0), which mass-erases the internal flash."
    # Lift BL2's write and hide protections first so the regression can erase everything.
    "$CLI" "${UR[@]}" -ob WRP1A_PSTRT=127 WRP1A_PEND=0 WRP1B_PSTRT=127 WRP1B_PEND=0 \
                         WRP2A_PSTRT=127 WRP2A_PEND=0 WRP2B_PSTRT=127 WRP2B_PEND=0
    "$CLI" "${HOT[@]}" -ob HDP1_PEND=0 HDP1EN=0 HDP2_PEND=0 HDP2EN=0
    "$CLI" "${UR[@]}" -ob RDP=0xDC
    "$CLI" "${HOT[@]}" -ob RDP=0xAA TZEN=0
    "$CLI" "${HOT[@]}" -ob displ | grep -E "RDP|TZEN" ;;
  *)
    sed -n '2,12p' "$0"; exit 1 ;;
esac
