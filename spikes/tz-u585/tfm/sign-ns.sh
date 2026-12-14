#!/usr/bin/env bash
# Sign an Embassy NS ELF for TF-M's BL2 (MCUboot), mirroring the arguments
# TF-M's own NS build passes (cmake/spe-CMakeLists.cmake, MCUBOOT_IMAGE_NUMBER=2).
#
# Usage: tfm/sign-ns.sh <ns-elf> [version]       -> <ns-elf>_signed.bin
# Needs: tfm/build-tfm.sh to have run (api_ns, venv), arm-none-eabi-objcopy.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ELF="$1"; VER="${2:-0.0.1}"
API="$HERE/out/build_s/api_ns"
SIGN="$API/image_signing"
[ -d "$SIGN" ] || { echo "run tfm/build-tfm.sh first ($SIGN missing)" >&2; exit 1; }
export PATH="$HERE/.venv/bin:$PATH"

BIN="${ELF}.bin"; OUT="${ELF}_signed.bin"
arm-none-eabi-objcopy -O binary "$ELF" "$BIN"

# Same parameters as TF-M's tfm_ns_signed.bin (header 0x400, align 16, ECDSA-P256 hash key).
mcuboot_imagesign_wrapper \
  --version "$VER" \
  --layout "$SIGN/layout_files/signing_layout_ns.o" \
  --key "$SIGN/keys/image_ns_signing_private_key.pem" \
  --public-key-format hash \
  --align 16 \
  --pad --pad-header \
  -H 0x400 \
  -s 1 \
  -L 128 \
  -d "(0, 0.0.0+0)" \
  "$BIN" "$OUT"
echo "signed: $OUT"
