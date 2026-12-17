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
SHOT_B = os.path.join(ROOT, "sandbox", "shotB")
SHOT_C = os.path.join(ROOT, "sandbox", "shotC")
SHOT_D = os.path.join(ROOT, "sandbox", "shotD")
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
    (0.9, -3.2, 7.2, 150.0, 8.5),
    (2.2, -4.6, 1.2, 45.0, 9.0),
]

# Shot B carries less directional key than shot A (0.42 against 1.2), because a directional light has
# no distance and lights the backdrop as hard as the subject. The lamps have to take over what the key
# gave up, and they do it with a range of ten metres that stops short of the wall.
LAMPS_B = [
    (0.9, -3.2, 7.2, 385.0, 10.5),
    (2.2, -4.6, 1.2, 120.0, 6.5),
]

# A rim, from behind and to the left. The key and both lamps sit in front, so the far edge of each
# pauldron fell straight into the background and the figure had no boundary against the dark on that
# side. A wide, dim cone from behind carves that edge out - the difference between a lit figure and a
# silhouette on a dark set. Wide at 50 degrees so it reads as a soft source rather than a stage
# followspot; the range is long because it has to cross the whole set.
SPOT = "--spot 4.6,3.0,3.4,-0.4,0.2,2.3,255.0,44,16.0"

# ---------------------------------------------------------------- shot B
#
# A second shot, and it exists to prove the pipeline is not a one-trick camera. Shot A is a
# medium-wide on a 40 mm at f/2 in 4:5. Shot B is the opposite decision on every axis: a low angle
# on an 85 mm at f/2 in 2.39:1, so the frame is a band and the mecha is cut off at the knees, which
# is how a machine is shot when you want it to look like it could walk over you.
#
# The long lens is not decoration. It compresses the set, throws the far floor out of focus, and
# makes the dolly speed read slower than it is - three things a wide lens cannot do at once.
KEYS_B = [
    (0.0, (3.60, -9.30, 0.78), (0.10, 0.0, 1.95), 24.4),
    (3.4, (2.90, -9.10, 0.84), (0.05, 0.0, 1.99), 23.8),
    (6.0, (1.60, -8.95, 0.92), (0.00, 0.0, 2.03), 23.2),
    (8.5, (0.50, -8.90, 0.98), (-0.05, 0.0, 2.07), 22.6),
]
SECONDS_B = 8.5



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
    keys = CFG["keys"]
    ts = [k[0] for k in keys]
    eye = tuple(hermite(ts, [k[1][i] for k in keys], t) for i in range(3))
    target = tuple(hermite(ts, [k[2][i] for k in keys], t) for i in range(3))
    fov = hermite(ts, [k[3] for k in keys], t)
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
    return CFG["seconds"] * ease(i / (frames - 1))


def build(frames: int, width: int, height: int) -> str:
    os.makedirs(CFG["dir"], exist_ok=True)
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
        with open(os.path.join(CFG["dir"], f"cam{i:04d}.json"), "w", encoding="utf-8") as f:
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
        name = CFG["name"]
        lamp_args = "".join(
            f"--lamp {p[0]},{p[1]},{p[2]},{p[3]},{p[4]} " for p in CFG["lamps"]
        )
        lines.append(
            f"\"$B\" render --scene --camera sandbox/{name}/cam{i:04d}.json "
            f"--rig sandbox/mech.json --frame {t:.4f} "
            f"--focus {focus:.3f} --focal {CFG['focal']} --fstop {CFG['fstop']} "
            f"--sensor {CFG['sensor']} --dof 1 "
            f"--fog {CFG['fog']} --exposure {CFG['exposure']} "
            f"--key {CFG['key']} --fill {CFG['fill']} --env {CFG['env']} "
            f"--envmap sandbox/studio.hdr "
            f"{lamp_args}"
            f"--emissive {CFG.get('emissive', 1.0)} "
            f"{SPOT} "
            f"--shutter 8 --travel {travel:.4f} --pan {pan:.4f} "
            f"--out sandbox/{name}/f{i:04d}.png < sandbox/mech.pipe > /dev/null 2>&1"
        )
    lines.append("echo \"frames: $(ls sandbox/%s/f*.png | wc -l)\"" % CFG["name"])
    return "\n".join(lines) + "\n"


