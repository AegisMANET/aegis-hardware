#!/usr/bin/env bash
# Fetch the ST drivers the secure image builds against, pinned to the commits
# that STM32CubeU5 v1.9.0 references, into secure/cube/ (git-ignored):
#   cube/hal       stm32u5xx_hal_driver  (BSD-3-Clause)
#   cube/cmsis-u5  cmsis_device_u5       (Apache-2.0)
#   cube/cmsis     CMSIS Core includes from STM32CubeU5 (Apache-2.0)
#   cube/template  Projects/NUCLEO-U5A5ZJ-Q/Templates/TrustZoneEnabled, REFERENCE ONLY:
#                  ST example code is under SLA0044, so nothing from it is copied
#                  into this repo; we only take option-byte and layout values from it.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/cube"
CUBE_TAG=v1.9.0
HAL_SHA=2552682ee5a0d6f826a6435750fc9267be65868b
CMSIS_U5_SHA=624374fa1e21ca195d6f2102ac0caaa50d0ea4c8

fetch_sha() { # repo sha dir
  rm -rf "$3"; mkdir -p "$3"
  git -C "$3" init -q
  git -C "$3" remote add origin "$1"
  git -C "$3" fetch -q --depth 1 origin "$2"
  git -C "$3" checkout -q FETCH_HEAD
}

mkdir -p "$OUT"
# HAL is not needed by our secure image; uncomment to fetch it for reference.
# fetch_sha https://github.com/STMicroelectronics/stm32u5xx_hal_driver.git "$HAL_SHA" "$OUT/hal"
fetch_sha https://github.com/STMicroelectronics/cmsis_device_u5.git "$CMSIS_U5_SHA" "$OUT/cmsis-u5"

rm -rf "$OUT/cubeu5"
git clone -q --depth 1 --branch "$CUBE_TAG" --filter=blob:none --sparse \
  https://github.com/STMicroelectronics/STM32CubeU5.git "$OUT/cubeu5"
git -C "$OUT/cubeu5" sparse-checkout set Drivers/CMSIS/Include Drivers/CMSIS/Core/Include \
  Projects/NUCLEO-U5A5ZJ-Q/Templates/TrustZoneEnabled
rm -f "$OUT/cmsis" "$OUT/template"
if [ -d "$OUT/cubeu5/Drivers/CMSIS/Core/Include" ]; then
  ln -s cubeu5/Drivers/CMSIS/Core/Include "$OUT/cmsis"
else
  ln -s cubeu5/Drivers/CMSIS/Include "$OUT/cmsis"
fi
ln -s cubeu5/Projects/NUCLEO-U5A5ZJ-Q/Templates/TrustZoneEnabled "$OUT/template"
echo "fetched into $OUT"
