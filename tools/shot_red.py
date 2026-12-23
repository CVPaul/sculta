"""Render the red mech in the desert: one 5 s camera push-in, a small head/arm beat.

    python tools/shot_red.py

This is deliberately separate from tools/shot.py. That script owns the older grey
mech and its studio set; this one owns sandbox/desert.pipe, sandbox/mechR-pose.json
and the current red mech. Frames go to sandbox/film/red-shot/ as f0000.png ...
The master is the PNG sequence; tools/encode.py makes the review GIF.
"""
import argparse
import json
import math
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHOT = os.path.join(ROOT, "sandbox", "film", "red-shot")
PIPE = "sandbox/desert.pipe"
RIG_IN = os.path.join(ROOT, "sandbox", "mechR-pose.json")
RIG_OUT = os.path.join(ROOT, "sandbox", "mechR-shot.json")
ENVMAP = "sandbox/desert_sky.hdr"

FPS = 24
SECONDS = 3.0
WIDTH = 848
HEIGHT = 356

# Low, three-quarter push-in. Start wide enough to read the dune and the full
# machine; end on the hero camera's height and distance, with the head still clear.
KEYS = [
    (0.0, (-3.80, -10.30, 1.02), (0.00, 0.00, 2.50), 38.0),
    (1.1, (-3.20, -9.35, 1.12), (0.00, 0.00, 2.54), 37.5),
    (2.2, (-2.50, -8.35, 1.26), (0.00, 0.00, 2.56), 37.0),
    (3.0, (-1.95, -7.75, 1.38), (0.00, 0.00, 2.53), 36.5),
]

# A small living beat: the head turns toward the gun and the free arm lifts a
# few degrees, then both settle. Gentle values; the camera does the heavy lifting.
HEAD_KEYS = [[0.0, 0.0], [0.9, -6.0], [2.1, -6.0], [3.0, 0.0]]
ARM_KEYS = [[0.0, -4.0], [1.1, -9.0], [2.1, -9.0], [3.0, -4.0]]


def ease(u: float) -> float:
    u = min(1.0, max(0.0, u))
    return u * u * (3.0 - 2.0 * u)


def dist(a, b):
    return math.sqrt(sum((y - x) * (y - x) for x, y in zip(a, b)))


def sub(a, b):
    return [y - x for x, y in zip(b, a)]


def pan_degrees(a, b):
    aa = math.atan2(a[1], a[0])
    bb = math.atan2(b[1], b[0])
    d = math.degrees(bb - aa)
    while d > 180.0:
        d -= 360.0
    while d < -180.0:
        d += 360.0
    return d


def hermite(ts, vs, t):
    if t <= ts[0]:
        return vs[0]
    if t >= ts[-1]:
        return vs[-1]
    i = 0
    while i + 1 < len(ts) - 1 and t > ts[i + 1]:
        i += 1
    t0, t1 = ts[i], ts[i + 1]
    v0, v1 = vs[i], vs[i + 1]
    h = t1 - t0
    u = (t - t0) / h
    m0 = (vs[i + 1] - vs[i - 1]) / (ts[i + 1] - ts[i - 1]) if i > 0 else (v1 - v0) / h
    m1 = (vs[i + 2] - vs[i]) / (ts[i + 2] - ts[i]) if i + 2 < len(ts) else (v1 - v0) / h
    h00 = 2 * u**3 - 3 * u**2 + 1
    h10 = u**3 - 2 * u**2 + u
    h01 = -2 * u**3 + 3 * u**2
    h11 = u**3 - u**2
    return h00 * v0 + h10 * h * m0 + h01 * v1 + h11 * h * m1


def sample(t):
    ts = [k[0] for k in KEYS]
    eye = tuple(hermite(ts, [k[1][i] for k in KEYS], t) for i in range(3))
    target = tuple(hermite(ts, [k[2][i] for k in KEYS], t) for i in range(3))
    fov = hermite(ts, [k[3] for k in KEYS], t)
    return eye, target, fov


def camera(t):
    eye, target, fov = sample(t)
    return {
        "eye": [round(v, 5) for v in eye],
        "target": [round(v, 5) for v in target],
        "up": [0, 0, 1],
        "width": WIDTH,
        "height": HEIGHT,
        "fov_y_degrees": round(fov, 4),
    }


def shot_time(i, frames):
    if frames <= 1:
        return 0.0
    return SECONDS * ease(i / (frames - 1))


def build_rig():
    with open(RIG_IN, "r", encoding="utf-8") as f:
        rig = json.load(f)
    by_joint = {c["joint"]: c for c in rig["channels"]}
    by_joint["head"]["easing"] = "smooth"
    by_joint["head"]["keys"] = HEAD_KEYS
    by_joint["upper_arm_r"]["easing"] = "smooth"
    by_joint["upper_arm_r"]["keys"] = ARM_KEYS
    with open(RIG_OUT, "w", encoding="utf-8", newline="\n") as f:
        json.dump(rig, f, indent=2)
        f.write("\n")
    print(f"wrote {os.path.relpath(RIG_OUT, ROOT)}")


def build(frames):
    os.makedirs(SHOT, exist_ok=True)
    lines = [
        "#!/usr/bin/env bash",
        "set -u",
        'cd "$(dirname "$(dirname "$(dirname "$(dirname "$0")")")")" || exit 1',
        "B=./target/release/sculta",
    ]
    prev_eye = None
    prev_dir = None
    cmds = []
    for i in range(frames):
        t = shot_time(i, frames)
        cam = camera(t)
        with open(os.path.join(SHOT, f"cam{i:04d}.json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(cam, f, indent=2)
            f.write("\n")
        eye = cam["eye"]
        travel = 0.0 if prev_eye is None else dist(prev_eye, eye)
        prev_eye = eye
        direction = sub(cam["target"], cam["eye"])
        pan = 0.0 if prev_dir is None else pan_degrees(prev_dir, direction)
        prev_dir = direction
        focus = dist(eye, cam["target"])
        cmds.append(
            f'"$B" render --scene --camera sandbox/film/red-shot/cam{i:04d}.json '
            f"--rig sandbox/mechR-shot.json --frame {t:.4f} "
            f"--focus {focus:.3f} --focal 35 --fstop 4.0 --sensor 36 --dof 1 "
            f"--envmap {ENVMAP} --env 0.50 --key 2.35 --fill 0.07 "
            f"--exposure -0.72 --fog 0.003 --white-balance 5300 "
            f"--out sandbox/film/red-shot/f{i:04d}.png < {PIPE} > /dev/null 2>&1"
        )
    # The renderer is almost entirely single-threaded per frame (measured ~15 s
    # user / 17 s wall), while the host has 20 cores. Run six frames at a time:
    # same output, about five times the throughput of the old shell loop.
    for start in range(0, len(cmds), 6):
        for cmd in cmds[start:start + 6]:
            lines.append(cmd + " &")
        lines.append("wait")
    lines.append('echo "frames: $(ls sandbox/film/red-shot/f*.png | wc -l)"')
    path = os.path.join(SHOT, "render.sh")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"shot: {frames} frames ({frames / FPS:.1f} s at {FPS} fps), {WIDTH}x{HEIGHT}")
    print(f"wrote {os.path.relpath(path, ROOT)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--frames", type=int, default=int(SECONDS * FPS))
    args = ap.parse_args()
    build_rig()
    build(args.frames)


if __name__ == "__main__":
    main()