CFG = {
    "name": "shot",
    "dir": SHOT,
    "keys": KEYS,
    "seconds": SECONDS,
    "focal": 40,
    "fstop": 2.0,
    "sensor": 36,
    # The fog was 0.03 while the set was empty, because at that distance it only tinted the void.
    # Now there is a wall nine metres back, and fog on a surface the camera can see is a milky
    # backdrop: the black level of the first shot jumps the moment the wall exists. The haze is
    # there to separate the subject from the background, not to light the background.
    "fog": 0.008,
    "exposure": -1.66,
    "env": 0.55,
    # A third lamp, behind the subject and aimed at the wall. The backdrop is the one thing the two
    # shots cannot share: shot A fills the frame with it and shot B leaves it at the edges, so a single
    # wall brightness puts one shot under the black band and the other over it. A lamp that only shot A
    # has lifts the backdrop without touching B - per-shot control rather than a compromise both shots
    # lose.
    "lamps": LAMPS,
    "key": 1.2,
    "fill": 0.58,
}

CFG_B = {
    "name": "shotB",
    "dir": SHOT_B,
    "keys": KEYS_B,
    "seconds": SECONDS_B,
    # 85 mm on a 36 mm sensor. The long lens is the whole point: it compresses the set, throws the
    # far floor out of focus and makes the same dolly speed read slower than it is.
    "focal": 85,
    "fstop": 2.0,
    "sensor": 36,
    "fog": 0.03,
    # Shot B is a low angle into a lit floor, so it carries more of the practical's pool than the
    # first shot does; a third of a stop down keeps the floor off the top of the range.
    "exposure": -2.22,
    # And the environment sits well below half. The wall is nine metres back, and a sky-sized ambient
    # reaches every centimetre of it: at 0.55 the black level measured 2.8% in a band that needs 8,
    # because the backdrop was uniformly lit and nothing in the frame was allowed to be dark. A wall
    # at night falls off into nothing away from the practical, and the ambient is what decides how
    # fast.
    "env": 0.06,
    # The directional key is down to 0.42 of what shot A uses, and the lamps carry the subject. This
    # is not a look: a directional light has no distance, so it lights the wall behind the subject as
    # hard as the subject itself. Point lamps with a range do not. Trading one for the other is the
    # only way the backdrop is allowed to fall off at all.
    # Same trick as shot A, a third that only this shot has: the practical alone leaves the wall
    # half a point below the black band. A dim lamp behind the subject lifts it and gives the
    # shoulder line a rim at the same time.
    "lamps": LAMPS_B,
    "key": 0.42,
    "fill": 0.11,
}


# ---------------------------------------------------------------- shot C
#
# A close-up on the head, and the shot the materials have been waiting for. Shot A holds the whole
# machine, shot B stands under it, and neither shows the visor at more than thirty pixels tall -
# which means the emissive bounce on the cheek, the brass trim and the roughness difference between
# a pauldron and a knee cap are all invisible in both. A scene needs a close-up or it is a
# turntable.
#
# Shot C is an 85 mm at f/2.8 from about four and a half metres: shallow enough to lose the shoulder
# behind the head, stopped down enough that the visor and the jaw are both inside the depth of
# field, because a close-up where the eye is soft is a mistake nobody reshot their way out of.
KEYS_C = [
    (0.0, (0.62, -4.55, 3.26), (0.02, 0.0, 3.44), 16.0),
    (2.2, (0.46, -4.40, 3.34), (0.02, 0.0, 3.46), 16.2),
    (4.0, (0.26, -4.30, 3.41), (0.01, 0.0, 3.47), 16.4),
    (5.5, (0.08, -4.25, 3.48), (0.00, 0.0, 3.48), 16.6),
]
SECONDS_C = 5.5


