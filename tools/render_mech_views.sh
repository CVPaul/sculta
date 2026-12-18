#!/usr/bin/env bash
# Render the four validation views for the red mech: rest, pose/front, gun side,
# back and the desert hero. Run from WSL: bash tools/render_mech_views.sh
set -u

cd "$(dirname "$0")/.." || exit 1
B=./target/release/sculta

LAMPS="--lamp 0.9,-3.2,7.2,180.0,8.5 --lamp 2.2,-4.6,1.2,35.0,9.0 --lamp 0.0,4.0,5.5,80.0,9.0"

"$B" render --scene --camera sandbox/mechR-cam.json --rig sandbox/mechR.json --frame 0 --envmap sandbox/studio.hdr --key 1.0 --fill 0.35 --env 0.5 $LAMPS --exposure 0.0 --shutter 1 --out sandbox/mechR-rest.png < sandbox/mechR.pipe
echo "rest_exit=$?"
"$B" render --scene --camera sandbox/mechR-cam.json --rig sandbox/mechR-pose.json --frame 0 --envmap sandbox/studio.hdr --key 1.0 --fill 0.35 --env 0.5 $LAMPS --exposure 0.0 --shutter 1 --out sandbox/mechR-pose.png < sandbox/mechR.pipe
echo "pose_exit=$?"
"$B" render --scene --camera sandbox/mechR-side-cam.json --rig sandbox/mechR-pose.json --frame 0 --envmap sandbox/studio.hdr --key 1.0 --fill 0.35 --env 0.5 $LAMPS --exposure 0.0 --shutter 1 --out sandbox/mechR-side.png < sandbox/mechR.pipe
echo "side_exit=$?"
"$B" render --scene --camera sandbox/mechR-back-cam.json --rig sandbox/mechR-pose.json --frame 0 --envmap sandbox/studio.hdr --key 1.0 --fill 0.35 --env 0.5 --lamp 0.9,3.2,7.2,180.0,8.5 --lamp 2.2,4.6,1.2,35.0,9.0 --lamp 0.0,4.0,5.5,80.0,9.0 --exposure 0.0 --shutter 1 --out sandbox/mechR-back.png < sandbox/mechR.pipe
echo "back_exit=$?"
bash tools/render_mech_hero.sh
echo "hero_exit=$?"
