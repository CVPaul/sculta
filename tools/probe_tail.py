"""Probe the tail of the shot: how far back, how bright the set lamp.

    python tools/probe_tail.py

The last third of the shot failed GOAL.md's first criterion (black fell to 2.8%) because the
camera swings around and the lamp's pool on the ground ends up in frame, blown out. The fix is
either a dimmer lamp or a wider end frame; this measures both instead of guessing, since a
dimmer lamp also dims the mecha and the whole exposure moves with it.
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TMP = os.path.join(ROOT, "sandbox", "probe")
BIN = "./target/release/sculta"

# (eye) candidates for the final frame, and the lamp intensities to try.
EYES = [
    (-1.35, -6.45, 2.16),   # current end of the move
    (-1.55, -7.60, 2.32),   # a metre further back
    (-1.85, -8.60, 2.55),   # two metres back
]
LAMPS = [110.0, 70.0, 45.0]


def main():
    os.makedirs(TMP, exist_ok=True)
    results = []
    for ei, eye in enumerate(EYES):
        cam = {
            "eye": list(eye),
            "target": [0.0, 0.0, 2.08],
            "up": [0, 0, 1],
            "width": 480,
            "height": 600,
            "fov_y_degrees": 29.5,
        }
        cam_path = os.path.join(TMP, f"cam{ei}.json")
        with open(cam_path, "w", encoding="utf-8") as f:
            json.dump(cam, f)
        focus = sum((a - b) ** 2 for a, b in zip(eye, [0.0, 0.0, 2.08])) ** 0.5
        for lamp in LAMPS:
            out = os.path.join(TMP, f"e{ei}l{int(lamp)}.png")
            cmd = (
                f"{BIN} render --scene --camera {cam_path} --rig sandbox/mech.json "
                f"--frame 11.96 --focus {focus:.3f} --focal 40 --fstop 2.0 --sensor 36 --dof 1 "
                f"--fog 0.03 --exposure -1.45 --key 1.2 --fill 0.35 --env 0.060 "
                f"--lamp 0.9,-3.2,7.2,{lamp},11 --softbox 40,16,18,22 --softbox -150,10,14,10 "
                f"--shutter 0 --out {out} < sandbox/mech.pipe"
            )
            subprocess.run(["bash", "-lc", cmd], cwd=ROOT, capture_output=True)
            results.append((out, ei, lamp))
    print(f"{len(results)} probes in {TMP}")
    for out, ei, lamp in results:
        print(f"  e{ei} lamp {lamp:>5.0f}  {os.path.basename(out)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
