"""Render a mecha shot: one continuous camera move, a rigged gesture, N frames.

    python tools/shot.py [--frames N] [--width W] [--height H]

Why a script and not a shell loop: the camera has to move on a chosen curve, and a shell loop
can only step it. Frame 137 has to be the same frame 137 every time.

The move is a Hermite spline through the keys, tangents taken from the neighbours so the curve
is C1 everywhere. The earlier version eased each segment separately with a smoothstep, which is
a common mistake: it looks fine in a plot of position, but a smoothstep has zero velocity at
both ends, so the camera *stops* at every key. Four keys meant four stops. That is not a dolly,
it is four dollies with the brakes on, and it shows up in the frame-to-frame change as a
sawtooth.

Easing belongs to the whole shot instead: one smoothstep on time, so the move starts from rest,
carries through, and settles at the end - one acceleration, one deceleration.
"""
import argparse
import json
import math
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHOT = os.path.join(ROOT, "sandbox", "shot")
FPS = 24
SECONDS = 12.0

# (time, eye, target, vertical fov). Two beats: a slow push in from the left while the right
# arm comes up, then a low swing around to the front-right as it comes down. The last key is a
# low three-quarter angle: a level, centred frame of a standing figure is a character sheet,
# not a shot.
KEYS = [
    (0.0, (5.10, -7.40, 1.55), (0.00, 0.0, 1.92), 34.0),
    (4.2, (3.95, -5.95, 1.70), (0.00, 0.0, 2.05), 31.0),
    (6.6, (3.55, -5.50, 1.76), (0.06, 0.0, 2.12), 30.0),
    (9.4, (2.40, -5.90, 1.72), (0.00, 0.0, 2.20), 28.5),
    (12.0, (1.85, -6.00, 1.45), (-0.10, 0.0, 2.30), 27.0),
]

# Two lamps, because one could not do both jobs. The key lamp is above and in front; now that
# lamps cast shadows, it puts the subject's pool underneath the subject and almost nowhere else,
# which is correct and left the floor featureless. The low practical gives the floor shape again,
# and the legs cast real contact shadows into it - both are things a single lamp cannot fake.
LAMPS = [
    (0.9, -3.2, 7.2, 150.0, 11.0),
    (2.2, -4.6, 1.2, 45.0, 9.0),
]

# A rim, from behind and to the left. The key and both lamps sit in front, so the far edge of each
# pauldron fell straight into the background and the figure had no boundary against the dark on that
# side. A wide, dim cone from behind carves that edge out - the difference between a lit figure and a
# silhouette on a dark set. Wide at 50 degrees so it reads as a soft source rather than a stage
# followspot; the range is long because it has to cross the whole set.
SPOT = "--spot 4.6,3.0,3.4,-0.4,0.2,2.3,255.0,44,16.0"


def ease(u: float) -> float:
    """Smoothstep. Applied once to the whole shot, never per segment."""
    u = min(1.0, max(0.0, u))
    return u * u * (3.0 - 2.0 * u)


def dist(a, b):
    """math.dist is 3.8+, and this repo's interpreter is older than that."""
    return math.sqrt(sum((y - x) * (y - x) for x, y in zip(a, b)))


def sub(a, b):
    return [y - x for x, y in zip(b, a)]


def pan_degrees(a, b):
    """Signed angle from direction `a` to `b` about world up, in degrees.

    Only the horizontal component is used: that is the axis the shutter pans about, and a
    tilt (the camera looking further up) moves the frame's top and bottom edges, not its
    sides, so it is a different smear that this flag does not model.
    """
    import math as _m

    aa = _m.atan2(a[1], a[0])
    bb = _m.atan2(b[1], b[0])
    d = _m.degrees(bb - aa)
    while d > 180.0:
        d -= 360.0
    while d < -180.0:
        d += 360.0
    return d


def hermite(ts, vs, t):
    """C1 interpolation through (ts, vs) with Catmull-Rom tangents.

    The tangent at an interior key is shared by both sides, so velocity does not fall to zero
    there - which is the whole difference between this and a smoothstep per segment.
    """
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


