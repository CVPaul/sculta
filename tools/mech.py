"""Emit sandbox/mech.pipe and sandbox/mech.json: a rigged mecha.

The pipe language has no loops, no functions and no way to place a part eight times without
copying it eight times, so the assembly lives here. Every part is named after the joint that
will drive it, because that is the whole contract between the modeller and the rig.

Proportions are deliberate: roughly seven heads tall with a heavy upper body, which is what
makes a machine read as a machine and not as a man in armour.
"""
import math
import sys

OUT_PIPE = "sandbox/mech.pipe"
OUT_RIG = "sandbox/mech.json"

# Both knees bent, weight on the right leg. Linear keys at t=0 so the whole clip is the pose.
BEND_CHANNELS = """    { "joint": "thigh_r", "easing": "linear", "keys": [[0, -16]] },
    { "joint": "shin_r",  "easing": "linear", "keys": [[0, 54]] },
    { "joint": "ankle_r", "easing": "linear", "keys": [[0, -38]] },
    { "joint": "thigh_l", "easing": "linear", "keys": [[0, 10]] },
    { "joint": "shin_l",  "easing": "linear", "keys": [[0, 28]] },
    { "joint": "ankle_l", "easing": "linear", "keys": [[0, -38]] },
"""

# ---------------------------------------------------------------- materials
ARMOUR = 'color=(0.47, 0.50, 0.57), metallic=0.70, roughness=0.46, texture="sandbox/panel.png"'
ARMOUR_DARK = 'color=(0.31, 0.33, 0.38), metallic=0.62, roughness=0.52, texture="sandbox/panel.png"'
# Trim is brass, not gold: gold on a 0.9 m plate reads as a sticker outline, brass catches a
# thin highlight and stays metal.
BRASS = 'color=(0.44, 0.34, 0.17), metallic=0.88, roughness=0.34'
JOINT = 'color=(0.17, 0.18, 0.21), metallic=0.70, roughness=0.55'
GLOW = 'color=(0.60, 0.28, 0.10), metallic=0.0, roughness=0.40, emissive=(1.0, 0.55, 0.20), emissive_strength=1.70'


def bevel_box(name, size, at, bevel_w, mat, beveled=True, tag=None, uv=False):
    """One beveled box part, moved into place.

    `uv` is either False, True, or a panel density in repeats per metre. A chart always
    spans 0..1 whatever the part's size, so a fixed density has to be converted here: a
    1.34 m torso and a 0.30 m upper arm get very different tile counts for the same look.
    """
    sx, sy, sz = size
    x, y, z = at
    head = f"{name} = box({sx}, {sy}, {sz})"
    body = []
    if beveled:
        body.append(f"  | bevel(all, {bevel_w}, 2)")
    if uv:
        # Charts have to exist before the material that samples them. Without UVs the
        # renderer ignores the image without complaint and the plate is a flat colour again.
        if uv is True:
            body.append("  | unwrap()")
        else:
            span = max(sx, sy, sz)
            body.append(f"  | unwrap(tile={round(span * float(uv), 3)})")
    body.append(f'  | mat("{tag or name}", {mat})')
    body.append(f"  | move({x}, {y}, {z})")
    return head + "\n" + "\n".join(body)


def cyl(name, r, h, at, axis, mat, tag=None):
    """A cylinder laid along `axis` ('x' or 'y' or 'z')."""
    x, y, z = at
    rot = {"x": "rot(0, 90, 0)", "y": "rot(90, 0, 0)", "z": ""}[axis]
    lines = [f"{name} = cylinder({r}, {h})", f'  | mat("{tag or name}", {mat})']
    if rot:
        lines.append(f"  | {rot}")
    lines.append(f"  | move({x}, {y}, {z})")
    return "\n".join(lines)


# ---------------------------------------------------------------- pauldron
PN = 22


def pauldron_sections():
    secs = []
    for i in range(9):
        u = i / 8.0
        rise = 0.46 * math.sin(u * math.pi / 2.0)
        r_out = 0.62 - 0.20 * (1.0 - math.cos(u * math.pi / 2.0))
        r_in = r_out - (0.16 - 0.05 * u)
        spread = math.radians(96.0 - 26.0 * u)
        outer = [(r_out * math.sin(-spread + 2 * spread * k / (PN - 1)),
                  r_out * math.cos(-spread + 2 * spread * k / (PN - 1))) for k in range(PN)]
        inner = [(r_in * math.sin(spread - 2 * spread * k / (PN - 1)),
                  r_in * math.cos(spread - 2 * spread * k / (PN - 1))) for k in range(PN)]
        secs.append((rise, outer + inner))
    return secs


