#!/usr/bin/env bash
# Step 1 of the TZ spike: build stock TF-M (BL2 + secure image) for the
# B-U585I-IOT02A, plus TF-M's own NS regression app as the sample non-secure image.
#
# The secure build also exports api_ns/ (NS interface sources, CMSE veneer
# library, linker layout). Step 2's Embassy non-secure app links against it.
#
# Requirements (macOS: `brew install cmake ninja python@3.12` and the Arm GNU
# toolchain 13.x or 14.x from developer.arm.com, arm-none-eabi-gcc on PATH).
# Builds nothing on the board; flashing is a separate step (see ../README.md).
#
# Usage: tfm/build-tfm.sh            # clone (once) + build into tfm/out/
#        TFM_REF=TF-Mv2.3.1 tfm/build-tfm.sh
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
TFM_REF="${TFM_REF:-TF-Mv2.3.1}"
# Official GitHub mirrors of git.trustedfirmware.org.
TFM_GIT="${TFM_GIT:-https://github.com/TrustedFirmware-M/trusted-firmware-m.git}"
TESTS_GIT="${TESTS_GIT:-https://github.com/TrustedFirmware-M/tf-m-tests.git}"
EXTRAS_GIT="${EXTRAS_GIT:-https://github.com/TrustedFirmware-M/tf-m-extras.git}"
SRC="$HERE/src"
OUT="$HERE/out"
JOBS="${JOBS:-$( (sysctl -n hw.ncpu 2>/dev/null || nproc) )}"

need() { command -v "$1" >/dev/null || { echo "missing: $1" >&2; exit 1; }; }
need git; need cmake; need ninja; need arm-none-eabi-gcc; need python3

mkdir -p "$SRC" "$OUT"
clone() { # url ref dir
  if [ ! -d "$3/.git" ]; then
    git clone --depth 1 -b "$2" "$1" "$3"
  else
    echo "using existing $3 ($(git -C "$3" describe --tags --always))"
  fi
}
clone "$TFM_GIT" "$TFM_REF" "$SRC/trusted-firmware-m"
clone "$TESTS_GIT" "$TFM_REF" "$SRC/tf-m-tests"
TFM="$SRC/trusted-firmware-m"

# Safety rail: refuse to build if the BL2 config would raise RDP to level 1 or 2.
# Level 2 is permanent and would brick the board for development.
CFG="$TFM/platform/ext/target/stm/b_u585i_iot02a/include/boot_hal_cfg.h"
grep -Eq '^#define[[:space:]]+TFM_OB_RDP_LEVEL_VALUE[[:space:]]+OB_RDP_LEVEL_0([[:space:]]|$)' "$CFG" || {
  echo "ABORT: $CFG does not pin TFM_OB_RDP_LEVEL_VALUE to OB_RDP_LEVEL_0" >&2; exit 1; }
# Same for BOOT_LOCK: BL2 programs option bytes at boot (TFM_ENABLE_SET_OB), and
# BOOT_LOCK=1 would fix the boot address until an RDP regression.
grep -Eq '^#define[[:space:]]+TFM_OB_BOOT_LOCK[[:space:]]+0([[:space:]]|$)' "$CFG" || {
  echo "ABORT: $CFG does not pin TFM_OB_BOOT_LOCK to 0" >&2; exit 1; }

# Python deps for TF-M's code generators and imgtool, in a local venv.
if [ ! -x "$HERE/.venv/bin/python" ]; then
  python3 -m venv "$HERE/.venv"
  "$HERE/.venv/bin/pip" install -q --upgrade pip
  # TF-M's pyproject: code generators, imgtool, mcuboot_imagesign_wrapper.
  "$HERE/.venv/bin/pip" install -q -e "$TFM"
fi
export PATH="$HERE/.venv/bin:$PATH"

# --- Secure side: BL2 (MCUboot) + TF-M SPE, Isolation Level 1, no secure tests.
cmake -S "$SRC/tf-m-tests/tests_reg/spe" -B "$OUT/build_s" -GNinja \
  -DTFM_PLATFORM=stm/b_u585i_iot02a \
  -DTFM_TOOLCHAIN_FILE="$TFM/toolchain_GNUARM.cmake" \
  -DCONFIG_TFM_SOURCE_PATH="$TFM" \
  -DTFM_EXTRAS_GIT_REMOTE="$EXTRAS_GIT" \
  -DTFM_ISOLATION_LEVEL=1 \
  -DTEST_S=OFF -DTEST_NS=ON \
  -DCMAKE_BUILD_TYPE=MinSizeRel
ninja -C "$OUT/build_s" -j "$JOBS" install

# --- Non-secure side: TF-M's NS regression app (crypto, ITS, PS, attestation,
# platform, FWU suites). It is the "sample NS app" for step 1.
cmake -S "$SRC/tf-m-tests/tests_reg" -B "$OUT/build_ns" -GNinja \
  -DCONFIG_SPE_PATH="$OUT/build_s/api_ns" \
  -DTFM_TOOLCHAIN_FILE="$OUT/build_s/api_ns/cmake/toolchain_ns_GNUARM.cmake" \
  -DCMAKE_BUILD_TYPE=MinSizeRel
ninja -C "$OUT/build_ns" -j "$JOBS"

echo
echo "Secure build : $OUT/build_s   (api_ns/ is the NS interface for step 2)"
echo "NS build     : $OUT/build_ns"
echo "Flash scripts: $OUT/build_s/api_ns/{postbuild.sh,regression.sh,TFM_UPDATE.sh}"