CFG_C = {
    "name": "shotC",
    "dir": SHOT_C,
    "keys": KEYS_C,
    "seconds": SECONDS_C,
    "focal": 85,
    "fstop": 2.8,
    "sensor": 36,
    "fog": 0.010,
    # The close-up sits inside the pool of the key lamp, so it is exposed for the face and not for
    # the room. A third of a stop down from A keeps the visor at 1.7 from clipping the frame's small
    # highlight budget while the wall, now a smooth dark gradient behind the head, stays out of it.
    "exposure": -1.66,
    "env": 0.30,
    "lamps": LAMPS + [(0.0, 4.2, 3.4, 21.0, 9.5)],
    "key": 1.05,
    "fill": 0.30,
    # The dimmer on the practicals, for this shot only. At one stop of exposure the visor's radiance
    # lands just under white, so there is no clipped pixel anywhere in the frame and the highlight
    # band (0.01-0.5%) is missed by a few dozen pixels on three frames in five. Its radiance is a
    # material property and the two wide shots are already exposed for it, so the change is a gain
    # on the emissive surfaces - the control a gaffer would call for - and not a re-exposure.
    "emissive": 3.2,
}


# ---------------------------------------------------------------- shot D
#
# A low-angle push-in on the chest and head. Shot C is an 85 mm close-up on the visor;
# this one starts wider, from below the shoulder line at 70 mm, and closes onto the
# chest core and pauldrons while the right arm comes up. Same take as C, different
# coverage: the machine reads as tall because the horizon sits low and the camera keeps
# rising through the move. The near practical is dimmed from 45 to 24 because its specular
# hotspot sat on the arm in the low framing and pulled the eye off the face.
KEYS_D = [
    (0.0, (-2.30, -5.55, 1.33), (0.0, 0.0, 2.72), 28.8),
    (0.9, (-2.05, -5.35, 1.45), (0.0, 0.0, 2.80), 28.8),
    (1.8, (-1.58, -4.90, 1.62), (0.0, 0.0, 2.90), 28.8),
    (2.8, (-1.08, -3.95, 1.87), (0.0, 0.0, 3.00), 28.8),
]
SECONDS_D = 2.8
LAMPS_D = [
    (0.9, -3.2, 7.2, 150.0, 8.5),
    (2.2, -4.6, 1.2, 24.0, 9.0),
    (0.0, 4.2, 3.4, 21.0, 9.5),
]
CFG_D = {
    "name": "shotD",
    "dir": SHOT_D,
    "keys": KEYS_D,
    "seconds": SECONDS_D,
    "focal": 70,
    "fstop": 2.8,
    "sensor": 36,
    "fog": 0.010,
    # The low framing puts the chest core and visor on the centre axis and the floor lamp
    # behind the arm. At shot C's -1.66/3.2 the core clipped 0.53% of the frame and the
    # mid-move black level fell to 7.81%. -1.78 and emissive 1.8 hold every sampled worst
    # frame inside both bands with margin (black 8.28-17.53%, highlight 0.36-0.49%).
    "exposure": -1.78,
    "env": 0.30,
    "lamps": LAMPS_D,
    "key": 1.05,
    "fill": 0.30,
    "emissive": 1.8,
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--shot", default="a", choices=["a", "b", "c", "d"])
    ap.add_argument("--frames", type=int, default=0)
    ap.add_argument("--width", type=int, default=0)
    ap.add_argument("--height", type=int, default=0)
    args = ap.parse_args()
    global CFG
    if args.shot == "b":
        CFG = CFG_B
        frames = args.frames or int(SECONDS_B * FPS)
        width, height = args.width or 848, args.height or 356
    elif args.shot == "c":
        CFG = CFG_C
        frames = args.frames or int(SECONDS_C * FPS)
        width, height = args.width or 848, args.height or 356
    elif args.shot == "d":
        CFG = CFG_D
        frames = args.frames or int(SECONDS_D * FPS)
        width, height = args.width or 848, args.height or 356
    else:
        frames = args.frames or int(SECONDS * FPS)
        width, height = args.width or 480, args.height or 600
    text = build(frames, width, height)
    path = os.path.join(CFG["dir"], "render.sh")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(
        f"shot {args.shot}: {frames} frames ({frames / FPS:.1f} s at {FPS} fps) "
        f"at {width}x{height}, {CFG['focal']} mm f/{CFG['fstop']}"
    )


if __name__ == "__main__":
    main()