def fmt(pts):
    return ", ".join(f"({x:.4f},{y:.4f})" for x, y in pts)


def pauldron(name, side):
    """`side` is +1 for the right shoulder, -1 for the left."""
    secs = pauldron_sections()
    body = ",\n  ".join(f"({z:.4f}, [{fmt(p)}])" for z, p in secs)
    # The arch opens along +Y; turn it so it opens outward from the shoulder, then drop it
    # onto the joint. Mirroring is a rotation about Z rather than a scale, so the winding
    # stays outward-facing and the mesh stays watertight.
    yaw = 90.0 * side
    return (
        f"pad_{name} = loft([\n  {body}\n], segs=96)\n"
        f"  | smooth(38)\n"
        f'  | mat("armour", {ARMOUR})\n'
        f"  | rot(0, 0, {yaw})\n"
        f"  | move({0.95 * side}, 0, 2.92)"
    )


def build():
    parts = []
    add = parts.append

    add("ground = box(9.0, 9.0, 0.2)\n"
        # A night exterior has a dark ground and a lit subject. A mid-grey ground lit by the
        # fill sits above the black level everywhere, and then no exposure setting gets the
        # black level into the band: the frame has no dark area left to have any.
        '  | mat("ground", color=(0.085, 0.090, 0.105), metallic=0.0, roughness=0.94)\n'
        "  | move(0, 0, -0.10)")

    # ---- core
    add(bevel_box("pelvis", (0.86, 0.62, 0.42), (0, 0, 1.86), 0.06, ARMOUR_DARK, uv=1.7))
    add(bevel_box("waist", (0.52, 0.44, 0.26), (0, 0, 2.12), 0.04, JOINT))
    add(bevel_box("torso", (1.34, 0.78, 0.86), (0, 0, 2.62), 0.09, ARMOUR, uv=1.7))
    # Layered breastplate. The plate itself is armour, not gold: a 0.9 m slab of gold in a dark
    # hangar reads as a sheet of cardboard, which is exactly what the close-ups were showing.
    # Gold is trim and a frame, so it catches a highlight instead of being one flat tone.
    add(bevel_box("chest", (0.94, 0.15, 0.58), (0, -0.45, 2.68), 0.05, ARMOUR, uv=1.7))
    add(bevel_box("chest_trim_t", (0.90, 0.045, 0.05), (0, -0.53, 2.94), 0.012, BRASS, beveled=False))
    add(bevel_box("chest_trim_l", (0.05, 0.045, 0.50), (-0.44, -0.53, 2.66), 0.012, BRASS, beveled=False))
    add(bevel_box("chest_trim_r", (0.05, 0.045, 0.50), (0.44, -0.53, 2.66), 0.012, BRASS, beveled=False))
    # The core sits inside a recessed housing rather than floating on the plate.
    add(bevel_box("core_frame", (0.30, 0.11, 0.36), (0, -0.50, 2.56), 0.03, JOINT))
    add(bevel_box("core", (0.125, 0.09, 0.185), (0, -0.555, 2.56), 0.02, GLOW, beveled=False))
    # Louvres either side of the core: the plate is 0.9 m across and a flat face that size is
    # what makes a mecha look like a toy. Real armour is never one uninterrupted surface.
    for i, z in enumerate((2.86, 2.77, 2.36)):
        for side, tag in ((1, "r"), (-1, "l")):
            add(
                bevel_box(
                    f"chest_louvre_{tag}{i}",
                    (0.24, 0.055, 0.030),
                    (0.27 * side, -0.525, z),
                    0.008,
                    JOINT,
                    beveled=False,
                )
            )
    add(bevel_box("chest_low", (0.72, 0.13, 0.22), (0, -0.46, 2.28), 0.03, ARMOUR_DARK, uv=1.7))
    # Spine vents.
    add(bevel_box("vent_l", (0.18, 0.10, 0.34), (-0.38, 0.40, 2.62), 0.02, JOINT, beveled=False))
    add(bevel_box("vent_r", (0.18, 0.10, 0.34), (0.38, 0.40, 2.62), 0.02, JOINT, beveled=False))
    add(bevel_box("collar", (0.44, 0.40, 0.18), (0, 0, 3.12), 0.04, JOINT))

    # ---- neck: a column with rings, not a gap
    # The head used to sit on top of the collar with nothing between, so in a wide shot the whole
    # figure read as a box balanced on a stick. A neck is cheap - two cylinders - and it is the
    # difference between a machine and a stack of boxes.
    add(cyl("neck_low", 0.165, 0.055, (0, 0, 3.06), "z", ARMOUR_DARK))
    add(cyl("neck", 0.115, 0.26, (0, 0, 3.17), "z", JOINT))
    add(cyl("neck_top", 0.155, 0.05, (0, 0, 3.27), "z", ARMOUR_DARK))
    add(bevel_box("yoke", (0.42, 0.36, 0.10), (0, 0, 2.99), 0.03, ARMOUR_DARK, uv=1.7))

    # ---- head
    add(bevel_box("head", (0.44, 0.50, 0.40), (0, 0, 3.44), 0.05, ARMOUR, uv=1.7))
    # Jaw and cheek plates break the box's silhouette without touching its width.
    add(bevel_box("jaw", (0.34, 0.44, 0.09), (0, -0.02, 3.245), 0.025, ARMOUR_DARK, uv=1.7))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box(f"cheek_{tag}", (0.06, 0.13, 0.19), (0.205 * side, -0.20, 3.36), 0.015, ARMOUR, uv=1.7))
        add(bevel_box(f"ear_{tag}", (0.05, 0.18, 0.15), (0.245 * side, 0.04, 3.45), 0.012, ARMOUR_DARK))
    # The visor sits in a dark recess so its edges are defined by the frame, not by the glow.
    add(bevel_box("visor_frame", (0.32, 0.06, 0.13), (0, -0.235, 3.48), 0.012, JOINT, beveled=False))
    add(bevel_box("visor", (0.24, 0.055, 0.042), (0, -0.26, 3.48), 0.01, GLOW, beveled=False))
    add(bevel_box("crest", (0.06, 0.34, 0.16), (0, 0.02, 3.68), 0.02, BRASS, beveled=False))

    # Two hot status pips under the shoulder housings. They exist for a measured reason: from
    # eight metres the visor is about twenty pixels wide and does not clip, so a wide frame had
    # no pixel anywhere near the top of the range and read as a photo of grey shapes. Moved up
    # beside the head they read as eyes, which is a worse design, so they stay low and mostly
    # hidden behind the pauldrons and contribute two clipped specks on the silhouette.
    PIPS = (
        'color=(0.9, 0.95, 1.0), metallic=0.0, roughness=0.30, '
        'emissive=(0.75, 0.90, 1.0), emissive_strength=5.0'
    )
    for side, tag in ((1, "r"), (-1, "l")):
        add(
            bevel_box(
                f"pip_{tag}", (0.05, 0.05, 0.05), (0.72 * side, -0.375, 3.00), 0.008, PIPS, beveled=False
            )
        )

    # ---- arms (mirrored by sign)
    for side, tag in ((1, "r"), (-1, "l")):
        add(cyl(f"shoulder_{tag}", 0.24, 0.40, (0.95 * side, 0, 2.92), "x", JOINT))
        # A ball at the pivot, so the joint is covered from every angle. A cylinder axle
        # only covers the axis it points along: swing the arm and daylight appears between
        # the torso and the top of the upper arm. Every real mecha design solves this the
        # same way, which is why they all have ball shoulders.
        add(
            f'ball_{tag} = sphere(0.275, segs=24)\n'
            f"  | mat(\"JOINT\", color=(0.20, 0.22, 0.26), metallic=0.72, roughness=0.44)\n"
            f"  | move({0.95 * side:.3f}, 0, 2.92)"
        )
        add(pauldron(tag, side))
        # The socket bridges torso to shoulder. The torso ends at x = 0.67 and the shoulder
        # cylinder starts at 0.75, and an 8 cm hole into a black background is the one defect
        # that survives every lighting setting: it is a hole, not a shadow.
        add(
            bevel_box(
                f"socket_{tag}", (0.24, 0.36, 0.36), (0.72 * side, 0, 2.90), 0.04, ARMOUR_DARK, uv=1.7
            )
        )
        add(bevel_box(f"upper_{tag}", (0.30, 0.32, 0.62), (1.02 * side, 0, 2.44), 0.04, ARMOUR, uv=1.7))
        add(cyl(f"elbow_{tag}", 0.15, 0.32, (1.02 * side, 0, 2.06), "x", JOINT))
        # An elbow guard on the outside of the joint: the bare hinge cylinder reads as a lump
        # stuck between two boxes, and the arm is the part of the silhouette a camera sees
        # against the background most of the time.
        add(bevel_box(f"elbow_guard_{tag}", (0.11, 0.30, 0.30), (1.21 * side, 0, 2.06), 0.03, ARMOUR, uv=1.7))
        add(bevel_box(f"fore_{tag}", (0.26, 0.28, 0.60), (1.02 * side, 0, 1.72), 0.035, ARMOUR_DARK, uv=1.7))
        add(cyl(f"wrist_{tag}", 0.115, 0.07, (1.02 * side, 0, 1.43), "z", JOINT))
        add(bevel_box(f"hand_{tag}", (0.22, 0.26, 0.26), (1.02 * side, 0, 1.30), 0.03, JOINT))

    # ---- legs
    #
    # The legs were the last part of the figure still shaped like the primitives it is made of: a
    # thigh box, a bare knee cylinder, a shin box, and a foot. Nothing overlapped, so the knee read
    # as a hinge with two crates hanging off it, and the foot read as a brick because it was one.
    # A leg reads as a leg when the pieces overlap and when each joint has something in front of it.
    for side, tag in ((1, "r"), (-1, "l")):
        x = 0.36 * side
        add(cyl(f"hip_{tag}", 0.18, 0.30, (0.34 * side, 0, 1.78), "x", JOINT))
        # A ball inside the hip ring, left with the pelvis when the leg rotates. Without it a lifted
        # thigh uncovers the ring as a flat disc and the socket reads as a cut in the model.
        add(f'hip_ball_{tag} = sphere(0.185, segs=24)\n  | mat("hip_ball_{tag}", {JOINT})\n'
            f"  | move({x}, 0, 1.78)")
        add(bevel_box(f"hip_collar_{tag}", (0.42, 0.44, 0.14), (x, 0, 1.83), 0.03, BRASS))
        add(bevel_box(f"thigh_{tag}", (0.38, 0.40, 0.72), (x, 0, 1.30), 0.045, ARMOUR, uv=1.7))
        # A plate across the front of the thigh, overlapping the hip above and the knee guard below,
        # so no single edge runs unbroken from hip to knee.
        add(bevel_box(f"thigh_plate_{tag}", (0.34, 0.09, 0.60), (x, -0.20, 1.28), 0.04, ARMOUR, uv=1.7))
        add(bevel_box(f"thigh_trim_{tag}", (0.07, 0.03, 0.44), (x, -0.245, 1.28), 0.012, ARMOUR_DARK))
        add(cyl(f"knee_{tag}", 0.19, 0.30, (x, 0, 0.90), "x", JOINT))
        # Same argument as the hip ball, and the bend test is what found it: at 54 degrees the knee
        # cylinder's own end cap turned to face the camera as a bare flat disc. The ball rides with
        # the thigh, so the joint stays a sphere from every angle the shin leaves open.
        add(f'knee_ball_{tag} = sphere(0.20, segs=28)\n  | mat("knee_ball_{tag}", {JOINT})\n'
            f"  | move({x}, 0, 0.90)")
        # The patella: the piece that hides the hinge. It reaches above and below the knee axis, so
        # however the leg bends later there is armour in front of the joint instead of a gap.
        add(bevel_box(f"knee_guard_{tag}", (0.34, 0.19, 0.38), (x, -0.20, 0.89), 0.05, ARMOUR, uv=1.7))
        add(bevel_box(f"knee_cap_{tag}", (0.14, 0.06, 0.15), (x, -0.28, 0.90), 0.025, BRASS))
        add(bevel_box(f"shin_{tag}", (0.34, 0.36, 0.70), (x, -0.02, 0.54), 0.04, ARMOUR_DARK, uv=1.7))
        # A calf at the back: the leg is a wedge, not a column, and from a low angle the back of the
        # shin is what the camera sees against the floor.
        add(bevel_box(f"calf_{tag}", (0.28, 0.17, 0.46), (x, 0.16, 0.55), 0.04, ARMOUR_DARK, uv=1.7))
        add(bevel_box(f"shin_plate_{tag}", (0.28, 0.07, 0.52), (x, -0.21, 0.56), 0.035, ARMOUR, uv=1.7))
        add(cyl(f"ankle_{tag}", 0.10, 0.26, (x, 0, 0.20), "x", JOINT))
        add(bevel_box(f"ankle_collar_{tag}", (0.31, 0.33, 0.09), (x, 0, 0.24), 0.025, BRASS))
        # Heel and toe instead of one brick: a foot has a break in it, and that break is most of what
        # makes a foot read as a foot in a wide shot.
        add(bevel_box(f"heel_{tag}", (0.34, 0.28, 0.20), (x, 0.10, 0.10), 0.03, JOINT))
        add(bevel_box(f"toe_{tag}", (0.34, 0.36, 0.16), (x, -0.26, 0.08), 0.03, ARMOUR_DARK, uv=1.7))

    # The set. This call was missing for a long time and nothing failed: `set_dressing()` was
    # defined, documented and never invoked, so every frame of every shot had no practical, no wall
    # and no reference for scale. Dead code that looks like a feature is worse than no code.
    add(set_dressing())

    return "\n\n".join(parts) + "\n"