def sample(t: float):
    """Camera at path time `t`."""
    ts = [k[0] for k in KEYS]
    eye = tuple(hermite(ts, [k[1][i] for k in KEYS], t) for i in range(3))
    target = tuple(hermite(ts, [k[2][i] for k in KEYS], t) for i in range(3))
    fov = hermite(ts, [k[3] for k in KEYS], t)
    return eye, target, fov


def camera(t: float, width: int, height: int) -> dict:
    eye, target, fov = sample(t)
    return {
        "eye": [round(v, 5) for v in eye],
        "target": [round(v, 5) for v in target],
        "up": [0, 0, 1],
        "width": width,
        "height": height,
        "fov_y_degrees": round(fov, 4),
    }


def shot_time(i: int, frames: int) -> float:
    """Frame index to path time: one ease for the whole shot, not one per segment."""
    if frames <= 1:
        return 0.0
    return SECONDS * ease(i / (frames - 1))


def build(frames: int, width: int, height: int) -> str:
    os.makedirs(SHOT, exist_ok=True)
    lines = [
        "#!/usr/bin/env bash",
        "set -u",
        'cd "$(dirname "$(dirname "$(dirname "$0")")")" || exit 1',
        "B=./target/release/sculta",
    ]
    prev_eye = None
    prev_dir = None
    for i in range(frames):
        t = shot_time(i, frames)
        cam = camera(t, width, height)
        with open(os.path.join(SHOT, f"cam{i:04d}.json"), "w", encoding="utf-8") as f:
            json.dump(cam, f)
        eye = cam["eye"]
        # Shutter travel is the distance the camera actually moved this frame, so the fast part
        # of the move blurs more than the slow part. A constant travel is the tell that motion
        # blur is decorative rather than physical.
        travel = 0.0 if prev_eye is None else dist(prev_eye, eye)
        prev_eye = eye
        # A pan is not a slide. The camera also rotates, and a rotated view moves its edges
        # further than its middle - which a translated world cannot imitate, however far it
        # travels. Measured here as the signed angle the view direction turned by this frame,
        # about world up, in degrees.
        d = sub(cam["target"], cam["eye"])
        pan = 0.0 if prev_dir is None else pan_degrees(prev_dir, d)
        prev_dir = d
        focus = dist(cam["eye"], cam["target"])
        lines.append(
            f"\"$B\" render --scene --camera sandbox/shot/cam{i:04d}.json "
            f"--rig sandbox/mech.json --frame {t:.4f} "
            f"--focus {focus:.3f} --focal 40 --fstop 2.0 --sensor 36 --dof 1 "
            f"--fog 0.03 --exposure -1.50 --key 1.2 --fill 0.35 --env 0.55 --envmap sandbox/studio.hdr "
            f"--lamp {LAMPS[0][0]},{LAMPS[0][1]},{LAMPS[0][2]},{LAMPS[0][3]},{LAMPS[0][4]} "
            f"--lamp {LAMPS[1][0]},{LAMPS[1][1]},{LAMPS[1][2]},{LAMPS[1][3]},{LAMPS[1][4]} "
            f"{SPOT} "
            f"--shutter 8 --travel {travel:.4f} --pan {pan:.4f} "
            f"--out sandbox/shot/f{i:04d}.png < sandbox/mech.pipe > /dev/null 2>&1"
        )
    lines.append('echo "frames: $(ls sandbox/shot/f*.png | wc -l)"')
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--frames", type=int, default=int(SECONDS * FPS))
    ap.add_argument("--width", type=int, default=480)
    ap.add_argument("--height", type=int, default=600)
    args = ap.parse_args()
    text = build(args.frames, args.width, args.height)
    path = os.path.join(SHOT, "render.sh")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"{args.frames} frames ({args.frames / FPS:.1f} s at {FPS} fps) on a Hermite move")


if __name__ == "__main__":
    main()
