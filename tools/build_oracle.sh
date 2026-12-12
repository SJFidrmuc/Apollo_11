#!/usr/bin/env bash
# Sestaví referenční yaAGC (GPL) jako samostatný program, který vypisuje stopu registrů.
# Použití: build_oracle.sh <cesta k yaAGC> <výstupní složka>
set -euo pipefail
Y="$1"; OUT="$2"; mkdir -p "$OUT"
HERE="$(cd "$(dirname "$0")" && pwd)"
cp "$Y/NullAPI.c" "$OUT/NullAPI2.c"
# Kanál 7 (superbanka) musí být zachycen i v NullAPI.
python3 - "$OUT/NullAPI2.c" <<'P'
import sys
p=sys.argv[1]; s=open(p).read()
s=s.replace("  // ... anything you like ...\n  // You don't need to worry about channels 1 and 2 here.",
 "  if (Channel==7) State->InputChannel[7]=State->OutputChannel7=(Value&0160);\n",1)
open(p,'w').write(s)
P
gcc -w -O1 -I"$Y" "$HERE/oracle_driver.c" "$Y/agc_engine.c" "$Y/agc_engine_init.c" "$OUT/NullAPI2.c" \
    "$Y/Backtrace.c" "$Y/agc_utilities.c" -o "$OUT/oracle" -lm
gcc -w -O1 -I"$Y" "$HERE/oracle_script.c" "$Y/agc_engine.c" "$Y/agc_engine_init.c" "$OUT/NullAPI2.c" \
    "$Y/Backtrace.c" "$Y/agc_utilities.c" -o "$OUT/oracle_script" -lm