def rig():
    """Joints for the head, both arms and both legs.

    The legs are jointed but their channels are absent from this rig: they are planted for the shot.
    `BEND_CHANNELS` below is the variant used to *look* at the knee under load, because a patella
    placed on a straightened leg is a guess until somebody bends it.
    """
    return """{
  "degrees": true,
  "joints": [
    { "name": "head",     "axis": [0, 0, 1], "pivot": [0, 0, 3.24], "limits": [-40, 40],
      "carries": ["visor", "visor_frame", "crest", "jaw", "ear_r", "ear_l", "cheek_r", "cheek_l"] },
    { "name": "upper_r",  "parent": "head",  "axis": [0, 1, 0], "pivot": [0.95, 0, 2.92], "limits": [-70, 30],
      "carries": ["shoulder_r", "pad_r", "ball_r", "socket_r"] },
    { "name": "fore_r",   "parent": "upper_r", "axis": [0, 1, 0], "pivot": [1.02, 0, 2.06], "limits": [0, 115],
      "carries": ["elbow_r", "elbow_guard_r", "wrist_r", "hand_r"] },
    { "name": "upper_l",  "parent": "head",  "axis": [0, 1, 0], "pivot": [-0.95, 0, 2.92], "limits": [-70, 30],
      "carries": ["shoulder_l", "pad_l", "ball_l", "socket_l"] },
    { "name": "fore_l",   "parent": "upper_l", "axis": [0, 1, 0], "pivot": [-1.02, 0, 2.06], "limits": [0, 115],
      "carries": ["elbow_l", "elbow_guard_l", "wrist_l", "hand_l"] },

    { "name": "thigh_r",  "axis": [1, 0, 0], "pivot": [0.36, 0, 1.78], "limits": [-40, 70],
      "carries": ["thigh_r", "thigh_plate_r", "thigh_trim_r", "knee_r", "knee_ball_r", "knee_guard_r", "knee_cap_r",
                  "shin_r", "calf_r", "shin_plate_r", "ankle_r", "ankle_collar_r", "heel_r", "toe_r"] },
    { "name": "shin_r",   "parent": "thigh_r", "axis": [1, 0, 0], "pivot": [0.36, 0, 0.90], "limits": [0, 115],
      "carries": ["knee_guard_r", "knee_cap_r", "shin_r", "calf_r", "shin_plate_r",
                  "ankle_r", "ankle_collar_r", "heel_r", "toe_r"] },
    { "name": "ankle_r",  "parent": "shin_r", "axis": [1, 0, 0], "pivot": [0.36, 0, 0.20], "limits": [-45, 45],
      "carries": ["heel_r", "toe_r"] },
    { "name": "thigh_l",  "axis": [1, 0, 0], "pivot": [-0.36, 0, 1.78], "limits": [-40, 70],
      "carries": ["thigh_l", "thigh_plate_l", "thigh_trim_l", "knee_l", "knee_ball_l", "knee_guard_l", "knee_cap_l",
                  "shin_l", "calf_l", "shin_plate_l", "ankle_l", "ankle_collar_l", "heel_l", "toe_l"] },
    { "name": "shin_l",   "parent": "thigh_l", "axis": [1, 0, 0], "pivot": [-0.36, 0, 0.90], "limits": [0, 115],
      "carries": ["knee_guard_l", "knee_cap_l", "shin_l", "calf_l", "shin_plate_l",
                  "ankle_l", "ankle_collar_l", "heel_l", "toe_l"] },
    { "name": "ankle_l",  "parent": "shin_l", "axis": [1, 0, 0], "pivot": [-0.36, 0, 0.20], "limits": [-45, 45],
      "carries": ["heel_l", "toe_l"] }
  ],
  "channels": [
    { "joint": "head",    "easing": "smooth", "keys": [[0, 0], [3.2, -12], [7.4, 6], [11.0, 0]] },
    { "joint": "upper_r", "easing": "smooth", "keys": [[0, 0], [2.6, -16], [6.0, -16], [9.6, 0]] },
    { "joint": "fore_r",  "easing": "smooth", "keys": [[0, 0], [3.0, 62], [6.4, 40], [9.6, 0]] },
    { "joint": "upper_l", "easing": "smooth", "keys": [[0, 0], [3.4, 14], [8.2, 0]] },
    { "joint": "fore_l",  "easing": "smooth", "keys": [[0, 0], [3.6, 48], [8.6, 10], [11.4, 0]] }
  ]
}
"""


