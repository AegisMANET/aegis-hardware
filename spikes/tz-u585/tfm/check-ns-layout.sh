#!/usr/bin/env bash
# Print TF-M's NS code/data region (from the exported region_defs.h) and compare
# it with step2-ns-app/memory.x. Run after tfm/build-tfm.sh, and after any TF-M bump.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
PLAT="${1:-$HERE/out/build_s/api_ns/platform}"
RD="$(find "$PLAT" -name region_defs.h | head -1)"
[ -n "$RD" ] || { echo "region_defs.h not found under $PLAT" >&2; exit 1; }
incs=(); while IFS= read -r d; do incs+=(-I "$d"); done < <(find "$PLAT" -name '*.h' -exec dirname {} \; | sort -u)
vals="$(printf '#include "region_defs.h"\nNS_CODE_START NS_CODE_SIZE NS_DATA_START NS_DATA_SIZE\n' |
  arm-none-eabi-gcc -E -P -DBL2 -DMCUBOOT_IMAGE_NUMBER=2 -DBL2_HEADER_SIZE=0x400 -DBL2_TRAILER_SIZE=0x2000 "${incs[@]}" -x c - | tail -1)"
python3 - "$vals" "$HERE/../step2-ns-app/memory.x" <<'PY'
import re, sys
expr = sys.argv[1]
# Split the four top-level expressions (balanced parentheses).
parts, depth, cur = [], 0, ""
for ch in expr:
    if ch == "(": depth += 1
    if ch == ")": depth -= 1
    if ch == " " and depth == 0 and cur.strip():
        parts.append(cur); cur = ""; continue
    cur += ch
if cur.strip(): parts.append(cur)
clean = lambda s: re.sub(r"(?<=[0-9a-fA-F])[uUlL]+\b", "", s)
names = ["NS_CODE_START", "NS_CODE_SIZE", "NS_DATA_START", "NS_DATA_SIZE"]
v = dict(zip(names, (eval(clean(p)) for p in parts)))
for k in names: print(f"{k:14} = {v[k]:#010x}")
mx = open(sys.argv[2]).read()
f = re.search(r"FLASH\s*:\s*ORIGIN\s*=\s*(0x[0-9A-Fa-f]+),\s*LENGTH\s*=\s*(0x[0-9A-Fa-f]+)", mx)
r = re.search(r"RAM\s*:\s*ORIGIN\s*=\s*(0x[0-9A-Fa-f]+),\s*LENGTH\s*=\s*(0x[0-9A-Fa-f]+)", mx)
want = [v["NS_CODE_START"], v["NS_CODE_SIZE"], v["NS_DATA_START"], v["NS_DATA_SIZE"]]
have = [int(x, 16) for x in (*f.groups(), *r.groups())]
print("memory.x matches" if want == have else f"MISMATCH: memory.x has {[hex(x) for x in have]}")
sys.exit(0 if want == have else 1)
PY
