#!/usr/bin/env bash
# Reproducible red-mech desert hero still.
# Usage (from WSL): bash tools/render_mech_hero.sh
set -u

cd "$(dirname "$0")/.." || exit 1
B=./target/release/sculta

"$B" eval --strict --scene < sandbox/desert.pipe > /tmp/desert-eval-final.txt 2>&1
echo "eval_exit=$?"
tail -n 2 /tmp/desert-eval-final.txt
"$B" render --scene --camera sandbox/mechR-desert-cam.json --rig sandbox/mechR-pose.json --frame 0 --envmap sandbox/desert_sky.hdr --env 0.50 --key 2.35 --fill 0.07 --exposure -0.72 --fog 0.003 --white-balance 5300 --out sandbox/mechR-desert.png < sandbox/desert.pipe > /tmp/desert-render-final.txt 2>&1
echo "render_exit=$?"
tail -n 2 /tmp/desert-render-final.txt
