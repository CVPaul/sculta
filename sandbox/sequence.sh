#!/usr/bin/env bash
# Bake a rig animation to a numbered PNG sequence.
#
#   ./sandbox/sequence.sh                       # 5 s at 12 fps into sandbox/seq
#   ./sandbox/sequence.sh 5 24 sandbox/seq24    # 5 s at 24 fps elsewhere
#
# This is deliberately a loop over `sculta render --frame` rather than a new subcommand:
# it uses exactly the same code path as a single still, so a frame cannot look different
# in a sequence than it does on its own.
set -eu
cd "$(dirname "$0")/.."

SECS=${1:-5}
FPS=${2:-12}
OUT=${3:-sandbox/seq}
BIN=${SCULTA_BIN:-./target/release/sculta}

PIPE=sandbox/arm.pipe
RIG=sandbox/arm.json
CAM=sandbox/cam-arm.json

rm -rf "$OUT"
mkdir -p "$OUT"

N=$((SECS * FPS))
for ((i = 0; i < N; i++)); do
  t=$(awk -v i="$i" -v f="$FPS" 'BEGIN{printf "%.4f", i / f}')
  frame=$(printf "%s/f%03d.png" "$OUT" "$i")
  if ! "$BIN" render --scene --camera "$CAM" --rig "$RIG" --frame "$t" \
      --out "$frame" < "$PIPE" > /dev/null 2>&1; then
    echo "frame $i (t=$t) FAILED" >&2
    exit 1
  fi
done

echo "frames:   $(ls "$OUT"/*.png | wc -l) / $N"
echo "unique:   $(sha256sum "$OUT"/*.png | awk '{print $1}' | sort -u | wc -l)"
echo "duration: ${SECS}s at ${FPS}fps"
