#!/usr/bin/env bash
# Porovná stopu registrů vlastního emulátoru s referenčním yaAGC.
# Použití: compare_trace.sh <orákulum> [počet cyklů]
set -euo pipefail
ORACLE="$1"; N="${2:-3000000}"
cd "$(dirname "$0")/.."
cargo build --release -p agc --example trace
A=$("$ORACLE" rom/Luminary099.bin "$N" | md5sum)
B=$(./target/release/examples/trace rom/Luminary099.bin "$N" | md5sum)
echo "orákulum: $A"; echo "agc:      $B"
[ "$A" = "$B" ] && echo "STOPY JSOU IDENTICKÉ ($N cyklů)" || { echo "STOPY SE LIŠÍ"; exit 1; }