def set_dressing():
    """A practical light on the hangar wall, behind the mecha.

    Not decoration. Every wide frame of this shot measured zero clipped pixels: nothing in the
    frame was bright enough to reach the top of the range, which reads on screen as a photo of
    grey shapes rather than as a lit set. A practical puts a clipped source in the frame, gives
    the background something to be measured against, and is what a real hangar has anyway.
    """
    out = []
    strip = (
        'color=(0.9, 0.94, 1.0), metallic=0.0, roughness=0.35, '
        'emissive=(0.86, 0.93, 1.0), emissive_strength=2.4'
    )
    # Off to one side and close enough to read: a practical behind the subject is hidden by the
    # subject. This one stands in the room beside it, which is also what gives the wide shot a
    # second depth plane.
    out.append(bevel_box("set_strip", (0.14, 0.12, 1.60), (2.55, 3.30, 1.30), 0.03, strip, uv=False))
    housing = "color=(0.06, 0.065, 0.075), metallic=0.5, roughness=0.62"
    out.append(bevel_box("set_head", (0.52, 0.34, 0.30), (2.55, 3.30, 2.96), 0.03, housing))
    out.append(bevel_box("set_base", (0.62, 0.44, 0.16), (2.55, 3.30, 0.20), 0.03, housing))
    # A wall, nine metres back. Without it every wide frame is a figure floating in a void: the
    # black level of the second shot measured 40% against a band that stops at 20, because four
    # fifths of the frame was nothing at all. A wall is not decoration - it is the surface the
    # practical has to light, the thing the fog sits in front of, and the place where the floor's
    # far edge gets to meet something. It is 0.05 and not 0.115 because the first attempt lit the
    # whole backdrop and took the black level to 0.4%: a wall in a night set is darker than the
    # subject, always, or the subject stops being the subject.
    wall = 'color=(0.15, 0.155, 0.17), metallic=0.10, roughness=0.90, texture="sandbox/panel.png"'
    out.append(bevel_box("set_wall", (30.0, 0.30, 11.0), (0.0, 9.00, 5.35), 0.02, wall, uv=0.55))
    # A conduit across the wall at shoulder height, so the wall has a line in it and the camera has
    # something to measure its own movement against.
    conduit = "color=(0.20, 0.18, 0.15), metallic=0.80, roughness=0.42"
    out.append(bevel_box("set_conduit", (30.0, 0.16, 0.16), (0.0, 8.82, 2.90), 0.03, conduit))
    # Two crates against the wall. Scale needs objects of known size standing next to the subject; a
    # bare wall gives the eye nothing to compare the mecha against.
    out.append(bevel_box("set_crate_a", (1.10, 0.90, 0.90), (-4.20, 8.00, 0.45), 0.04, housing))
    out.append(bevel_box("set_crate_b", (0.80, 0.80, 0.80), (-3.10, 8.30, 0.40), 0.04, housing))
    return "\n".join(out)


def main():
    with open(OUT_PIPE, "w", encoding="utf-8") as f:
        f.write("# Generated by tools/mech.py - do not hand-edit.\n\n")
        f.write(build())
    with open(OUT_RIG, "w", encoding="utf-8") as f:
        f.write(rig())
    # The same rig with both knees bent, for looking at the joint rather than for shooting. A
    # patella that only ever gets seen on a straight leg is an assumption with a mesh on it.
    bent = rig().replace(
        '  "channels": [\n',
        '  "channels": [\n'
        + BEND_CHANNELS,
        1,
    )
    with open(OUT_RIG.replace(".json", "-bend.json"), "w", encoding="utf-8") as f:
        f.write(bent)
    print(f"wrote {OUT_PIPE}, {OUT_RIG} and the bent-knee variant")


if __name__ == "__main__":
    main()
