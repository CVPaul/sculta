"""Render the first mecha shot: one camera move, one arm gesture, one pass of n frames.

    python tools/shot.py [frames] [width] [height]

Why a script and not a shell loop: the camera has to move *smoothly*, and a shell loop can
only step it. The easing lives here, so frame 23 is the same frame 23 every time it is
rendered - which is the property the whole project rests on.
"""
import json
import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "sandbox", "shot")
FPS = 24
SECONDS = 2.0

# Camera: a slow push-in from the left, easing at both ends so it does not start or stop
# like a machine. The mecha stands still; only its right arm moves.
EYE_FROM = (5.10, -7.40, 1.55)
EYE_TO = (3.60, -5.30, 1.85)
TARGET = (0.0, 0.0, 1.92)
FOV_FROM = 34.0
FOV_TO = 30.0


def ease(u: float) -> float:
    """Smoothstep. Slow out, slow in - a camera on a dolly, not a camera on rails."""
    return u * u * (3.0 - 2.0 * u)


def lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def camera_at(u: float, width: int, height: int) -> dict:
    t = ease(u)
    eye = lerp(EYE_FROM, EYE_TO, t)
    return {
        "eye": [round(v, 5) for v in eye],
        "target": list(TARGET),
        "up": [0, 0, 1],
        "width": width,
        "height": height,
        "fov_y_degrees": round(FOV_FROM + (FOV_TO - FOV_FROM) * t, 4),
    }


def main():
    frames = int(sys.argv[1]) if len(sys.argv) > 1 else 48
    width = int(sys.argv[2]) if len(sys.argv) > 2 else 480
    height = int(sys.argv[3]) if len(sys.argv) > 3 else 600
    os.makedirs(OUT, exist_ok=True)

    script = [
        "#!/usr/bin/env bash",
        "set -u",
        # Three levels up: this script lives in sandbox/shot/, the project root is above it.
        'cd "$(dirname "$(dirname "$(dirname "$0")")")" || exit 1',
        "B=./target/release/sculta",
        "mkdir -p sandbox/shot",
    ]
    for i in range(frames):
        u = i / max(1, frames - 1)
        cam = camera_at(u, width, height)
        cam_path = os.path.join(OUT, f"cam{i:03d}.json")
        with open(cam_path, "w", encoding="utf-8") as f:
            json.dump(cam, f)
        rel = f"sandbox/shot/cam{i:03d}.json"
        t = SECONDS * u
        script.append(
            f"\"$B\" render --scene --camera {rel} --rig sandbox/mech.json --frame {t:.4f} "
            f"--focus 7.6 --focal 40 --fstop 2.0 --sensor 36 --dof 1 --fog 0.03 "
            # The key light is the lamp: a directional key gives the whole frame the same
            # irradiance, so the floor is as bright at the edge of frame as under the mecha
            # and the shot has no black in it. The directional key drops to a rim, the fill
            # keeps the shadow side readable, and the environment only has to be dim enough
            # for the corners to fall away.
            f"--exposure -1.45 --key 1.2 --fill 0.35 --env 0.060 "
            f"--lamp 0.9,-3.2,7.2,110,11 "
            f"--softbox 40,16,18,22 --softbox -150,10,14,10 "
            f"--shutter 8 --travel {0.012 * (1.0 - u) + 0.004:.4f} "
            f"--out sandbox/shot/f{i:03d}.png < sandbox/mech.pipe > /dev/null 2>&1"
        )
    script.append('echo "frames: $(ls sandbox/shot/f*.png | wc -l)"')
    path = os.path.join(ROOT, "sandbox", "shot", "render.sh")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(script) + "\n")
    print(f"wrote {frames} cameras and {path}")


if __name__ == "__main__":
    main()
