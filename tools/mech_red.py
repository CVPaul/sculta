"""Emit sandbox/mechR.pipe: red heavy-assault mecha, first blockout.

This is a new model, separate from tools/mech.py. It targets the silhouette of the
red desert mecha reference: narrow waist, wide chest, oversized curved pauldrons,
heavy forearms and thighs, glowing core/visor, gun in the screen-left hand.

The first pass focuses on mass and silhouette. Parts are named for a future rig;
nothing here reads the old rig, and no renderer code is touched.
"""
import json
import math
import re

OUT_PIPE = "sandbox/mechR.pipe"
OUT_RIG = "sandbox/mechR.json"
OUT_POSE = "sandbox/mechR-pose.json"
HEAD_DROP = 0.17
LEG_LIFT = 0.12
SHIN_LIFT = 0.06
TORSO_DROP = 0.06
SHIN_STRETCH = 1.08
SHIN_EXT = (1.29 + SHIN_LIFT - 0.32) * (SHIN_STRETCH - 1.0)
SHIN_KNEE_Z = 0.32 + (1.29 + SHIN_LIFT - 0.32) * SHIN_STRETCH
THIGH_STRETCH = 1.05
THIGH_EXT = (2.08 + LEG_LIFT + SHIN_LIFT + SHIN_EXT - SHIN_KNEE_Z) * (THIGH_STRETCH - 1.0)

MATERIALS = {
    "red": 'color=(1.0, 1.0, 1.0), metallic=0.28, roughness=0.50, texture="sandbox/red_wear.png", orm="sandbox/red_wear_orm.png", normal_map="sandbox/red_wear_normal.png", normal_scale=0.8',
    "red_mid": 'color=(0.80, 0.80, 0.80), metallic=0.28, roughness=0.50, texture="sandbox/red_wear.png", orm="sandbox/red_wear_orm.png", normal_map="sandbox/red_wear_normal.png", normal_scale=0.8',
    "red_dark": 'color=(0.43, 0.085, 0.06), metallic=0.36, roughness=0.52',
    "frame": 'color=(0.10, 0.105, 0.12), metallic=0.65, roughness=0.50',
    "black": 'color=(0.022, 0.022, 0.025), metallic=0.10, roughness=0.80',
    "steel": 'color=(0.40, 0.42, 0.45), metallic=0.88, roughness=0.35',
    "glow": 'color=(1.0, 0.20, 0.03), metallic=0.0, roughness=0.35, emissive=(1.0, 0.20, 0.04), emissive_strength=2.4',
    "glow_hot": 'color=(1.0, 0.80, 0.50), metallic=0.0, roughness=0.30, emissive=(1.0, 0.75, 0.40), emissive_strength=6.5',
    "ground": 'color=(0.055, 0.058, 0.065), metallic=0.0, roughness=0.92',
}


def v(x):
    return f"{x:.4f}"


def mat(name, key, uv_tile=None):
    uv = ""
    if key in ("red", "red_mid") and uv_tile is not None:
        uv = f"  | unwrap(tile={round(max(uv_tile, 0.1), 3)})\n"
    return uv + f'  | mat("{name}", {MATERIALS[key]})'


def bevel_box(name, size, at, bevel_w, key, rot=None, segs=2, cutouts=None):
    sx, sy, sz = size
    x, y, z = at
    span = max(sx, sy, sz)
    lines = [f"{name} = box({v(sx)}, {v(sy)}, {v(sz)})"]
    if bevel_w > 0:
        lines.append(f"  | bevel(all, {v(bevel_w)}, {segs})")
    for item in cutouts or ():
        csx, csy, csz, cx, cy, cz = item
        lines.append(
            f"  | cut(box({v(csx)}, {v(csy)}, {v(csz)}), "
            f"at=({v(cx)}, {v(cy)}, {v(cz)}))"
        )
    lines.append(mat(name, key, 1.6 * span))
    if rot is not None:
        lines.append(f"  | rot({v(rot[0])}, {v(rot[1])}, {v(rot[2])})")
    lines.append(f"  | move({v(x)}, {v(y)}, {v(z)})")
    return "\n".join(lines)


def cyl(name, r, h, at, axis, key, segs=32, cutouts=None):
    x, y, z = at
    lines = [f"{name} = cylinder({v(r)}, {v(h)}, segs={segs})"]
    for item in cutouts or ():
        csx, csy, csz, cx, cy, cz = item
        lines.append(
            f"  | cut(box({v(csx)}, {v(csy)}, {v(csz)}), "
            f"at=({v(cx)}, {v(cy)}, {v(cz)}))"
        )
    lines.append(mat(name, key, 3.2 * r + 1.6 * h))
    rot = {"x": "rot(0, 90, 0)", "y": "rot(90, 0, 0)", "z": None}[axis]
    if rot:
        lines.append(f"  | {rot}")
    lines.append(f"  | move({v(x)}, {v(y)}, {v(z)})")
    return "\n".join(lines)


def sphere(name, r, at, key, segs=24):
    return f"{name} = sphere({v(r)}, segs={segs})\n{mat(name, key, 3.2 * r)}\n  | move({v(at[0])}, {v(at[1])}, {v(at[2])})"


def torus(name, big, small, at, key, axis="z", segs=40, rings=18, cutouts=None):
    x, y, z = at
    lines = [f"{name} = torus({v(big)}, {v(small)}, segs={segs}, rings={rings})"]
    for item in cutouts or ():
        csx, csy, csz, cx, cy, cz = item
        lines.append(
            f"  | cut(box({v(csx)}, {v(csy)}, {v(csz)}), "
            f"at=({v(cx)}, {v(cy)}, {v(cz)}))"
        )
    lines.append(mat(name, key, 3.2 * (big + small)))
    rot = {"x": "rot(0, 90, 0)", "y": "rot(90, 0, 0)", "z": None}[axis]
    if rot:
        lines.append(f"  | {rot}")
    lines.append(f"  | move({v(x)}, {v(y)}, {v(z)})")
    return "\n".join(lines)


def tube(name, pts, r, key):
    body = ", ".join(f"({v(x)},{v(y)},{v(z)})" for x, y, z in pts)
    span = max(
        max(p[0] for p in pts) - min(p[0] for p in pts),
        max(p[1] for p in pts) - min(p[1] for p in pts),
        max(p[2] for p in pts) - min(p[2] for p in pts),
        2.0 * r,
    )
    return f"{name} = tube([{body}], r={v(r)})\n" + mat(name, key, 1.6 * span)


def bolt(name, x, y, z, key="steel", r=0.020, h=0.020):
    return cyl(name, r, h, (x, y, z), "y", key, segs=12)


def superellipse(rx, ry, n, power):
    pts = []
    for i in range(n):
        a = 2.0 * math.pi * i / n
        c, s = math.cos(a), math.sin(a)
        pts.append(
            (
                rx * math.copysign(abs(c) ** (2.0 / power), c),
                ry * math.copysign(abs(s) ** (2.0 / power), s),
            )
        )
    return pts


def loft_round(name, profile, at, key, power=3.5, n=24, segs=64, smooth=38):
    """profile entries are (z, rx, ry, y_offset) in world z."""
    secs = []
    for z, rx, ry, yoff in profile:
        pts = [(x, y + yoff) for x, y in superellipse(rx, ry, n, power)]
        body = ", ".join(f"({v(x)},{v(y)})" for x, y in pts)
        secs.append(f"  ({v(z)}, [{body}])")
    x, y, z = at
    span = max(
        max(2.0 * rx for _, rx, _, _ in profile),
        max(2.0 * ry for _, _, ry, _ in profile),
        max(row[0] for row in profile) - min(row[0] for row in profile),
    )
    return (
        f"{name} = loft([\n" + ",\n".join(secs) + f"\n], segs={segs})\n"
        f"  | smooth({smooth})\n"
        + mat(name, key, 1.6 * span)
        + f"\n  | move({v(x)}, {v(y)}, {v(z)})"
    )


def pauldron(name, side, at_x, at_z, rise=0.56, r0=0.64, r1=0.48,
             thick0=0.20, thick1=0.13, spread0=100.0, spread1=74.0,
             n=26, steps=12):
    """Curved shoulder shell, adapted from the old pauldron loft but scaled up.

    The section is an arc plus its inner offset; yawing it 90*side makes the arch
    open outward from the shoulder joint.
    """
    secs = []
    for i in range(steps):
        u = i / (steps - 1)
        z = rise * math.sin(u * math.pi / 2.0)
        r_out = r0 - (r0 - r1) * (1.0 - math.cos(u * math.pi / 2.0))
        r_in = r_out - (thick0 - (thick0 - thick1) * u)
        spread = math.radians(spread0 - (spread0 - spread1) * u)
        outer = [
            (
                r_out * math.sin(-spread + 2.0 * spread * k / (n - 1)),
                r_out * math.cos(-spread + 2.0 * spread * k / (n - 1)),
            )
            for k in range(n)
        ]
        inner = [
            (
                r_in * math.sin(spread - 2.0 * spread * k / (n - 1)),
                r_in * math.cos(spread - 2.0 * spread * k / (n - 1)),
            )
            for k in range(n)
        ]
        body = ", ".join(f"({v(x)},{v(y)})" for x, y in outer + inner)
        secs.append(f"  ({v(z)}, [{body}])")
    yaw = 90.0 * side
    return (
        f"{name} = loft([\n" + ",\n".join(secs) + "\n], segs=96)\n"
        "  | smooth(38)\n"
        + mat(name, "red")
        + f"\n  | rot(0, 0, {v(yaw)})\n  | move({v(at_x * side)}, 0, {v(at_z)})"
    )


def pauldron_cap(name, side, at_x, at_z, x0=-0.16, x1=0.40, steps=14, n=30,
                 h_base=0.32, h_bump=0.10, b_base=0.34, b_bump=0.12, key="red",
                 power=2.0, cutouts=None):
    """Solid shoulder cap lofted across the shoulder (X), arcing front-to-back.

    Local z becomes world X after rot(0,90,0); local x becomes -world Z, local y
    stays world Y. The bottom is the arch's closing chord, so the cap is solid and
    has no open underside for a low camera to look into.
    """
    def se(val, p):
        return math.copysign(abs(val) ** (2.0 / p), val)

    x_lo, x_hi = (x0, x1) if side > 0 else (-x1, -x0)
    secs = []
    for i in range(steps):
        u = i / (steps - 1)
        z_local = x_lo + (x_hi - x_lo) * u
        bump = math.sin(math.pi * u) ** 2
        h = h_base + h_bump * bump
        b = b_base + b_bump * bump
        theta0 = -0.14 * math.pi
        theta1 = math.pi + 0.14 * math.pi
        outer = []
        for k in range(n):
            th = theta0 + (theta1 - theta0) * k / (n - 1)
            outer.append((-(h * se(math.sin(th), power)), b * se(math.cos(th), power)))
        body = ", ".join(f"({v(x)},{v(y)})" for x, y in outer)
        secs.append(f"  ({v(z_local)}, [{body}])")
    cut_lines = ""
    for item in cutouts or ():
        sx, sy, sz, cx, cy, cz = item
        cut_lines += (
            f"  | cut(box({v(sx)}, {v(sy)}, {v(sz)}), "
            f"at=({v(cx)}, {v(cy)}, {v(cz)}))\n"
        )
    return (
        f"{name} = loft([\n" + ",\n".join(secs) + "\n], segs=72)\n"
        "  | smooth(36)\n"
        + cut_lines
        + mat(name, key, 1.6 * max(2.0 * (b_base + b_bump), h_base + h_bump, abs(x1 - x0)))
        + f"\n  | rot(0, 90, 0)\n  | move({v(at_x * side)}, 0, {v(at_z)})"
    )


def plate_xz(name, pts, thickness, at, key, bevel_w=0.04, segs=2, cutouts=None):
    """Extruded plate: local (x,y) -> world (x,z), thickness -> world Y.

    `pts` are CCW around the plate centre in local space. rot(90,0,0) maps local
    y to world z and local z to -world y, so the plate faces -Y.
    """
    body = ", ".join(f"({v(x)},{v(y)})" for x, y in pts)
    x, y, z = at
    span = max(2.0 * max(max(abs(px), abs(py)) for px, py in pts), thickness)
    cut_lines = ""
    for item in cutouts or ():
        csx, csy, csz, cx, cy, cz = item
        cut_lines += (
            f"  | cut(box({v(csx)}, {v(csy)}, {v(csz)}), "
            f"at=({v(cx)}, {v(cy)}, {v(cz)}))\n"
        )
    return (
        f"{name} = extrude2d([{body}], {v(-thickness / 2.0)}, {v(thickness / 2.0)})\n"
        f"  | bevel(all, {v(bevel_w)}, {segs})\n"
        + cut_lines
        + mat(name, key, 1.6 * span)
        + f"\n  | rot(90, 0, 0)\n  | move({v(x)}, {v(y)}, {v(z)})"
    )


def hex_ring_xz(name, r, hole, thickness, at, key, bevel_w=0.02):
    """Flat-top hexagonal frame with a circular bore, facing -Y."""
    pts = [
        (r, 0.0),
        (r * 0.5, r * 0.8660254),
        (-r * 0.5, r * 0.8660254),
        (-r, 0.0),
        (-r * 0.5, -r * 0.8660254),
        (r * 0.5, -r * 0.8660254),
    ]
    body = ", ".join(f"({v(x)},{v(y)})" for x, y in pts)
    x, y, z = at
    span = max(2.0 * r, thickness)
    return (
        f"{name} = extrude2d([{body}], {v(-thickness / 2.0)}, {v(thickness / 2.0)})\n"
        f"  | bevel(all, {v(bevel_w)}, 2)\n"
        f"  | cut(cyl({v(hole)}, {v(thickness * 3.0)}))\n"
        + mat(name, key, 1.6 * span)
        + f"\n  | rot(90, 0, 0)\n  | move({v(x)}, {v(y)}, {v(z)})"
    )


def mirrored(pts, side):
    """Mirror a CCW plate outline across X and keep its winding CCW."""
    if side > 0:
        return pts
    return [(-x, y) for x, y in reversed(pts)]


def build():
    parts = []
    add = parts.append

    add("ground = box(14.0, 14.0, 0.10)\n" + mat("ground", "ground") + "\n  | move(0, 0, -0.05)")

    # ---------------------------------------------------------------- pelvis / waist
    add(loft_round("pelvis", [
        (2.02, 0.34, 0.27, 0.0),
        (2.14, 0.46, 0.33, 0.0),
        (2.32, 0.50, 0.35, 0.0),
        (2.48, 0.42, 0.30, 0.0),
    ], (0, 0, 0), "red", power=3.2, n=22))
    add(plate_xz("pelvis_front", [(0.22, 0.16), (-0.22, 0.16), (-0.24, 0.00), (0.00, -0.20), (0.24, 0.00)],
                 0.12, (0, -0.35, 2.20), "red_dark", 0.04))
    add(bevel_box("codpiece_ridge", (0.10, 0.06, 0.30), (0, -0.45, 2.22), 0.02, "red"))
    add(bolt("codpiece_ridge_bolt_a", 0, -0.49, 2.14, r=0.012, h=0.012))
    add(bolt("codpiece_ridge_bolt_b", 0, -0.49, 2.26, r=0.012, h=0.012))
    add(bevel_box("pelvis_side_plate_r", (0.10, 0.22, 0.26), (0.29, -0.12, 2.20), 0.03, "red_dark"))
    add(bevel_box("pelvis_side_plate_l", (0.10, 0.22, 0.26), (-0.29, -0.12, 2.20), 0.03, "red_dark"))
    add(cyl("pelvis_side_bolt_r", 0.016, 0.02, (0.345, -0.12, 2.28), "x", "steel", segs=12))
    add(cyl("pelvis_side_bolt_l", 0.016, 0.02, (-0.345, -0.12, 2.28), "x", "steel", segs=12))
    add(bevel_box("codpiece_top_plate", (0.32, 0.06, 0.08), (0, -0.44, 2.34), 0.02, "red"))
    add(bolt("codpiece_top_bolt_a", -0.10, -0.475, 2.34, r=0.014, h=0.014))
    add(bolt("codpiece_top_bolt_b", 0.10, -0.475, 2.34, r=0.014, h=0.014))
    add(bevel_box("codpiece_side_r", (0.08, 0.06, 0.18), (0.14, -0.45, 2.20), 0.015, "red_mid"))
    add(bevel_box("codpiece_side_l", (0.08, 0.06, 0.18), (-0.14, -0.45, 2.20), 0.015, "red_mid"))
    add(bevel_box("codpiece_lower_cap", (0.12, 0.03, 0.05), (0, -0.48, 2.08), 0.008, "steel"))
    add(bolt("codpiece_lower_cap_bolt_a", -0.04, -0.50, 2.08, r=0.010, h=0.010))
    add(bolt("codpiece_lower_cap_bolt_b", 0.04, -0.50, 2.08, r=0.010, h=0.010))
    add(bolt("codpiece_bolt_r", 0.14, -0.50, 2.30, r=0.014, h=0.014))
    add(bolt("codpiece_bolt_l", -0.14, -0.50, 2.30, r=0.014, h=0.014))
    add(bolt("codpiece_lower_bolt_r", 0.14, -0.50, 2.15, r=0.014, h=0.014))
    add(bolt("codpiece_lower_bolt_l", -0.14, -0.50, 2.15, r=0.014, h=0.014))
    add(bevel_box("belt", (0.82, 0.60, 0.09), (0, 0, 2.44), 0.03, "frame"))
    add(bevel_box("belt_buckle", (0.18, 0.10, 0.14), (0, -0.31, 2.44), 0.03, "red_dark"))
    add(bolt("belt_buckle_bolt", 0, -0.365, 2.44, r=0.022, h=0.02))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("belt_pod_" + tag, (0.10, 0.10, 0.12), (0.30 * side, -0.29, 2.44), 0.025, "red_dark"))

    for side, tag in ((1, "r"), (-1, "l")):
        add(sphere("hip_ball_" + tag, 0.24, (0.47 * side, 0, 2.20), "frame"))
        add(cyl("hip_roll_" + tag, 0.02, 0.02, (0.47 * side, 0, 2.20), "y", "frame", segs=12))
        add(torus("hip_ball_ring_" + tag, 0.242, 0.012, (0.47 * side, 0, 2.20), "steel", axis="x", segs=32, rings=12))
        add(cyl("hip_axle_" + tag, 0.16, 0.22, (0.47 * side, 0, 2.20), "x", "frame"))
        add(bevel_box("hip_skirt_" + tag, (0.20, 0.36, 0.42), (0.66 * side, 0, 2.20), 0.04, "red",
                      cutouts=[(0.06, 0.26, 0.16, 0.0, -0.16, 0.0),
                               (0.08, 0.20, 0.16, 0.0, 0.08, 0.0),
                               (0.16, 0.08, 0.16, 0.05, 0.0, -0.03)]))
        add(bevel_box("hip_skirt_trim_" + tag, (0.22, 0.06, 0.30), (0.66 * side, -0.20, 2.20), 0.02, "red_mid",
                      cutouts=[(0.06, 0.20, 0.16, 0.0, 0.0, 0.0)]))
        add(bevel_box("hip_skirt_cap_" + tag, (0.16, 0.30, 0.04), (0.66 * side, 0.0, 2.415), 0.012, "red_dark"))
        add(cyl("hip_skirt_cap_bolt_" + tag, 0.014, 0.02, (0.745 * side, 0.0, 2.415), "x", "steel", segs=12))
        add(bevel_box("hip_skirt_cap_bar_a_" + tag, (0.12, 0.02, 0.015), (0.66 * side, -0.06, 2.44), 0.004, "steel"))
        add(bevel_box("hip_skirt_cap_bar_b_" + tag, (0.12, 0.02, 0.015), (0.66 * side, 0.06, 2.44), 0.004, "steel"))
        add(bevel_box("hip_skirt_backing_" + tag, (0.07, 0.05, 0.17), (0.66 * side, -0.02, 2.20), 0.01, "frame"))
        add(bevel_box("hip_skirt_bar_" + tag, (0.055, 0.02, 0.018), (0.66 * side, -0.12, 2.20), 0.004, "steel"))
        add(bevel_box("hip_skirt_plate_" + tag, (0.035, 0.28, 0.30), (0.915 * side, 0.0, 2.17), 0.014, "red_dark",
                      cutouts=[(0.10, 0.06, 0.14, 0.0, 0.0, 0.0)]))
        add(bevel_box("hip_skirt_lower_" + tag, (0.035, 0.25, 0.09), (0.93 * side, 0.0, 2.00), 0.012, "red_dark", rot=(0, -15 * side, 0)))
        add(bevel_box("hip_skirt_side_backing_" + tag, (0.04, 0.10, 0.18), (0.82 * side, 0.0, 2.17), 0.008, "frame"))
        add(bevel_box("hip_skirt_side_bar_" + tag, (0.02, 0.02, 0.12), (0.91 * side, 0.0, 2.17), 0.004, "steel"))
        add(cyl("hip_skirt_bolt_a_" + tag, 0.018, 0.02, (0.94 * side, -0.08, 2.28), "x", "steel", segs=12))
        add(cyl("hip_skirt_bolt_b_" + tag, 0.018, 0.02, (0.94 * side, -0.08, 2.06), "x", "steel", segs=12))
        add(bevel_box("hip_skirt_seam_" + tag, (0.012, 0.02, 0.26), (0.935 * side, 0.02, 2.17), 0.004, "frame"))
        add(bolt("hip_skirt_seam_bolt_a_" + tag, 0.942 * side, -0.10, 2.17, r=0.011, h=0.02))
        add(bolt("hip_skirt_seam_bolt_b_" + tag, 0.942 * side, 0.14, 2.17, r=0.011, h=0.02))
        add(bevel_box("hip_skirt_rear_plate_" + tag, (0.18, 0.05, 0.30), (0.66 * side, 0.21, 2.20), 0.018, "red_dark",
                      cutouts=[(0.08, 0.20, 0.16, 0.0, 0.0, 0.0)]))
        add(bolt("hip_skirt_rear_bolt_a_" + tag, 0.66 * side - 0.05, 0.245, 2.28, r=0.012, h=0.012))
        add(bolt("hip_skirt_rear_bolt_b_" + tag, 0.66 * side + 0.05, 0.245, 2.28, r=0.012, h=0.012))
        add(bevel_box("hip_skirt_rear_backing_" + tag, (0.10, 0.04, 0.18), (0.66 * side, 0.02, 2.20), 0.008, "frame"))
        add(bevel_box("hip_skirt_rear_bar_" + tag, (0.07, 0.02, 0.02), (0.66 * side, 0.20, 2.20), 0.004, "steel"))
        add(bevel_box("hip_actuator_" + tag, (0.14, 0.18, 0.18), (0.47 * side, -0.17, 2.42), 0.03, "frame"))
        add(cyl("hip_actuator_piston_" + tag, 0.035, 0.22, (0.47 * side, -0.26, 2.44), "z", "steel", segs=20))
        add(bolt("hip_actuator_bolt_" + tag, 0.47 * side, -0.28, 2.36, r=0.018, h=0.018))

    add(loft_round("abdomen", [
        (2.44, 0.35, 0.26, 0.0),
        (2.60, 0.42, 0.30, 0.0),
        (2.78, 0.48, 0.34, 0.0),
        (2.95, 0.56, 0.39, 0.0),
        (3.06, 0.64, 0.42, 0.0),
    ], (0, 0, 0), "frame", power=3.2, n=24, smooth=38))
    add(plate_xz("ab_transition", [(-0.18, -0.06), (0.18, -0.06), (0.22, 0.04),
                                   (0.10, 0.10), (-0.10, 0.10), (-0.22, 0.04)],
                 0.10, (0, -0.50, 3.03), "red", 0.025))
    add(bevel_box("ab_transition_seam", (0.018, 0.02, 0.10), (0, -0.56, 3.03), 0.004, "frame"))
    add(bolt("ab_transition_bolt_a", -0.12, -0.55, 3.04, r=0.016, h=0.02))
    add(bolt("ab_transition_bolt_b", 0.12, -0.55, 3.04, r=0.016, h=0.02))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("ab_link_side_" + tag, (0.18, 0.08, 0.10), (0.34 * side, -0.48, 3.04), 0.02, "red_dark",
                      rot=(0, -8 * side, 0)))
    add(bevel_box("ab_rib_backing", (0.48, 0.025, 0.42), (0, -0.345, 2.76), 0.01, "red_dark"))
    add(bevel_box("ab_lower_plate", (0.28, 0.08, 0.12), (0, -0.42, 2.50), 0.02, "red_dark"))
    add(bevel_box("pelvis_rear_plate", (0.34, 0.08, 0.22), (0, 0.30, 2.16), 0.03, "red_dark",
                  cutouts=[(0.14, 0.16, 0.06, 0.0, 0.0, 0.0)]))
    add(bevel_box("pelvis_rear_backing", (0.16, 0.04, 0.08), (0, 0.25, 2.16), 0.008, "frame"))
    add(bevel_box("pelvis_rear_bar", (0.10, 0.02, 0.02), (0, 0.36, 2.16), 0.004, "steel"))
    add(bolt("pelvis_rear_bolt_l", -0.12, 0.36, 2.24, r=0.014, h=0.014))
    add(bolt("pelvis_rear_bolt_r", 0.12, 0.36, 2.24, r=0.014, h=0.014))
    add(bevel_box("hip_rear_bridge_r", (0.18, 0.08, 0.20), (0.48, 0.24, 2.22), 0.02, "red_dark"))
    add(bevel_box("hip_rear_bridge_l", (0.18, 0.08, 0.20), (-0.48, 0.24, 2.22), 0.02, "red_dark"))
    add(cyl("hip_rear_bridge_bolt_r", 0.016, 0.02, (0.48, 0.30, 2.30), "y", "steel", segs=12))
    add(cyl("hip_rear_bridge_bolt_l", 0.016, 0.02, (-0.48, 0.30, 2.30), "y", "steel", segs=12))
    add(bolt("ab_lower_bolt_a", -0.10, -0.47, 2.50, r=0.014, h=0.014))
    add(bolt("ab_lower_bolt_b", 0.10, -0.47, 2.50, r=0.014, h=0.014))
    for i, z in enumerate((2.58, 2.70, 2.82, 2.94), start=1):
        add(bevel_box(f"ab_rib_{i}", (0.54, 0.12, 0.08), (0, -0.31, z), 0.025, "frame",
                      cutouts=[(0.04, 0.20, 0.05, -0.16, 0.0, 0.0),
                               (0.04, 0.20, 0.05, 0.0, 0.0, 0.0),
                               (0.04, 0.20, 0.05, 0.16, 0.0, 0.0)]))
    add(bevel_box("ab_spine", (0.08, 0.05, 0.34), (0, -0.385, 2.70), 0.015, "steel"))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("ab_side_" + tag, (0.10, 0.26, 0.32), (0.52 * side, -0.02, 2.76), 0.03, "red"))
        add(cyl("ab_side_bolt_a_" + tag, 0.014, 0.016, (0.57 * side, -0.08, 2.76), "x", "steel", segs=14))
        add(cyl("ab_side_bolt_b_" + tag, 0.014, 0.016, (0.57 * side, 0.04, 2.76), "x", "steel", segs=14))
        add(bevel_box("ab_side_vent_backing_" + tag, (0.02, 0.10, 0.15), (0.575 * side, -0.02, 2.76), 0.006, "frame"))
        add(bevel_box("ab_side_vent_slat_a_" + tag, (0.012, 0.012, 0.10), (0.588 * side, -0.06, 2.76), 0.003, "steel"))
        add(bevel_box("ab_side_vent_slat_b_" + tag, (0.012, 0.012, 0.10), (0.588 * side, -0.02, 2.76), 0.003, "steel"))
        add(bevel_box("ab_side_vent_slat_c_" + tag, (0.012, 0.012, 0.10), (0.588 * side, 0.02, 2.76), 0.003, "steel"))
        add(bevel_box("ab_side_front_vent_" + tag, (0.045, 0.015, 0.14), (0.52 * side, -0.158, 2.76), 0.006, "black"))
        add(bevel_box("ab_side_front_slat_" + tag, (0.012, 0.012, 0.10), (0.52 * side, -0.172, 2.76), 0.003, "steel"))
        add(cyl("ab_piston_" + tag, 0.035, 0.40, (0.43 * side, -0.22, 2.60), "z", "steel", segs=16))
        add(cyl("ab_piston_collar_a_" + tag, 0.060, 0.07, (0.43 * side, -0.22, 2.43), "z", "frame", segs=20))
        add(cyl("ab_piston_collar_b_" + tag, 0.060, 0.07, (0.43 * side, -0.22, 2.77), "z", "frame", segs=20))
        add(tube("ab_hose_" + tag, [
            (0.36 * side, -0.36, 2.48), (0.41 * side, -0.44, 2.60),
            (0.42 * side, -0.45, 2.74), (0.38 * side, -0.40, 2.88),
            (0.32 * side, -0.36, 2.98),
        ], 0.024, "frame"))
        add(cyl("ab_hose_clamp_a_" + tag, 0.033, 0.04, (0.415 * side, -0.445, 2.64), "z", "steel", segs=16))
        add(cyl("ab_hose_clamp_b_" + tag, 0.033, 0.04, (0.37 * side, -0.39, 2.90), "z", "steel", segs=16))
        add(tube("waist_pipe_" + tag, [
            (0.26 * side, -0.33, 2.46), (0.30 * side, -0.39, 2.62),
            (0.28 * side, -0.41, 2.80), (0.22 * side, -0.37, 2.98),
        ], 0.018, "steel"))
        add(cyl("waist_pipe_clamp_" + tag, 0.028, 0.035, (0.275 * side, -0.400, 2.72), "z", "steel", segs=16))
        add(cyl("ab_piston_c_" + tag, 0.022, 0.30, (0.16 * side, -0.39, 2.68), "z", "steel", segs=16))
        add(cyl("ab_piston_c_collar_a_" + tag, 0.038, 0.05, (0.16 * side, -0.39, 2.55), "z", "frame", segs=16))
        add(cyl("ab_piston_c_collar_b_" + tag, 0.038, 0.05, (0.16 * side, -0.39, 2.81), "z", "frame", segs=16))
        add(bevel_box("ab_manifold_" + tag, (0.10, 0.08, 0.10), (0.37 * side, -0.39, 2.49), 0.02, "steel"))
        add(bevel_box("rib_mech_" + tag, (0.14, 0.32, 0.32), (0.56 * side, -0.06, 2.62), 0.04, "frame"))
        add(bolt("rib_mech_bolt_" + tag, 0.56 * side, -0.23, 2.65, r=0.022, h=0.02))
        add(tube("rib_loop_" + tag, [
            (0.50 * side, -0.25, 2.46), (0.60 * side, -0.27, 2.62), (0.52 * side, -0.25, 2.79),
        ], 0.020, "steel"))
        add(tube("core_pipe_" + tag, [
            (0.10 * side, -0.63, 3.12), (0.14 * side, -0.57, 3.02), (0.12 * side, -0.48, 2.92),
        ], 0.018, "steel"))
        add(tube("core_pipe_upper_" + tag, [
            (0.10 * side, -0.63, 3.68), (0.16 * side, -0.57, 3.58), (0.24 * side, -0.52, 3.48),
        ], 0.018, "steel"))
        add(bevel_box("core_pipe_clamp_" + tag, (0.04, 0.05, 0.05), (0.16 * side, -0.57, 3.58), 0.01, "frame"))

    chest_start = len(parts)
    # ---------------------------------------------------------------- chest
    add(loft_round("chest", [
        (3.00, 0.60, 0.50, 0.00),
        (3.14, 0.62, 0.50, -0.04),
        (3.34, 0.76, 0.54, -0.06),
        (3.55, 0.89, 0.58, -0.06),
        (3.72, 0.84, 0.54, -0.03),
        (3.84, 0.70, 0.46, 0.00),
    ], (0, 0, 0), "red", power=4.4, n=24, segs=80, smooth=32))
    add(plate_xz("chest_low", mirrored([(-0.30, -0.10), (0.30, -0.10), (0.40, 0.10), (-0.40, 0.10)], 1),
                 0.14, (0, -0.46, 3.07), "red", 0.04))
    chest_v_pts = [(0.0, -0.20), (0.18, 0.06), (0.22, 0.16), (-0.22, 0.16), (-0.18, 0.06)]
    add(plate_xz("chest_v_plate", chest_v_pts, 0.06, (0, -0.58, 3.10), "red_mid", 0.025))
    add(bolt("chest_v_bolt_a", -0.16, -0.615, 3.12, r=0.012, h=0.016))
    add(bolt("chest_v_bolt_b", 0.16, -0.615, 3.12, r=0.012, h=0.016))
    add(bolt("chest_v_bolt_c", 0.0, -0.615, 2.96, r=0.012, h=0.016))
    add(bevel_box("chest_v_spine", (0.022, 0.03, 0.22), (0.0, -0.615, 3.11), 0.006, "red_dark"))
    add(bolt("chest_v_spine_bolt", 0.0, -0.635, 3.12, r=0.011, h=0.014))


    pec_pts = [
        (-0.28, -0.18), (-0.06, -0.32), (0.18, -0.28), (0.34, -0.14),
        (0.37, 0.10), (0.34, 0.30), (0.00, 0.30), (-0.32, 0.27), (-0.33, 0.06),
    ]

    for side, tag in ((1, "r"), (-1, "l")):
        add(plate_xz("pec_" + tag, mirrored(pec_pts, side), 0.14, (0.40 * side, -0.50, 3.40), "red", 0.03,
                      cutouts=[(0.12, 0.09, 0.22, 0.12 * side, -0.06, 0.0)]))
        add(bevel_box("pec_seam_" + tag, (0.50, 0.02, 0.014), (0.40 * side, -0.582, 3.35), 0.004, "frame", rot=(0, -8 * side, 0)))
        add(bevel_box("pec_lower_trim_" + tag, (0.40, 0.03, 0.04), (0.40 * side, -0.565, 3.12), 0.008, "red_dark", rot=(0, -8 * side, 0)))

        add(bevel_box("pec_line_" + tag, (0.012, 0.02, 0.32), (0.62 * side, -0.578, 3.42), 0.004, "frame"))
        add(bolt("pec_bolt_a_" + tag, 0.18 * side, -0.585, 3.20, r=0.014, h=0.018))
        add(bolt("pec_bolt_b_" + tag, 0.62 * side, -0.585, 3.20, r=0.014, h=0.018))


        add(bevel_box("pec_vent_frame_" + tag, (0.32, 0.06, 0.09), (0.45 * side, -0.60, 3.55), 0.018, "frame", rot=(0, -24 * side, 0)))
        add(bevel_box("pec_vent_" + tag, (0.25, 0.035, 0.05), (0.45 * side, -0.635, 3.55), 0.012, "glow", rot=(0, -24 * side, 0)))
        add(cyl("pec_port_frame_" + tag, 0.100, 0.06, (0.63 * side, -0.56, 3.62), "y", "frame"))
        add(torus("pec_port_ring_" + tag, 0.065, 0.012, (0.63 * side, -0.595, 3.62), "steel", axis="y", segs=40, rings=16))
        add(cyl("pec_port_core_" + tag, 0.055, 0.02, (0.63 * side, -0.585, 3.62), "y", "black"))
        add(bevel_box("chest_side_" + tag, (0.12, 0.10, 0.34), (0.80 * side, -0.36, 3.36), 0.025, "frame",
                      cutouts=[(0.10, 0.20, 0.025, 0.0, 0.0, 0.08),
                               (0.10, 0.20, 0.025, 0.0, 0.0, -0.02),
                               (0.10, 0.20, 0.025, 0.0, 0.0, -0.12)]))
        add(bevel_box("chest_side_backing_" + tag, (0.10, 0.04, 0.30), (0.80 * side, -0.25, 3.36), 0.008, "frame"))
        add(bevel_box("chest_side_lower_trim_" + tag, (0.14, 0.05, 0.03), (0.80 * side, -0.40, 3.18), 0.008, "red_dark"))
        add(bolt("chest_side_lower_bolt_a_" + tag, 0.80 * side - 0.05, -0.435, 3.18, r=0.012, h=0.012))
        add(bolt("chest_side_lower_bolt_b_" + tag, 0.80 * side + 0.05, -0.435, 3.18, r=0.012, h=0.012))
        add(bevel_box("chest_side_upper_trim_" + tag, (0.14, 0.05, 0.03), (0.80 * side, -0.40, 3.54), 0.008, "red_dark"))
        add(bolt("chest_side_upper_bolt_a_" + tag, 0.80 * side - 0.05, -0.435, 3.54, r=0.012, h=0.012))
        add(bolt("chest_side_upper_bolt_b_" + tag, 0.80 * side + 0.05, -0.435, 3.54, r=0.012, h=0.012))
        add(bevel_box("waist_side_plate_" + tag, (0.12, 0.26, 0.30), (0.565 * side, -0.04, 2.96), 0.03, "red_dark",
                      cutouts=[(0.10, 0.12, 0.10, 0.0, 0.0, 0.0)]))
        add(cyl("waist_side_bolt_a_" + tag, 0.013, 0.02, (0.635 * side, -0.12, 3.06), "x", "steel", segs=12))
        add(cyl("waist_side_bolt_b_" + tag, 0.013, 0.02, (0.635 * side, 0.04, 3.06), "x", "steel", segs=12))
        add(cyl("waist_side_bolt_c_" + tag, 0.013, 0.02, (0.635 * side, -0.12, 2.86), "x", "steel", segs=12))
        add(cyl("waist_side_bolt_d_" + tag, 0.013, 0.02, (0.635 * side, 0.04, 2.86), "x", "steel", segs=12))
        add(bevel_box("waist_side_backing_" + tag, (0.04, 0.14, 0.12), (0.535 * side, -0.04, 2.96), 0.008, "frame"))
        add(bevel_box("waist_side_bar_" + tag, (0.015, 0.10, 0.02), (0.625 * side, -0.04, 2.96), 0.004, "steel"))
        add(tube("side_waist_hose_" + tag, [
            (0.70 * side, -0.36, 3.20), (0.645 * side, -0.28, 3.08), (0.60 * side, -0.18, 2.98),
        ], 0.016, "steel"))
        add(bevel_box("side_waist_clamp_" + tag, (0.05, 0.05, 0.05), (0.645 * side, -0.28, 3.08), 0.01, "frame"))
        for j, z in enumerate((3.44, 3.34, 3.24), start=1):
            add(bevel_box(f"chest_side_slat_{tag}{j}", (0.12, 0.03, 0.025), (0.80 * side, -0.42, z), 0.006, "steel"))


        add(bevel_box("flank_" + tag, (0.18, 0.42, 0.42), (0.73 * side, -0.04, 3.05), 0.06, "red",
                      cutouts=[(0.12, 0.20, 0.32, 0.015, -0.20, -0.01)]))
        add(bevel_box("flank_backing_" + tag, (0.10, 0.06, 0.28), (0.74 * side, -0.12, 3.04), 0.01, "frame"))
        add(tube("flank_inner_hose_" + tag, [
            (0.72 * side, -0.20, 3.16), (0.74 * side, -0.23, 3.04), (0.72 * side, -0.20, 2.92),
        ], 0.014, "steel"))
        add(cyl("flank_inner_piston_" + tag, 0.02, 0.26, (0.76 * side, -0.19, 3.04), "z", "steel", segs=16))
        add(bevel_box("chest_upper_" + tag, (0.28, 0.10, 0.10), (0.52 * side, -0.52, 3.82), 0.03, "red_dark", rot=(0, -10 * side, 0)))
        add(bevel_box("chest_upper_layer_" + tag, (0.26, 0.08, 0.10), (0.36 * side, -0.56, 3.88), 0.02, "red", rot=(0, -10 * side, 0)))
        add(bolt("chest_upper_layer_bolt_" + tag, 0.44 * side, -0.61, 3.88, r=0.018, h=0.02))
        add(bolt("chest_upper_layer_bolt_in_" + tag, 0.28 * side, -0.61, 3.88, r=0.018, h=0.02))

    add(plate_xz("chest_center", [(-0.14, -0.10), (0.14, -0.10), (0.18, 0.06), (-0.18, 0.06)],
                 0.10, (0, -0.55, 3.18), "red_dark", 0.03))
    add(plate_xz("sternum_top", [(-0.07, -0.12), (0.07, -0.12), (0.10, 0.02), (0.05, 0.12),
                                 (-0.05, 0.12), (-0.10, 0.02)], 0.08, (0, -0.59, 3.71),
                 "red_dark", 0.025))
    add(bolt("sternum_bolt", 0, -0.635, 3.73, r=0.018, h=0.018))
    add(bevel_box("chest_vent_frame", (0.28, 0.04, 0.13), (0, -0.635, 3.76), 0.01, "frame"))
    add(bevel_box("chest_vent_backing", (0.22, 0.02, 0.09), (0, -0.655, 3.76), 0.006, "black"))
    for k, vz in enumerate((3.73, 3.76, 3.79), start=1):
        add(bevel_box(f"chest_vent_slat_{k}", (0.20, 0.02, 0.014), (0, -0.670, vz), 0.004, "steel"))
    add(bolt("chest_vent_bolt_a", -0.115, -0.660, 3.80, r=0.008, h=0.012))
    add(bolt("chest_vent_bolt_b", 0.115, -0.660, 3.80, r=0.008, h=0.012))
    add(cyl("core_bezel", 0.23, 0.14, (0, -0.60, 3.40), "y", "red_dark",
            cutouts=[(0.14, 0.12, 0.20, 0.0, 0.21, 0.0),
                     (0.14, 0.12, 0.20, 0.0, -0.21, 0.0)]))
    add(torus("core_ring", 0.18, 0.028, (0, -0.68, 3.40), "frame", axis="y"))
    add(hex_ring_xz("core_hex_frame", 0.30, 0.205, 0.11, (0, -0.64, 3.40), "red_dark", 0.02))
    add(bevel_box("core_key_backing", (0.12, 0.06, 0.085), (0, -0.55, 3.61), 0.01, "frame"))
    add(bevel_box("core_key_pin", (0.06, 0.03, 0.055), (0, -0.655, 3.625), 0.008, "steel"))
    add(bevel_box("core_key_backing_low", (0.12, 0.06, 0.085), (0, -0.55, 3.19), 0.01, "frame"))
    add(bevel_box("core_key_pin_low", (0.06, 0.03, 0.055), (0, -0.655, 3.175), 0.008, "steel"))
    add(cyl("core_glow", 0.13, 0.045, (0, -0.675, 3.40), "y", "glow"))
    add(cyl("core_hot", 0.055, 0.035, (0, -0.705, 3.40), "y", "glow_hot"))
    for k in range(6):
        a = math.pi * 2.0 * k / 6.0 + math.pi / 6.0
        add(bolt(f"core_bolt_{k}", 0.20 * math.cos(a), -0.675, 3.40 + 0.20 * math.sin(a), r=0.018, h=0.018))
    for k in range(6):
        a = math.pi * 2.0 * k / 6.0
        add(bolt(f"core_bolt_hex_{k}", 0.27 * math.cos(a), -0.70, 3.40 + 0.27 * math.sin(a), r=0.010, h=0.014))


    add(bevel_box("core_bracket_r", (0.07, 0.06, 0.22), (0.25, -0.655, 3.40), 0.02, "red_dark"))
    add(bevel_box("core_bracket_l", (0.07, 0.06, 0.22), (-0.25, -0.655, 3.40), 0.02, "red_dark"))
    add(bolt("core_bracket_bolt_r", 0.25, -0.69, 3.40, r=0.018, h=0.018))
    add(bolt("core_bracket_bolt_l", -0.25, -0.69, 3.40, r=0.018, h=0.018))
    add(cyl("collar_ring", 0.29, 0.12, (0, -0.02, 3.84), "z", "frame"))
    add(bevel_box("collar_front", (0.58, 0.22, 0.12), (0, -0.29, 3.82), 0.04, "red"))
    add(bevel_box("collar_rear_plate", (0.46, 0.10, 0.10), (0, 0.20, 3.82), 0.02, "red_dark"))
    add(bolt("collar_rear_bolt_a", -0.16, 0.26, 3.82, r=0.013, h=0.013))
    add(bolt("collar_rear_bolt_b", 0.16, 0.26, 3.82, r=0.013, h=0.013))
    add(bevel_box("collar_front_trim", (0.40, 0.03, 0.03), (0, -0.405, 3.86), 0.008, "red_dark"))
    add(bolt("collar_front_trim_bolt_a", -0.10, -0.415, 3.86, r=0.010, h=0.010))
    add(bolt("collar_front_trim_bolt_b", 0.10, -0.415, 3.86, r=0.010, h=0.010))
    add(cyl("collar_front_bolt_a", 0.018, 0.02, (-0.16, -0.415, 3.82), "y", "steel", segs=14))
    add(cyl("collar_front_bolt_b", 0.018, 0.02, (0.16, -0.415, 3.82), "y", "steel", segs=14))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("collar_seam_" + tag, (0.012, 0.02, 0.08), (0.24 * side, -0.41, 3.82), 0.004, "frame"))
        add(bolt("collar_seam_bolt_" + tag, 0.24 * side, -0.43, 3.78, r=0.012, h=0.012))
        add(bolt("collar_seam_bolt_top_" + tag, 0.24 * side, -0.43, 3.85, r=0.010, h=0.010))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("collar_side_" + tag, (0.30, 0.22, 0.12), (0.30 * side, -0.20, 3.82), 0.04, "red"))
        add(cyl("collar_side_bolt_" + tag, 0.015, 0.02, (0.46 * side, -0.20, 3.84), "x", "steel", segs=12))
        add(bevel_box("collar_wing_" + tag, (0.16, 0.30, 0.24), (0.31 * side, -0.06, 3.86), 0.04, "red"))
        add(bevel_box("collar_wing_trim_" + tag, (0.18, 0.06, 0.18), (0.31 * side, -0.22, 3.88), 0.02, "red_dark"))
        add(tube("collar_chest_hose_" + tag, [
            (0.32 * side, -0.40, 3.82), (0.37 * side, -0.48, 3.72), (0.40 * side, -0.53, 3.62),
        ], 0.016, "steel"))
        add(bevel_box("collar_chest_clamp_" + tag, (0.04, 0.05, 0.05), (0.37 * side, -0.48, 3.72), 0.01, "frame"))

    add(bevel_box("backpack", (0.82, 0.28, 0.60), (0, 0.57, 3.34), 0.06, "red_mid",
                  cutouts=[(0.22, 0.36, 0.24, 0.0, 0.0, -0.14),
                           (0.12, 0.36, 0.08, 0.27, 0.0, -0.25),
                           (0.12, 0.36, 0.08, -0.27, 0.0, -0.25)]))
    add(bevel_box("backpack_vent_backing_c", (0.24, 0.04, 0.26), (0, 0.50, 3.20), 0.008, "frame"))
    add(bevel_box("backpack_vent_backing_r", (0.14, 0.04, 0.10), (0.27, 0.50, 3.09), 0.008, "frame"))
    add(bevel_box("backpack_vent_backing_l", (0.14, 0.04, 0.10), (-0.27, 0.50, 3.09), 0.008, "frame"))
    add(bevel_box("backpack_vent_bar_ca", (0.18, 0.02, 0.02), (0, 0.68, 3.26), 0.004, "steel"))
    add(bevel_box("backpack_vent_bar_cb", (0.18, 0.02, 0.02), (0, 0.68, 3.14), 0.004, "steel"))
    add(bevel_box("backpack_vent_bar_r", (0.10, 0.02, 0.018), (0.27, 0.68, 3.09), 0.004, "steel"))
    add(bevel_box("backpack_vent_bar_l", (0.10, 0.02, 0.018), (-0.27, 0.68, 3.09), 0.004, "steel"))
    add(bevel_box("back_upper_plate", (0.64, 0.08, 0.24), (0, 0.46, 3.80), 0.025, "red_dark",
                  cutouts=[(0.24, 0.20, 0.12, 0.0, 0.0, 0.0)]))
    add(bevel_box("back_upper_backing", (0.26, 0.04, 0.14), (0, 0.43, 3.80), 0.008, "frame"))
    add(bevel_box("back_upper_bar_a", (0.20, 0.02, 0.02), (0, 0.48, 3.75), 0.004, "steel"))
    add(bevel_box("back_upper_bar_b", (0.20, 0.02, 0.02), (0, 0.48, 3.84), 0.004, "steel"))
    add(tube("back_upper_hose_r", [
        (0.28, 0.60, 3.68), (0.40, 0.56, 3.75), (0.28, 0.51, 3.84),
    ], 0.018, "steel"))
    add(tube("back_upper_hose_l", [
        (-0.28, 0.60, 3.68), (-0.40, 0.56, 3.75), (-0.28, 0.51, 3.84),
    ], 0.018, "steel"))
    add(bevel_box("lowback_plate", (0.60, 0.08, 0.22), (0, 0.44, 2.92), 0.025, "red_dark",
                  cutouts=[(0.22, 0.20, 0.10, 0.0, 0.0, 0.0)]))
    add(bevel_box("lowback_backing", (0.24, 0.04, 0.12), (0, 0.41, 2.92), 0.008, "frame"))
    add(bevel_box("lowback_bar_a", (0.18, 0.02, 0.02), (0, 0.46, 2.88), 0.004, "steel"))
    add(bevel_box("lowback_bar_b", (0.18, 0.02, 0.02), (0, 0.46, 2.96), 0.004, "steel"))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("lowback_seam_" + tag, (0.012, 0.02, 0.18), (0.22 * side, 0.485, 2.92), 0.004, "frame"))
        add(bolt("lowback_seam_bolt_" + tag, 0.22 * side, 0.50, 2.84, r=0.012, h=0.012))
    add(tube("lowback_hose_r", [
        (0.28, 0.60, 3.06), (0.34, 0.54, 3.00), (0.24, 0.48, 2.96),
    ], 0.018, "steel"))
    add(tube("lowback_hose_l", [
        (-0.28, 0.60, 3.06), (-0.34, 0.54, 3.00), (-0.24, 0.48, 2.96),
    ], 0.018, "steel"))
    add(bevel_box("rear_waist_manifold", (0.30, 0.08, 0.12), (0, 0.44, 2.70), 0.02, "frame"))
    add(bolt("rear_waist_manifold_bolt_a", -0.10, 0.49, 2.70, r=0.012, h=0.012))
    add(bolt("rear_waist_manifold_bolt_b", 0.10, 0.49, 2.70, r=0.012, h=0.012))
    for side, tag in ((1, "r"), (-1, "l")):
        add(tube("rear_waist_hose_" + tag, [
            (0.10 * side, 0.50, 2.70), (0.30 * side, 0.42, 2.65), (0.48 * side, 0.28, 2.42),
        ], 0.017, "steel"))
        add(bevel_box("back_shoulder_mount_" + tag, (0.12, 0.10, 0.16), (0.70 * side, 0.50, 3.55), 0.02, "frame"))
        add(bolt("back_shoulder_mount_bolt_" + tag, 0.70 * side, 0.56, 3.61, r=0.014, h=0.014))
        add(bolt("back_shoulder_mount_bolt_low_" + tag, 0.70 * side, 0.56, 3.49, r=0.014, h=0.014))
        add(tube("back_shoulder_hose_" + tag, [
            (0.45 * side, 0.60, 3.48), (0.55 * side, 0.56, 3.55), (0.68 * side, 0.52, 3.55),
        ], 0.018, "steel"))
        add(bevel_box("back_shoulder_clamp_a_" + tag, (0.03, 0.06, 0.06), (0.51 * side, 0.575, 3.53), 0.008, "frame"))
        add(bevel_box("back_shoulder_clamp_b_" + tag, (0.03, 0.06, 0.06), (0.62 * side, 0.54, 3.55), 0.008, "frame"))
        add(cyl("back_shoulder_bolt_" + tag, 0.018, 0.02, (0.70 * side, 0.56, 3.55), "y", "steel", segs=14))
    add(bevel_box("backpack_top", (0.56, 0.24, 0.10), (0, 0.57, 3.67), 0.03, "red"))
    add(bevel_box("backpack_top_pod", (0.16, 0.18, 0.10), (0, 0.58, 3.72), 0.025, "red_dark"))
    add(bevel_box("backpack_top_pod_cap", (0.10, 0.04, 0.06), (0, 0.68, 3.72), 0.01, "frame"))
    add(bolt("backpack_top_pod_bolt_r", 0.095, 0.62, 3.72, r=0.012, h=0.02))
    add(bolt("backpack_top_pod_bolt_l", -0.095, 0.62, 3.72, r=0.012, h=0.02))
    add(bevel_box("backpack_top_rear_rail", (0.56, 0.03, 0.025), (0, 0.68, 3.78), 0.008, "steel"))
    add(bevel_box("backpack_top_rear_rail_cap_a", (0.03, 0.04, 0.05), (-0.29, 0.68, 3.78), 0.008, "steel"))
    add(bevel_box("backpack_top_rear_rail_cap_b", (0.03, 0.04, 0.05), (0.29, 0.68, 3.78), 0.008, "steel"))
    add(bevel_box("backpack_top_rear_rail_bracket_a", (0.03, 0.04, 0.06), (-0.18, 0.68, 3.745), 0.008, "frame"))
    add(bevel_box("backpack_top_rear_rail_bracket_b", (0.03, 0.04, 0.06), (0.18, 0.68, 3.745), 0.008, "frame"))
    add(bolt("backpack_top_rear_rail_bolt_a", -0.24, 0.695, 3.78, r=0.012, h=0.012))
    add(bolt("backpack_top_rear_rail_bolt_b", 0.24, 0.695, 3.78, r=0.012, h=0.012))
    add(cyl("backpack_top_pod_lens", 0.03, 0.03, (0, 0.71, 3.72), "y", "steel", segs=20))
    add(torus("backpack_top_pod_lens_ring", 0.034, 0.007, (0, 0.72, 3.72), "steel", axis="y", segs=24, rings=10))
    add(tube("backpack_top_pod_hose_r", [
        (0.09, 0.60, 3.72), (0.13, 0.61, 3.73), (0.17, 0.60, 3.72),
    ], 0.012, "steel"))
    add(tube("backpack_top_pod_hose_l", [
        (-0.09, 0.60, 3.72), (-0.13, 0.61, 3.73), (-0.17, 0.60, 3.72),
    ], 0.012, "steel"))
    add(bevel_box("backpack_top_pod_hose_clamp_r", (0.03, 0.03, 0.03), (0.13, 0.61, 3.73), 0.006, "frame"))
    add(bevel_box("backpack_top_pod_hose_clamp_l", (0.03, 0.03, 0.03), (-0.13, 0.61, 3.73), 0.006, "frame"))
    add(bolt("backpack_top_pod_hose_clamp_bolt_r", 0.13, 0.63, 3.73, r=0.010, h=0.010))
    add(bolt("backpack_top_pod_hose_clamp_bolt_l", -0.13, 0.63, 3.73, r=0.010, h=0.010))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("backpack_rear_brace_" + tag, (0.05, 0.04, 0.40), (0.36 * side, 0.72, 3.34), 0.01, "red_dark"))
        add(bolt("backpack_rear_brace_bolt_" + tag, 0.36 * side, 0.75, 3.50, r=0.014, h=0.014))
    add(bevel_box("backpack_rear_rail", (0.66, 0.03, 0.02), (0, 0.73, 3.55), 0.006, "frame"))
    add(bolt("backpack_rear_rail_bolt_a", -0.30, 0.75, 3.55, r=0.014, h=0.014))
    add(bolt("backpack_rear_rail_bolt_b", 0.30, 0.75, 3.55, r=0.014, h=0.014))
    add(bevel_box("backpack_rear_spine", (0.06, 0.03, 0.24), (0, 0.73, 3.43), 0.008, "frame"))
    add(bolt("backpack_rear_spine_bolt_a", 0, 0.75, 3.52, r=0.014, h=0.014))
    add(bolt("backpack_rear_spine_bolt_b", 0, 0.75, 3.34, r=0.014, h=0.014))
    for side, tag in ((1, "r"), (-1, "l")):
        add(cyl("backpack_top_stack_" + tag, 0.055, 0.10, (0.20 * side, 0.60, 3.72), "z", "frame", segs=20))
        add(torus("backpack_top_ring_" + tag, 0.064, 0.012, (0.20 * side, 0.60, 3.775), "steel", axis="z", segs=24, rings=12))
        add(bolt("backpack_top_stack_bolt_" + tag, 0.20 * side, 0.665, 3.71, r=0.012, h=0.012))
        add(tube("backpack_top_hose_" + tag, [
            (0.20 * side, 0.60, 3.78), (0.22 * side, 0.50, 3.85), (0.20 * side, 0.42, 3.88),
        ], 0.016, "steel"))
        add(bevel_box("backpack_top_hose_clamp_" + tag, (0.04, 0.04, 0.04), (0.21 * side, 0.55, 3.82), 0.008, "frame"))
        add(bolt("backpack_top_hose_clamp_bolt_" + tag, 0.21 * side, 0.57, 3.82, r=0.010, h=0.010))
    for side, tag in ((1, "r"), (-1, "l")):
        add(bevel_box("backpack_side_" + tag, (0.04, 0.22, 0.30), (0.44 * side, 0.57, 3.34), 0.01, "frame",
                      cutouts=[(0.10, 0.18, 0.03, 0.0, 0.0, 0.08),
                               (0.10, 0.18, 0.03, 0.0, 0.0, 0.0),
                               (0.10, 0.18, 0.03, 0.0, 0.0, -0.08)]))
        add(cyl("backpack_side_bolt_a_" + tag, 0.014, 0.02, (0.47 * side, 0.48, 3.44), "x", "steel", segs=12))
        add(cyl("backpack_side_bolt_b_" + tag, 0.014, 0.02, (0.47 * side, 0.48, 3.24), "x", "steel", segs=12))
        add(bevel_box("backpack_side_backing_" + tag, (0.03, 0.20, 0.28), (0.40 * side, 0.57, 3.34), 0.006, "frame"))
        for j, z in enumerate((3.42, 3.34, 3.26), start=1):
            add(bevel_box(f"backpack_side_bar_{tag}{j}", (0.015, 0.16, 0.02), (0.47 * side, 0.57, z), 0.004, "steel"))
    for side, tag in ((1, "r"), (-1, "l")):
        add(cyl("exhaust_" + tag, 0.10, 0.42, (0.27 * side, 0.72, 3.36), "z", "frame"))
        add(cyl("exhaust_cap_" + tag, 0.12, 0.06, (0.27 * side, 0.72, 3.60), "z", "steel"))
        add(bolt("exhaust_cap_bolt_a_" + tag, 0.21 * side, 0.72, 3.64, r=0.012, h=0.012))
        add(bolt("exhaust_cap_bolt_b_" + tag, 0.33 * side, 0.72, 3.64, r=0.012, h=0.012))
        add(cyl("exhaust_vent_core_" + tag, 0.070, 0.02, (0.27 * side, 0.72, 3.635), "z", "frame", segs=20))
        add(torus("exhaust_vent_ring_" + tag, 0.085, 0.008, (0.27 * side, 0.72, 3.645), "steel", axis="z", segs=24, rings=10))

    for i in range(chest_start, len(parts)):
        parts[i] += "\n  | scale(1.0, 1, 1)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("pec_"):
            parts[i] += "\n  | move(0, -0.055, 0)"
            pec_side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.07 * pec_side)}, 0, 0)"
            parts[i] += f"\n  | rot(0, 0, {v(6.0 * pec_side)})"
            parts[i] += f"\n  | move({v(0.07 * pec_side)}, 0, 0)"

    # ---------------------------------------------------------------- neck / head
    head_start = len(parts)
    add(cyl("neck", 0.14, 0.24, (0, 0, 3.96), "z", "frame"))
    add(cyl("neck_ring", 0.155, 0.04, (0, 0, 3.90), "z", "steel"))
    add(cyl("neck_ring_bolt_r", 0.012, 0.02, (0.17, 0, 3.90), "x", "steel", segs=12))
    add(cyl("neck_ring_bolt_l", 0.012, 0.02, (-0.17, 0, 3.90), "x", "steel", segs=12))
    add(torus("neck_gasket", 0.175, 0.022, (0, 0, 3.895), "frame", axis="z", segs=32, rings=14))
    add(torus("neck_bellows_a", 0.16, 0.018, (0, 0, 3.93), "frame", axis="z", segs=32, rings=14))
    add(torus("neck_bellows_b", 0.16, 0.018, (0, 0, 3.965), "frame", axis="z", segs=32, rings=14))
    add(loft_round("head", [
        (3.94, 0.17, 0.20, 0.00),
        (4.04, 0.23, 0.25, 0.00),
        (4.16, 0.25, 0.26, 0.00),
        (4.27, 0.23, 0.25, 0.00),
        (4.33, 0.21, 0.22, 0.00),
        (4.39, 0.16, 0.17, 0.00),
    ], (0, -0.015, 0), "red", power=3.6, n=24, segs=64, smooth=42))
    add(bevel_box("faceplate", (0.33, 0.14, 0.16), (0, -0.215, 4.13), 0.045, "red_dark"))
    add(bevel_box("head_rear_plate", (0.26, 0.06, 0.16), (0, 0.20, 4.14), 0.02, "red_dark",
                  cutouts=[(0.14, 0.10, 0.06, 0.0, 0.0, 0.0)]))
    add(bevel_box("head_rear_backing", (0.14, 0.04, 0.07), (0, 0.17, 4.14), 0.008, "frame"))
    add(bevel_box("head_rear_bar", (0.10, 0.02, 0.02), (0, 0.24, 4.14), 0.004, "steel"))
    add(bolt("head_rear_bolt_a", -0.10, 0.25, 4.20, r=0.012, h=0.012))
    add(bolt("head_rear_bolt_b", 0.10, 0.25, 4.20, r=0.012, h=0.012))
    for k, xo in ((-1, 0.09), (1, 0.09)):
        add(tube(f"head_rear_hose_{'l' if k < 0 else 'r'}", [
            (k * xo, 0.22, 4.10), (k * xo * 0.9, 0.17, 4.03), (k * xo * 0.8, 0.12, 3.97),
        ], 0.012, "steel"))
        add(bevel_box(f"head_rear_clamp_{'l' if k < 0 else 'r'}", (0.035, 0.05, 0.04), (k * xo * 0.95, 0.20, 4.06), 0.008, "frame"))
    add(bevel_box("brow", (0.34, 0.11, 0.055), (0, -0.19, 4.225), 0.03, "red_dark"))
    add(bevel_box("brow_v_l", (0.16, 0.08, 0.045), (-0.10, -0.205, 4.235), 0.02, "red_dark", rot=(0, 18, 0)))
    add(bevel_box("brow_v_r", (0.16, 0.08, 0.045), (0.10, -0.205, 4.235), 0.02, "red_dark", rot=(0, -18, 0)))
    add(bolt("brow_v_bolt_l", -0.10, -0.25, 4.235, r=0.010, h=0.014))
    add(bolt("brow_v_bolt_r", 0.10, -0.25, 4.235, r=0.010, h=0.014))
    add(bevel_box("visor_hood", (0.32, 0.07, 0.035), (0, -0.285, 4.175), 0.017, "red_mid"))
    add(bevel_box("eye_bridge", (0.075, 0.028, 0.026), (0, -0.303, 4.09), 0.008, "red_dark"))
    add(bevel_box("face_ridge", (0.016, 0.025, 0.20), (0, -0.305, 4.14), 0.005, "red"))

    add(bevel_box("chin", (0.25, 0.12, 0.08), (0, -0.22, 3.94), 0.03, "red_dark"))
    add(bolt("chin_bolt_a", -0.08, -0.285, 3.94, r=0.012, h=0.012))
    add(bolt("chin_bolt_b", 0.08, -0.285, 3.94, r=0.012, h=0.012))
    add(bevel_box("chin_vent", (0.10, 0.03, 0.032), (0, -0.285, 3.915), 0.007, "black"))

    jaw_pts = [(-0.035, -0.075), (0.045, -0.055), (0.065, 0.055), (0.005, 0.075), (-0.055, 0.02)]
    for side, tag in ((1, "r"), (-1, "l")):
        add(plate_xz("jaw_" + tag, mirrored(jaw_pts, side), 0.08, (0.17 * side, -0.27, 4.00), "red_dark", 0.02))
        add(bevel_box("face_bar_" + tag, (0.045, 0.07, 0.16), (0.155 * side, -0.285, 4.12), 0.02, "red"))

        add(bevel_box("face_vent_" + tag, (0.05, 0.03, 0.10), (0.14 * side, -0.31, 4.04), 0.01, "black"))
        add(bevel_box("cheek_" + tag, (0.075, 0.16, 0.18), (0.20 * side, -0.12, 4.02), 0.03, "red"))
        add(bevel_box("cheek_armor_" + tag, (0.08, 0.10, 0.20), (0.20 * side, -0.26, 4.06), 0.025, "red",
                      cutouts=[(0.035, 0.16, 0.06, 0.0, 0.0, 0.02)]))



        add(bevel_box("eye_socket_" + tag, (0.145, 0.04, 0.070), (0.082 * side, -0.282, 4.09), 0.012, "black", rot=(0, -26 * side, 0)))
        add(bevel_box("eye_" + tag, (0.115, 0.026, 0.028), (0.082 * side, -0.303, 4.09), 0.007, "glow_hot", rot=(0, -26 * side, 0)))

        add(cyl("ear_" + tag, 0.085, 0.075, (0.245 * side, 0.02, 4.06), "x", "frame"))
        add(cyl("ear_cap_" + tag, 0.05, 0.02, (0.288 * side, 0.02, 4.06), "x", "steel"))
        add(torus("ear_ring_" + tag, 0.070, 0.012, (0.292 * side, 0.02, 4.06), "red_dark", axis="x", segs=32, rings=14))
        add(cyl("ear_pod_" + tag, 0.075, 0.10, (0.285 * side, 0.03, 4.21), "x", "red_mid", segs=28))
        add(torus("ear_pod_ring_" + tag, 0.070, 0.012, (0.335 * side, 0.03, 4.21), "steel", axis="x", segs=28, rings=12))
        add(cyl("ear_pod_cap_" + tag, 0.040, 0.02, (0.340 * side, 0.03, 4.21), "x", "frame", segs=24))
        add(cyl("ear_pod_bolt_" + tag, 0.016, 0.015, (0.352 * side, 0.03, 4.21), "x", "steel", segs=14))



        add(bevel_box("temple_" + tag, (0.06, 0.24, 0.16), (0.235 * side, 0.0, 4.14), 0.025, "red",
                      cutouts=[(0.10, 0.12, 0.035, 0.0, -0.04, -0.02)]))



        add(tube("ear_hose_" + tag, [
            (0.24 * side, -0.08, 4.02), (0.21 * side, -0.18, 4.00), (0.18 * side, -0.26, 3.99),
        ], 0.012, "steel"))
        add(bevel_box("ear_bracket_" + tag, (0.05, 0.12, 0.12), (0.235 * side, 0.07, 4.03), 0.015, "red_dark"))





    add(bevel_box("crest_ridge", (0.055, 0.34, 0.040), (0, -0.01, 4.385), 0.010, "red"))



    add(bevel_box("mouth_vent", (0.15, 0.05, 0.030), (0, -0.286, 4.00), 0.010, "black"))
    for k, bx in enumerate((-0.045, 0.0, 0.045), start=1):
        add(bevel_box(f"mouth_vent_bar_{k}", (0.008, 0.03, 0.026), (bx, -0.303, 4.00), 0.002, "steel"))


    add(tube("head_seam_front", [
        (0, -0.263, 4.24), (0, -0.268, 4.28), (0, -0.252, 4.32),
        (0, -0.217, 4.35), (0, -0.160, 4.38), (0, -0.080, 4.395),
    ], 0.009, "red_dark"))
    add(bevel_box("crest_base", (0.15, 0.30, 0.08), (0, 0.0, 4.29), 0.03, "red_dark"))
    face_narrow = (
        "faceplate", "brow", "chin", "jaw_", "face_bar_", "face_vent_",
        "face_ridge", "cheek_", "eye_", "mouth_vent", "visor_hood",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(face_narrow):
            parts[i] += "\n  | scale(0.90, 1, 1)"
    for i in range(head_start, len(parts)):
        name = parts[i].split("=", 1)[0].strip()
        if not name.startswith("neck"):
            parts[i] += f"\n  | move(0, 0, {v(-4.15)})"
            parts[i] += "\n  | scale(1.42, 1.42, 1.64)"
            parts[i] += f"\n  | move(0, 0, {v(4.15)})"
            parts[i] += "\n  | move(0, -0.06, 0.09)"
            parts[i] += "\n  | move(0, 0, -4.0)"
            parts[i] += "\n  | rot(-8.0, 0, 0)"
            parts[i] += "\n  | move(0, 0, 4.0)"
        parts[i] += f"\n  | move(0, 0, {v(-HEAD_DROP)})"

    # ---------------------------------------------------------------- arms
    for side, tag in ((1, "r"), (-1, "l")):
        add(sphere("shoulder_ball_" + tag, 0.26, (1.03 * side, 0, 3.52), "frame"))
        add(torus("shoulder_ball_ring_" + tag, 0.262, 0.014, (1.03 * side, 0, 3.52), "steel", axis="x", segs=32, rings=12))
        add(cyl("shoulder_axle_" + tag, 0.18, 0.34, (0.98 * side, 0, 3.52), "x", "frame"))
        add(torus("shoulder_socket_ring_" + tag, 0.22, 0.03, (0.98 * side, 0, 3.52), "red_dark", axis="x", segs=40, rings=16))
        add(torus("shoulder_socket_bearing_" + tag, 0.17, 0.015, (0.99 * side, 0, 3.52), "steel", axis="x", segs=40, rings=16))
        add(torus("shoulder_under_ring_" + tag, 0.30, 0.03, (1.08 * side, 0.0, 3.33), "red_dark", axis="z", segs=40, rings=16))
        add(torus("shoulder_under_liner_" + tag, 0.27, 0.015, (1.08 * side, 0.0, 3.32), "frame", axis="z", segs=40, rings=16))
        add(bevel_box("pad_lower_rear_guard_" + tag, (0.26, 0.06, 0.14), (1.15 * side, 0.32, 3.34), 0.02, "red_dark",
                      cutouts=[(0.14, 0.10, 0.06, 0.0, 0.0, 0.0)]))
        add(bevel_box("pad_lower_rear_backing_" + tag, (0.14, 0.04, 0.07), (1.15 * side, 0.28, 3.34), 0.008, "frame"))
        add(bevel_box("pad_lower_rear_bar_" + tag, (0.10, 0.02, 0.02), (1.15 * side, 0.36, 3.34), 0.004, "steel"))
        add(bolt("pad_lower_rear_bolt_a_" + tag, 1.15 * side - 0.10, 0.37, 3.40, r=0.014, h=0.014))
        add(bolt("pad_lower_rear_bolt_b_" + tag, 1.15 * side + 0.10, 0.37, 3.40, r=0.014, h=0.014))
        for k, xo in enumerate((-0.08, 0.08), start=1):
            add(tube(f"pad_rear_hose_{tag}{k}", [
                (1.15 * side + xo, 0.34, 3.41), (1.15 * side + xo * 1.5, 0.36, 3.46),
                (1.15 * side + xo * 2.0, 0.38, 3.50),
            ], 0.012, "steel"))
            add(bevel_box(f"pad_rear_clamp_{tag}{k}", (0.03, 0.05, 0.04), (1.15 * side + xo * 1.4, 0.35, 3.45), 0.008, "frame"))
        add(bevel_box("socket_" + tag, (0.28, 0.42, 0.40), (0.86 * side, 0, 3.54), 0.05, "frame"))
        add(pauldron_cap("pauldron_" + tag, side, 1.04, 3.56, h_bump=0.09, b_bump=0.15, power=2.8,
                         cutouts=[(0.12, 0.28, 0.18, -0.10, -0.32, 0.12),
                                  (0.12, 0.28, 0.17, -0.10, -0.32, 0.205)]))
        add(pauldron_cap("pad_top_" + tag, side, 1.04, 3.56, x0=0.0, x1=0.28,
                         steps=10, n=24, h_base=0.36, h_bump=0.08,
                         b_base=0.40, b_bump=0.10, key="red_mid", power=2.8))

        add(pauldron_cap("pad_outer_shell_" + tag, side, 1.04, 3.56, x0=0.18, x1=0.44,
                         steps=10, n=24, h_base=0.32, h_bump=0.05,
                         b_base=0.43, b_bump=0.09, key="red", power=2.8,
                         cutouts=[(0.38, 0.28, 0.13, -0.06, -0.32, 0.355),
                                  (0.09, 0.28, 0.05, -0.205, -0.32, 0.315),
                                  (0.07, 0.28, 0.05, 0.095, -0.32, 0.395),
                                  (0.08, 0.28, 0.08, -0.34, -0.32, 0.37),
                                  (0.14, 0.28, 0.14, 0.02, -0.32, 0.23),
                                  (0.18, 0.28, 0.16, 0.15, -0.32, 0.24),
                                  (0.14, 0.22, 0.12, 0.03, 0.42, 0.32),
                                  (0.14, 0.28, 0.13, 0.16, -0.32, 0.355),
                                  (0.18, 0.28, 0.13, -0.30, -0.32, 0.355),
                                  (0.12, 0.28, 0.13, -0.10, -0.32, 0.235)]))
        add(bevel_box("pad_outer_lower_trim_" + tag, (0.04, 0.28, 0.05), (1.42 * side, 0.0, 3.30), 0.01, "red_dark"))
        add(cyl("pad_outer_lower_bolt_a_" + tag, 0.014, 0.02, (1.445 * side, -0.10, 3.30), "x", "steel", segs=12))
        add(cyl("pad_outer_lower_bolt_b_" + tag, 0.014, 0.02, (1.445 * side, 0.10, 3.30), "x", "steel", segs=12))
        add(bevel_box("pad_cut_backing_" + tag, (0.13, 0.06, 0.68), (1.395 * side, -0.21, 3.47), 0.01, "frame"))
        add(bevel_box("pad_upper_vent_backing_" + tag, (0.20, 0.06, 0.18), (1.41 * side, -0.21, 3.90), 0.01, "frame"))
        add(bevel_box("pad_upper_vent_bar_" + tag, (0.16, 0.018, 0.018), (1.41 * side, -0.30, 3.94), 0.004, "steel"))
        add(bevel_box("pad_upper_vent_bar_b_" + tag, (0.16, 0.018, 0.018), (1.41 * side, -0.30, 3.90), 0.004, "steel"))
        add(bevel_box("pad_upper_vent_bar_c_" + tag, (0.16, 0.018, 0.018), (1.41 * side, -0.30, 3.86), 0.004, "steel"))
        add(bevel_box("pad_back_vent_backing_" + tag, (0.13, 0.06, 0.17), (1.39 * side, 0.33, 3.53), 0.01, "frame"))
        add(bevel_box("pad_back_vent_bar_a_" + tag, (0.11, 0.02, 0.02), (1.39 * side, 0.42, 3.50), 0.004, "steel"))
        add(bevel_box("pad_back_vent_bar_b_" + tag, (0.11, 0.02, 0.02), (1.39 * side, 0.42, 3.60), 0.004, "steel"))
        add(tube("pad_bay_hose_a_" + tag, [
            (1.35 * side, -0.39, 3.79), (1.365 * side, -0.42, 3.62), (1.35 * side, -0.39, 3.45),
        ], 0.016, "steel"))

        add(cyl("pad_bay_piston_" + tag, 0.022, 0.30, (1.39 * side, -0.30, 3.63), "z", "steel", segs=16))
        add(bevel_box("pad_bay_trim_top_" + tag, (0.07, 0.06, 0.022), (1.415 * side, -0.43, 3.80), 0.006, "red_dark"))
        add(bevel_box("pad_bay_trim_bottom_" + tag, (0.08, 0.06, 0.022), (1.37 * side, -0.43, 3.44), 0.006, "red_dark"))
        add(tube("pad_bay_hose_c_" + tag, [
            (1.39 * side, -0.42, 3.79), (1.41 * side, -0.44, 3.62), (1.39 * side, -0.42, 3.45),
        ], 0.013, "steel"))


        add(bevel_box("pad_bay_lower_bar_" + tag, (0.10, 0.02, 0.02), (1.39 * side, -0.42, 3.28), 0.004, "steel"))
        add(bevel_box("pad_bay_inner_floor_" + tag, (0.14, 0.26, 0.06), (1.395 * side, -0.30, 3.31), 0.02, "red_dark"))
        add(bevel_box("pad_bay_inner_wall_" + tag, (0.05, 0.20, 0.40), (1.35 * side, -0.28, 3.52), 0.015, "red_dark",
                      cutouts=[(0.12, 0.12, 0.035, 0.0, 0.0, 0.08),
                               (0.12, 0.12, 0.035, 0.0, 0.0, -0.08)]))
        add(bevel_box("pad_bay_inner_wall_backing_" + tag, (0.03, 0.14, 0.22), (1.335 * side, -0.28, 3.52), 0.006, "frame"))
        add(bevel_box("pad_bay_inner_wall_bar_a_" + tag, (0.012, 0.10, 0.02), (1.38 * side, -0.28, 3.60), 0.004, "steel"))
        add(bevel_box("pad_bay_inner_wall_bar_b_" + tag, (0.012, 0.10, 0.02), (1.38 * side, -0.28, 3.44), 0.004, "steel"))


        add(bevel_box("pad_top_vent_backing_" + tag, (0.22, 0.05, 0.09), (1.16 * side, -0.34, 3.84), 0.01, "frame"))
        add(bevel_box("pad_inner_backing_" + tag, (0.10, 0.06, 0.11), (1.27 * side, -0.30, 3.54), 0.01, "frame"))
        add(tube("pad_inner_hose_" + tag, [
            (1.24 * side, -0.36, 3.55), (1.29 * side, -0.37, 3.54), (1.34 * side, -0.37, 3.53),
        ], 0.014, "steel"))
        add(bevel_box("pad_top_slat_a_" + tag, (0.18, 0.015, 0.012), (1.16 * side, -0.46, 3.855), 0.004, "steel"))
        add(bevel_box("pad_top_slat_b_" + tag, (0.18, 0.015, 0.012), (1.16 * side, -0.46, 3.820), 0.004, "steel"))
        add(bevel_box("pad_top_slat_c_" + tag, (0.18, 0.015, 0.012), (1.16 * side, -0.46, 3.890), 0.004, "steel"))
        add(bolt("pad_top_vent_bolt_a_" + tag, 1.07 * side, -0.48, 3.84, r=0.010, h=0.014))
        add(bolt("pad_top_vent_bolt_b_" + tag, 1.25 * side, -0.48, 3.84, r=0.010, h=0.014))
        pad_plate_pts = [
            (-0.16, -0.13), (0.14, -0.15), (0.19, -0.02), (0.14, 0.14),
            (-0.10, 0.15), (-0.18, 0.05),
        ]
        add(plate_xz("pad_plate_" + tag, pad_plate_pts, 0.10, (1.16 * side, -0.39, 3.74), "red", 0.04,
                      cutouts=[(0.22, 0.05, 0.20, 0.0, 0.10, 0.0),
                               (0.22, 0.12, 0.20, 0.0, -0.08, 0.0),
                               (0.22, 0.12, 0.20, 0.0, 0.03, 0.0)]))
        add(bevel_box("pad_face_vent_tall_backing_" + tag, (0.24, 0.04, 0.30), (1.16 * side, -0.20, 3.75), 0.01, "frame"))
        add(tube("pad_face_vent_diag_" + tag, [
            (1.09 * side, -0.20, 3.61), (1.16 * side, -0.24, 3.72), (1.23 * side, -0.20, 3.85),
        ], 0.015, "steel"))
        add(bevel_box("pad_face_trim_top_" + tag, (0.26, 0.05, 0.025), (1.16 * side, -0.45, 3.885), 0.008, "red_dark"))
        add(bevel_box("pad_face_trim_bottom_" + tag, (0.26, 0.05, 0.025), (1.16 * side, -0.45, 3.585), 0.008, "red_dark"))
        add(bevel_box("pad_face_trim_in_" + tag, (0.025, 0.05, 0.32), (1.035 * side, -0.45, 3.735), 0.008, "red_dark"))
        add(bevel_box("pad_face_trim_out_" + tag, (0.025, 0.05, 0.32), (1.285 * side, -0.45, 3.735), 0.008, "red_dark"))
        add(bevel_box("pad_face_vent_backing_" + tag, (0.20, 0.04, 0.14), (1.16 * side, -0.20, 3.66), 0.01, "frame"))
        add(bevel_box("pad_face_vent_bar_a_" + tag, (0.14, 0.02, 0.02), (1.16 * side, -0.43, 3.62), 0.004, "steel"))
        add(bevel_box("pad_face_vent_bar_b_" + tag, (0.14, 0.02, 0.02), (1.16 * side, -0.43, 3.70), 0.004, "steel"))
        add(bevel_box("pad_face_vent_bridge_backing_" + tag, (0.12, 0.04, 0.14), (1.29 * side, -0.20, 3.66), 0.01, "frame"))
        add(bevel_box("pad_face_vent_bridge_bar_" + tag, (0.08, 0.02, 0.02), (1.28 * side, -0.43, 3.66), 0.004, "steel"))
        add(cyl("pad_face_vent_piston_" + tag, 0.025, 0.20, (1.16 * side, -0.26, 3.66), "z", "steel", segs=18))
        add(cyl("pad_face_vent_collar_a_" + tag, 0.04, 0.03, (1.16 * side, -0.26, 3.56), "z", "frame", segs=20))
        add(cyl("pad_face_vent_collar_b_" + tag, 0.04, 0.03, (1.16 * side, -0.26, 3.76), "z", "frame", segs=20))
        add(tube("pad_face_vent_hose_" + tag, [
            (1.10 * side, -0.29, 3.62), (1.16 * side, -0.31, 3.66), (1.22 * side, -0.29, 3.70),
        ], 0.014, "steel"))
        lip_pts = [(-0.17, -0.075), (0.13, -0.085), (0.19, 0.015), (0.12, 0.080),
                   (-0.14, 0.075), (-0.20, 0.015)]
        add(bevel_box("pad_lip_slot_" + tag, (0.18, 0.03, 0.035), (1.16 * side, -0.375, 3.52), 0.008, "frame"))
        add(bevel_box("pad_rim_" + tag, (0.07, 0.40, 0.30), (1.45 * side, 0.0, 3.68), 0.03, "red_mid"))
        add(cyl("pad_rim_bolt_a_" + tag, 0.02, 0.02, (1.49 * side, 0.0, 3.60), "x", "steel", segs=14))
        add(cyl("pad_rim_bolt_b_" + tag, 0.02, 0.02, (1.49 * side, 0.0, 3.68), "x", "steel", segs=14))
        add(cyl("pad_rim_bolt_c_" + tag, 0.02, 0.02, (1.49 * side, 0.0, 3.76), "x", "steel", segs=14))
        add(cyl("pad_rim_bolt_d_" + tag, 0.02, 0.02, (1.49 * side, -0.12, 3.68), "x", "steel", segs=14))
        add(cyl("pad_rim_bolt_e_" + tag, 0.02, 0.02, (1.49 * side, 0.12, 3.68), "x", "steel", segs=14))
        add(bevel_box("shoulder_armpit_guard_" + tag, (0.16, 0.20, 0.18), (0.82 * side, -0.28, 3.22), 0.03, "red_dark",
                      cutouts=[(0.10, 0.16, 0.06, 0.0, 0.0, 0.0)]))
        add(bevel_box("shoulder_armpit_backing_" + tag, (0.10, 0.04, 0.08), (0.82 * side, -0.23, 3.22), 0.008, "frame"))
        add(bevel_box("shoulder_armpit_bar_" + tag, (0.08, 0.02, 0.02), (0.82 * side, -0.335, 3.22), 0.004, "steel"))
        add(bevel_box("pad_outer_vent_" + tag, (0.03, 0.24, 0.22), (1.49 * side, 0.0, 3.72), 0.008, "frame"))
        add(bevel_box("pad_outer_slat_a_" + tag, (0.012, 0.02, 0.16), (1.512 * side, -0.06, 3.72), 0.004, "steel"))
        add(bevel_box("pad_outer_slat_b_" + tag, (0.012, 0.02, 0.16), (1.512 * side, 0.0, 3.72), 0.004, "steel"))
        add(bevel_box("pad_outer_slat_c_" + tag, (0.012, 0.02, 0.16), (1.512 * side, 0.06, 3.72), 0.004, "steel"))
        add(bevel_box("pad_frame_" + tag, (0.27, 0.05, 0.24), (1.30 * side, -0.43, 3.68), 0.02, "red_dark"))
        add(bevel_box("pad_vent_" + tag, (0.20, 0.04, 0.22), (1.30 * side, -0.455, 3.68), 0.012, "frame"))
        add(bevel_box("pad_slat_a_" + tag, (0.012, 0.015, 0.16), (1.24 * side, -0.48, 3.68), 0.004, "steel"))
        add(bevel_box("pad_slat_b_" + tag, (0.012, 0.015, 0.16), (1.30 * side, -0.48, 3.68), 0.004, "steel"))
        add(bevel_box("pad_slat_c_" + tag, (0.012, 0.015, 0.16), (1.36 * side, -0.48, 3.68), 0.004, "steel"))
        add(bolt("pad_vent_bolt_a_" + tag, 1.22 * side, -0.485, 3.60, r=0.012, h=0.016))
        add(bolt("pad_vent_bolt_b_" + tag, 1.38 * side, -0.485, 3.60, r=0.012, h=0.016))
        add(bolt("pad_vent_bolt_c_" + tag, 1.22 * side, -0.485, 3.76, r=0.012, h=0.016))
        add(bolt("pad_vent_bolt_d_" + tag, 1.38 * side, -0.485, 3.76, r=0.012, h=0.016))
        add(bevel_box("shoulder_guard_" + tag, (0.34, 0.14, 0.26), (1.12 * side, -0.25, 3.34), 0.05, "frame",
                      cutouts=[(0.14, 0.20, 0.17, 0.14 * side, 0.0, 0.05)]))
        add(bevel_box("pad_lower_backing_" + tag, (0.10, 0.06, 0.14), (1.27 * side, -0.21, 3.39), 0.01, "frame"))
        add(tube("pad_lower_hose_" + tag, [
            (1.27 * side, -0.30, 3.34), (1.27 * side, -0.31, 3.40), (1.27 * side, -0.30, 3.46),
        ], 0.014, "steel"))
        add(bevel_box("shoulder_guard_trim_" + tag, (0.38, 0.08, 0.07), (1.12 * side, -0.28, 3.25), 0.02, "red_dark"))
        add(cyl("shoulder_piston_" + tag, 0.032, 0.22, (0.98 * side, -0.30, 3.36), "z", "steel", segs=16))
        add(tube("shoulder_hose_" + tag, [
            (1.00 * side, -0.29, 3.48), (0.96 * side, -0.32, 3.36), (0.92 * side, -0.29, 3.25),
        ], 0.020, "steel"))
        add(bevel_box("shoulder_yoke_" + tag, (0.50, 0.24, 0.14), (0.62 * side, 0.08, 3.98), 0.03, "frame", rot=(0, 8 * side, 0)))
        add(bevel_box("shoulder_yoke_cap_" + tag, (0.38, 0.18, 0.05), (0.62 * side, 0.02, 4.055), 0.015, "red_mid", rot=(0, 8 * side, 0)))
        add(bevel_box("shoulder_yoke_ridge_" + tag, (0.30, 0.07, 0.025), (0.62 * side, 0.02, 4.095), 0.008, "red", rot=(0, 8 * side, 0)))
        add(bolt("shoulder_yoke_bolt_a_" + tag, 0.50 * side, -0.085, 4.072, r=0.012, h=0.014))
        add(bolt("shoulder_yoke_bolt_b_" + tag, 0.74 * side, -0.085, 4.038, r=0.012, h=0.014))
        add(tube("shoulder_yoke_hose_" + tag, [
            (0.42 * side, -0.05, 3.93), (0.62 * side, -0.08, 3.93), (0.82 * side, -0.04, 3.98),
        ], 0.018, "steel"))
        add(bevel_box("shoulder_stay_" + tag, (0.10, 0.20, 0.36), (0.80 * side, 0.06, 3.96), 0.025, "frame"))
        add(bevel_box("shoulder_stay_trim_" + tag, (0.11, 0.06, 0.30), (0.80 * side, -0.06, 3.96), 0.01, "red_dark"))
        add(tube("shoulder_stay_hose_" + tag, [
            (0.77 * side, -0.12, 3.80), (0.80 * side, -0.14, 4.00), (0.80 * side, -0.10, 4.18),
        ], 0.018, "steel"))
        add(loft_round("upper_arm_" + tag, [
            (2.82, 0.18, 0.19, 0.00),
            (3.00, 0.24, 0.25, 0.00),
            (3.28, 0.24, 0.26, 0.00),
            (3.42, 0.17, 0.19, 0.00),
        ], (1.08 * side, 0, 0), "frame", power=4.4, n=18, segs=48, smooth=40))
        upper_plate_pts = [(-0.13, -0.22), (0.13, -0.22), (0.17, 0.02),
                           (0.16, 0.22), (-0.16, 0.22), (-0.17, 0.02)]
        add(plate_xz("upper_plate_" + tag, upper_plate_pts, 0.14, (1.29 * side, -0.02, 3.07), "red", 0.05))
        parts[-1] += f"\n  | move({v(-1.29 * side)}, {v(0.02)}, {v(-3.07)})"
        parts[-1] += "\n  | rot(0, 0, 90)"
        parts[-1] += f"\n  | move({v(1.29 * side)}, {v(0.02)}, {v(3.07)})"
        add(bevel_box("upper_outer_plate_" + tag, (0.04, 0.28, 0.36), (1.38 * side, -0.02, 3.07), 0.015, "red_mid",
                      cutouts=[(0.12, 0.10, 0.14, 0.0, 0.0, 0.0)]))
        add(bevel_box("upper_outer_backing_" + tag, (0.03, 0.12, 0.16), (1.35 * side, -0.02, 3.07), 0.006, "frame"))
        upper_front_plate_pts = [(-0.10, -0.15), (0.10, -0.15), (0.14, 0.02),
                                 (0.13, 0.15), (-0.13, 0.15), (-0.14, 0.02)]
        add(plate_xz("upper_front_plate_" + tag, upper_front_plate_pts, 0.08, (1.10 * side, -0.24, 3.13), "red", 0.03))
        add(bevel_box("upper_front_vent_a_" + tag, (0.035, 0.02, 0.14), (0.97 * side, -0.285, 3.14), 0.006, "black"))
        add(bevel_box("upper_front_vent_b_" + tag, (0.035, 0.02, 0.14), (1.23 * side, -0.285, 3.14), 0.006, "black"))
        add(bevel_box("upper_front_vent_c_" + tag, (0.035, 0.02, 0.14), (1.10 * side, -0.285, 3.14), 0.006, "black"))
        add(bevel_box("upper_outer_bar_" + tag, (0.015, 0.08, 0.02), (1.41 * side, -0.02, 3.07), 0.004, "steel"))
        add(cyl("upper_outer_bolt_a_" + tag, 0.016, 0.02, (1.41 * side, -0.10, 3.18), "x", "steel", segs=12))
        add(cyl("upper_outer_bolt_b_" + tag, 0.016, 0.02, (1.41 * side, 0.10, 3.18), "x", "steel", segs=12))
        add(bevel_box("upper_rear_plate_" + tag, (0.26, 0.08, 0.30), (1.10 * side, 0.28, 3.08), 0.03, "red_dark",
                      cutouts=[(0.10, 0.16, 0.06, 0.0, 0.0, 0.0)]))
        add(bevel_box("upper_rear_backing_" + tag, (0.12, 0.04, 0.08), (1.10 * side, 0.23, 3.08), 0.008, "frame"))
        add(bevel_box("upper_rear_bar_" + tag, (0.08, 0.02, 0.02), (1.10 * side, 0.325, 3.08), 0.004, "steel"))
        add(bevel_box("upper_inner_plate_" + tag, (0.05, 0.26, 0.30), (0.82 * side, -0.02, 3.07), 0.015, "red_dark",
                      cutouts=[(0.12, 0.10, 0.12, 0.0, 0.0, 0.0)]))
        add(bevel_box("upper_inner_backing_" + tag, (0.03, 0.12, 0.14), (0.85 * side, -0.02, 3.07), 0.006, "frame"))
        add(bevel_box("upper_inner_bar_" + tag, (0.015, 0.08, 0.02), (0.78 * side, -0.02, 3.07), 0.004, "steel"))

        for k, xo in enumerate((-0.08, 0.08), start=1):
            add(tube(f"upper_rear_hose_{tag}{k}", [
                (1.10 * side + xo, 0.31, 2.98), (1.10 * side + xo * 0.8, 0.29, 2.94),
                (1.10 * side + xo * 0.6, 0.27, 2.90),
            ], 0.014, "steel"))
            add(bevel_box(f"upper_rear_clamp_{tag}{k}", (0.03, 0.05, 0.05), (1.10 * side + xo * 0.8, 0.30, 2.96), 0.008, "frame"))
        add(bevel_box("bicep_plate_" + tag, (0.30, 0.08, 0.26), (1.10 * side, -0.255, 3.06), 0.04, "red",
                      cutouts=[(0.028, 0.20, 0.15, -0.05, 0.0, 0.0),
                               (0.028, 0.20, 0.15, 0.05, 0.0, 0.0)]))
        add(bevel_box("upper_seam_" + tag, (0.26, 0.02, 0.012), (1.10 * side, -0.30, 3.16), 0.004, "frame"))

        add(bevel_box("bicep_venting_backing_" + tag, (0.15, 0.04, 0.17), (1.10 * side, -0.21, 3.06), 0.008, "frame"))
        add(bevel_box("bicep_inner_bar_a_" + tag, (0.014, 0.02, 0.12), (1.05 * side, -0.305, 3.06), 0.003, "steel"))
        add(bevel_box("bicep_inner_bar_b_" + tag, (0.014, 0.02, 0.12), (1.15 * side, -0.305, 3.06), 0.003, "steel"))
        add(sphere("elbow_ball_" + tag, 0.22, (1.08 * side, 0, 2.78), "frame"))
        add(torus("elbow_ball_ring_" + tag, 0.222, 0.012, (1.08 * side, 0, 2.78), "steel", axis="x", segs=32, rings=12))
        add(bevel_box("upper_arm_cuff_lower_" + tag, (0.28, 0.34, 0.06), (1.10 * side, 0.0, 2.86), 0.02, "red_dark"))
        add(torus("upper_mid_ring_" + tag, 0.285, 0.025, (1.10 * side, -0.02, 3.24), "red_dark", axis="z", segs=32, rings=14))
        add(torus("upper_top_ring_" + tag, 0.19, 0.03, (1.03 * side, 0.0, 3.46), "red_dark", axis="z", segs=32, rings=14))
        add(bolt("upper_top_bolt_a_" + tag, 1.03 * side - 0.10, -0.22, 3.46, r=0.014, h=0.014))
        add(bolt("upper_top_bolt_b_" + tag, 1.03 * side + 0.10, -0.22, 3.46, r=0.014, h=0.014))
        add(tube("upper_arm_hose_" + tag, [
            (1.03 * side, -0.16, 3.40), (1.08 * side, -0.22, 3.30), (1.12 * side, -0.23, 3.18),
        ], 0.016, "steel"))
        add(bevel_box("upper_arm_clamp_" + tag, (0.04, 0.05, 0.05), (1.08 * side, -0.22, 3.30), 0.01, "frame"))
        add(bolt("upper_arm_cuff_bolt_a_" + tag, 1.10 * side - 0.10, -0.18, 2.86, r=0.014, h=0.014))
        add(bolt("upper_arm_cuff_bolt_b_" + tag, 1.10 * side + 0.10, -0.18, 2.86, r=0.014, h=0.014))
        add(bevel_box("elbow_guard_" + tag, (0.16, 0.32, 0.30), (1.29 * side, -0.02, 2.77), 0.05, "red",
                      cutouts=[(0.08, 0.20, 0.16, 0.0, 0.0, 0.0)]))
        add(cyl("elbow_guard_bolt_a_" + tag, 0.016, 0.02, (1.38 * side, -0.08, 2.77), "x", "steel", segs=12))
        add(cyl("elbow_guard_bolt_b_" + tag, 0.016, 0.02, (1.38 * side, 0.08, 2.77), "x", "steel", segs=12))
        add(cyl("elbow_inner_bolt_" + tag, 0.025, 0.05, (0.82 * side, 0.0, 2.78), "x", "steel", segs=14))
        add(bevel_box("elbow_vent_backing_" + tag, (0.10, 0.04, 0.18), (1.29 * side, -0.10, 2.77), 0.008, "frame"))
        add(bevel_box("elbow_vent_bar_" + tag, (0.07, 0.02, 0.02), (1.29 * side, -0.21, 2.77), 0.004, "steel"))
        add(loft_round("forearm_" + tag, [
            (1.97, 0.23, 0.25, -0.02),
            (2.10, 0.30, 0.33, -0.03),
            (2.32, 0.34, 0.36, -0.03),
            (2.55, 0.31, 0.33, -0.02),
            (2.68, 0.24, 0.26, 0.00),
        ], (1.10 * side, 0, 0), "red", power=4.4, n=18, segs=64, smooth=40))
        forearm_plate_pts = [(-0.14, -0.26), (0.14, -0.26), (0.21, 0.02),
                             (0.21, 0.26), (-0.21, 0.26), (-0.21, 0.02)]
        add(plate_xz("forearm_plate_" + tag, mirrored(forearm_plate_pts, side), 0.10, (1.10 * side, -0.40, 2.30), "red_dark", 0.045,
                      cutouts=[(0.035, 0.30, 0.20, -0.12, 0.0, 0.0),
                               (0.035, 0.30, 0.20, 0.0, 0.0, 0.0),
                               (0.035, 0.30, 0.20, 0.12, 0.0, 0.0)]))
        add(bevel_box("forearm_seam_" + tag, (0.36, 0.02, 0.012), (1.10 * side, -0.46, 2.50), 0.004, "frame"))
        add(bolt("forearm_plate_bolt_a_" + tag, 1.10 * side - 0.15, -0.46, 2.52, r=0.014, h=0.02))
        add(bolt("forearm_plate_bolt_b_" + tag, 1.10 * side + 0.15, -0.46, 2.52, r=0.014, h=0.02))

        add(bevel_box("forearm_venting_backing_" + tag, (0.33, 0.05, 0.32), (1.10 * side, -0.34, 2.30), 0.008, "frame"))
        add(bevel_box("forearm_inner_bar_a_" + tag, (0.022, 0.02, 0.24), (1.10 * side - 0.12, -0.46, 2.30), 0.004, "steel"))
        add(bevel_box("forearm_inner_bar_b_" + tag, (0.022, 0.02, 0.24), (1.10 * side, -0.46, 2.30), 0.004, "steel"))
        add(bevel_box("forearm_inner_bar_c_" + tag, (0.022, 0.02, 0.24), (1.10 * side + 0.12, -0.46, 2.30), 0.004, "steel"))
        add(bevel_box("forearm_side_plate_" + tag, (0.06, 0.34, 0.44), (1.46 * side, -0.03, 2.30), 0.025, "red_mid",
                      cutouts=[(0.14, 0.22, 0.035, 0.0, 0.0, 0.08),
                               (0.14, 0.22, 0.035, 0.0, 0.0, -0.08)]))
        add(bevel_box("forearm_side_backing_" + tag, (0.03, 0.24, 0.20), (1.44 * side, -0.03, 2.30), 0.006, "frame"))
        add(bevel_box("forearm_side_bar_a_" + tag, (0.012, 0.18, 0.02), (1.49 * side, -0.03, 2.38), 0.004, "steel"))
        add(bevel_box("forearm_side_bar_b_" + tag, (0.012, 0.18, 0.02), (1.49 * side, -0.03, 2.22), 0.004, "steel"))
        add(bevel_box("forearm_rear_plate_" + tag, (0.36, 0.06, 0.40), (1.10 * side, 0.39, 2.30), 0.02, "red_dark",
                      cutouts=[(0.20, 0.20, 0.14, 0.0, 0.0, 0.0)]))
        add(bevel_box("forearm_rear_backing_" + tag, (0.22, 0.04, 0.16), (1.10 * side, 0.35, 2.30), 0.008, "frame"))
        add(bevel_box("forearm_rear_bar_" + tag, (0.17, 0.02, 0.02), (1.10 * side, 0.42, 2.30), 0.004, "steel"))
        add(bevel_box("forearm_cuff_" + tag, (0.40, 0.38, 0.10), (1.10 * side, -0.02, 2.64), 0.04, "red"))
        for k, xo in enumerate((-0.08, 0.08), start=1):
            add(tube(f"forearm_rear_hose_{tag}{k}", [
                (1.10 * side + xo, 0.39, 2.16), (1.10 * side + xo * 0.8, 0.37, 2.10),
                (1.10 * side + xo * 0.6, 0.35, 2.04),
            ], 0.014, "steel"))
            add(bevel_box(f"forearm_rear_clamp_{tag}{k}", (0.03, 0.05, 0.05), (1.10 * side + xo * 0.8, 0.38, 2.12), 0.008, "frame"))
        add(bevel_box("forearm_lower_cuff_" + tag, (0.40, 0.40, 0.06), (1.10 * side, 0.0, 2.04), 0.02, "red_dark"))
        add(bevel_box("forearm_inner_plate_" + tag, (0.05, 0.28, 0.32), (0.74 * side, -0.02, 2.30), 0.015, "red_dark",
                      cutouts=[(0.12, 0.10, 0.12, 0.0, 0.0, 0.0)]))
        add(bevel_box("forearm_inner_backing_" + tag, (0.03, 0.12, 0.14), (0.77 * side, -0.02, 2.30), 0.006, "frame"))
        add(bevel_box("forearm_inner_bar_" + tag, (0.015, 0.08, 0.02), (0.70 * side, -0.02, 2.30), 0.004, "steel"))

        hand_y = -0.18 if side == -1 else -0.03
        wrist_y = -0.05 if side == -1 else -0.03
        add(cyl("wrist_" + tag, 0.14, 0.08, (1.10 * side, wrist_y, 1.92), "z", "frame"))
        add(bevel_box("wrist_guard_" + tag, (0.30, 0.30, 0.09), (1.10 * side, wrist_y, 1.94), 0.04, "red"))
        add(torus("wrist_ring_" + tag, 0.145, 0.022, (1.10 * side, wrist_y, 1.96), "red_dark", axis="z", segs=32, rings=14))
        add(cyl("wrist_guard_bolt_" + tag, 0.020, 0.018, (1.10 * side, wrist_y - 0.16, 1.94), "y", "steel", segs=12))
        add(cyl("wrist_hinge_out_" + tag, 0.07, 0.04, (1.10 * side + 0.16 * side, wrist_y, 1.92), "x", "frame", segs=20))
        add(cyl("wrist_hinge_in_" + tag, 0.07, 0.04, (1.10 * side - 0.16 * side, wrist_y, 1.92), "x", "frame", segs=20))
        add(cyl("wrist_hinge_bolt_" + tag, 0.022, 0.05, (1.10 * side + 0.19 * side, wrist_y, 1.92), "x", "steel", segs=14))
        add(cyl("wrist_hinge_bolt_in_" + tag, 0.022, 0.05, (1.10 * side - 0.19 * side, wrist_y, 1.92), "x", "steel", segs=14))
        add(torus("wrist_hinge_ring_out_" + tag, 0.050, 0.009, (1.10 * side + 0.182 * side, wrist_y, 1.92), "steel", axis="x", segs=24, rings=10))
        add(torus("wrist_hinge_ring_in_" + tag, 0.050, 0.009, (1.10 * side - 0.182 * side, wrist_y, 1.92), "steel", axis="x", segs=24, rings=10))
        hand_size = (0.33, 0.36, 0.28) if side == 1 else (0.25, 0.30, 0.24)
        add(bevel_box("hand_" + tag, hand_size, (1.10 * side, hand_y, 1.80), 0.04, "steel"))
        add(bevel_box("hand_guard_" + tag, (0.24, 0.04, 0.16), (1.10 * side, hand_y - 0.20, 1.98), 0.03, "red"))
        add(bevel_box("hand_guard_vent_" + tag, (0.08, 0.02, 0.10), (1.10 * side, hand_y - 0.23, 1.98), 0.006, "black"))
        add(bevel_box("hand_guard_slat_" + tag, (0.012, 0.012, 0.07), (1.10 * side, hand_y - 0.245, 1.98), 0.003, "steel"))
        if side == 1:
            for j, yo in enumerate((-0.12, -0.04, 0.04, 0.12), start=1):
                add(bevel_box(f"finger_upper_{tag}{j}", (0.085, 0.06, 0.15), (1.10 * side, -0.03 + yo, 1.68), 0.02, "steel"))
                add(bevel_box(f"finger_lower_{tag}{j}", (0.088, 0.062, 0.14), (1.10 * side, -0.03 + yo, 1.545), 0.018, "steel"))
                add(bevel_box(f"finger_tip_{tag}{j}", (0.074, 0.052, 0.12), (1.10 * side, -0.03 + yo, 1.415), 0.016, "steel"))
                add(cyl(f"finger_joint_{tag}{j}", 0.032, 0.08, (1.10 * side, -0.03 + yo, 1.605), "x", "steel", segs=12))
                add(cyl(f"finger_joint2_{tag}{j}", 0.028, 0.07, (1.10 * side, -0.03 + yo, 1.475), "x", "steel", segs=12))
                add(bevel_box(f"finger_armor_{tag}{j}", (0.07, 0.022, 0.11), (1.10 * side, -0.073 + yo, 1.685), 0.011, "red"))
                add(bevel_box(f"finger_lower_armor_{tag}{j}", (0.073, 0.02, 0.10), (1.10 * side, -0.06 + yo, 1.56), 0.01, "red"))
                add(bevel_box(f"finger_tip_armor_{tag}{j}", (0.063, 0.018, 0.08), (1.10 * side, -0.06 + yo, 1.43), 0.008, "red"))
                add(bevel_box(f"finger_joint_sleeve_a_{tag}{j}", (0.058, 0.022, 0.03), (1.10 * side, -0.075 + yo, 1.605), 0.006, "red_dark"))
                add(bevel_box(f"finger_joint_sleeve_b_{tag}{j}", (0.056, 0.022, 0.028), (1.10 * side, -0.075 + yo, 1.475), 0.006, "red_dark"))
                add(bevel_box(f"finger_tip_pad_{tag}{j}", (0.063, 0.050, 0.02), (1.10 * side, -0.06 + yo, 1.355), 0.006, "black"))
            add(bevel_box("thumb_" + tag, (0.108, 0.085, 0.22), (1.02 * side, -0.20, 1.74), 0.022, "steel", rot=(-15, 0, 0)))
            add(bevel_box("thumb_armor_" + tag, (0.080, 0.025, 0.12), (1.02 * side, -0.245, 1.74), 0.011, "red", rot=(-15, 0, 0)))
            add(cyl("thumb_joint_" + tag, 0.03, 0.06, (1.02 * side, -0.22, 1.655), "x", "steel", segs=14))
            add(bevel_box("thumb_tip_" + tag, (0.096, 0.073, 0.10), (1.02 * side, -0.225, 1.59), 0.018, "steel", rot=(-15, 0, 0)))
            add(bevel_box("thumb_tip_armor_" + tag, (0.073, 0.023, 0.07), (1.02 * side, -0.265, 1.59), 0.008, "red", rot=(-15, 0, 0)))
            add(bevel_box("hand_plate_" + tag, (0.06, 0.26, 0.22), (1.27 * side, -0.03, 1.80), 0.02, "red",
                          cutouts=[(0.12, 0.08, 0.10, 0.0, 0.0, 0.0)]))
            add(bevel_box("hand_vent_backing_" + tag, (0.03, 0.10, 0.12), (1.24 * side, -0.03, 1.80), 0.006, "frame"))
            add(bevel_box("hand_vent_bar_" + tag, (0.02, 0.07, 0.02), (1.30 * side, -0.03, 1.80), 0.004, "steel"))
            add(bevel_box("knuckle_plate_" + tag, (0.30, 0.05, 0.10), (1.10 * side, -0.195, 1.74), 0.02, "red_dark"))
            add(bolt("knuckle_bolt_a_" + tag, 1.10 * side - 0.10, -0.225, 1.74, r=0.015, h=0.015))
            add(bolt("knuckle_bolt_b_" + tag, 1.10 * side + 0.10, -0.225, 1.74, r=0.015, h=0.015))
            add(cyl("knuckle_bolt_" + tag, 0.018, 0.016, (1.10 * side, -0.225, 1.74), "y", "steel", segs=12))
        else:
            for j, yo in enumerate((-0.08, -0.02, 0.04, 0.10), start=1):
                add(bevel_box(f"finger_grip_{tag}{j}", (0.08, 0.075, 0.08), (1.10 * side, -0.42 + yo, 1.77), 0.02, "steel"))
                add(bevel_box(f"finger_grip_armor_{tag}{j}", (0.07, 0.02, 0.065), (1.10 * side, -0.468 + yo, 1.77), 0.008, "red"))
            add(bevel_box("thumb_grip_" + tag, (0.08, 0.07, 0.14), (0.99 * side, -0.46, 1.77), 0.02, "steel"))
            add(bevel_box("thumb_grip_armor_" + tag, (0.06, 0.02, 0.10), (0.99 * side, -0.505, 1.77), 0.01, "red"))
            for j, yo in enumerate((-0.08, -0.02, 0.04, 0.10), start=1):
                add(bevel_box(f"finger_grip_wrap_{tag}{j}", (0.08, 0.05, 0.04), (1.22 * side, -0.44 + yo, 1.71), 0.015, "steel"))
                add(bevel_box(f"finger_grip_wrap_armor_{tag}{j}", (0.065, 0.02, 0.03), (1.22 * side, -0.475 + yo, 1.71), 0.008, "red"))
                add(cyl(f"grip_finger_joint_{tag}{j}", 0.022, 0.045, (1.17 * side, -0.41 + yo, 1.73), "x", "steel", segs=14))
            add(bevel_box("finger_trigger_" + tag, (0.08, 0.04, 0.04), (1.28 * side, -0.44, 1.68), 0.012, "steel"))
            add(bevel_box("finger_trigger_armor_" + tag, (0.06, 0.018, 0.025), (1.28 * side, -0.465, 1.68), 0.006, "red"))
            add(bevel_box("gun_forearm_mount_" + tag, (0.14, 0.18, 0.12), (1.20 * side, -0.18, 1.92), 0.02, "frame"))
            add(cyl("gun_forearm_mount_bolt_" + tag, 0.022, 0.05, (1.20 * side, -0.28, 1.92), "y", "steel", segs=14))
            add(cyl("trigger_finger_joint_" + tag, 0.022, 0.045, (1.22 * side, -0.44, 1.70), "x", "steel", segs=14))
            add(bevel_box("hand_plate_" + tag, (0.05, 0.20, 0.16), (1.225 * side, hand_y, 1.80), 0.02, "red",
                          cutouts=[(0.12, 0.08, 0.10, 0.0, 0.0, 0.0)]))
            add(bevel_box("hand_vent_backing_" + tag, (0.03, 0.10, 0.12), (1.195 * side, hand_y, 1.80), 0.006, "frame"))
            add(bevel_box("hand_vent_bar_" + tag, (0.02, 0.07, 0.02), (1.255 * side, hand_y, 1.80), 0.004, "steel"))
            add(bevel_box("knuckle_plate_" + tag, (0.20, 0.04, 0.09), (1.10 * side, hand_y - 0.15, 1.74), 0.02, "red_dark"))
            add(bolt("knuckle_bolt_a_" + tag, 1.10 * side - 0.07, hand_y - 0.18, 1.74, r=0.013, h=0.013))
            add(bolt("knuckle_bolt_b_" + tag, 1.10 * side + 0.07, hand_y - 0.18, 1.74, r=0.013, h=0.013))
            add(bevel_box("hand_grip_bridge_" + tag, (0.22, 0.12, 0.14), (1.21 * side, -0.38, 1.76), 0.02, "frame"))

    # ---------------------------------------------------------------- rifle (screen-left hand)
    gx = -1.32
    gy = -0.40
    add(bevel_box("gun_receiver", (0.20, 0.34, 0.58), (gx, gy, 1.48), 0.04, "frame"))
    add(bevel_box("gun_stock", (0.14, 0.38, 0.24), (gx, gy + 0.22, 1.82), 0.03, "frame"))
    add(bevel_box("gun_stock_plate", (0.04, 0.26, 0.18), (gx - 0.09, gy + 0.20, 1.82), 0.015, "red_dark",
                  cutouts=[(0.10, 0.12, 0.05, 0.0, 0.0, 0.0)]))
    add(bevel_box("gun_stock_backing", (0.03, 0.14, 0.07), (gx - 0.07, gy + 0.20, 1.82), 0.006, "frame"))
    add(bevel_box("gun_stock_bar", (0.015, 0.10, 0.02), (gx - 0.115, gy + 0.20, 1.82), 0.004, "steel"))
    add(cyl("gun_stock_bolt_a", 0.016, 0.02, (gx - 0.115, gy + 0.10, 1.82), "x", "steel", segs=12))
    add(cyl("gun_stock_bolt_b", 0.016, 0.02, (gx - 0.115, gy + 0.30, 1.82), "x", "steel", segs=12))
    add(bevel_box("gun_stock_cheek", (0.10, 0.30, 0.05), (gx, gy + 0.24, 1.96), 0.018, "red_dark"))
    add(bevel_box("gun_stock_butt", (0.15, 0.04, 0.26), (gx, gy + 0.41, 1.82), 0.012, "red_dark"))
    add(bolt("gun_stock_butt_bolt_a", gx - 0.04, gy + 0.44, 1.90, r=0.012, h=0.012))
    add(bolt("gun_stock_butt_bolt_b", gx + 0.04, gy + 0.44, 1.74, r=0.012, h=0.012))
    add(bevel_box("gun_top_rail", (0.09, 0.12, 0.66), (gx, gy + 0.02, 1.52), 0.02, "steel"))
    for k, zz in enumerate((1.30, 1.42, 1.54, 1.66), start=1):
        add(bevel_box(f"gun_rail_tooth_{chr(96 + k)}", (0.06, 0.02, 0.04), (gx, gy + 0.095, zz), 0.004, "steel"))
    add(bevel_box("gun_rear_sight", (0.05, 0.03, 0.06), (gx, gy + 0.10, 1.72), 0.005, "frame"))
    add(bevel_box("gun_front_sight", (0.035, 0.03, 0.04), (gx, gy + 0.10, 1.28), 0.005, "steel"))
    add(bevel_box("gun_red_shroud", (0.22, 0.16, 0.50), (gx, gy - 0.17, 1.52), 0.035, "red_dark",
                  cutouts=[(0.12, 0.20, 0.025, 0.0, 0.0, 0.08),
                           (0.12, 0.20, 0.025, 0.0, 0.0, 0.0),
                           (0.12, 0.20, 0.025, 0.0, 0.0, -0.08)]))
    add(bevel_box("gun_vent_backing", (0.14, 0.04, 0.32), (gx, gy - 0.25, 1.52), 0.008, "frame"))
    add(bevel_box("gun_vent_bar_a", (0.11, 0.02, 0.02), (gx, gy - 0.265, 1.60), 0.004, "steel"))
    add(bevel_box("gun_vent_bar_b", (0.11, 0.02, 0.02), (gx, gy - 0.265, 1.52), 0.004, "steel"))
    add(bevel_box("gun_vent_bar_c", (0.11, 0.02, 0.02), (gx, gy - 0.265, 1.44), 0.004, "steel"))
    add(bevel_box("gun_red_side", (0.05, 0.34, 0.42), (gx - 0.12, gy, 1.42), 0.02, "red"))
    add(bevel_box("gun_side_inset", (0.03, 0.22, 0.24), (gx - 0.15, gy, 1.42), 0.01, "frame"))
    add(bevel_box("gun_side_rib", (0.03, 0.06, 0.20), (gx - 0.17, gy - 0.05, 1.42), 0.008, "steel"))
    add(cyl("gun_barrel_shroud", 0.075, 0.46, (gx, gy - 0.01, 1.10), "z", "frame"))
    add(bevel_box("gun_shroud_vent_backing", (0.09, 0.03, 0.20), (gx, gy - 0.10, 1.10), 0.006, "frame"))
    add(bevel_box("gun_shroud_vent_bar_a", (0.07, 0.02, 0.02), (gx, gy - 0.12, 1.02), 0.004, "steel"))
    add(bevel_box("gun_shroud_vent_bar_b", (0.07, 0.02, 0.02), (gx, gy - 0.12, 1.10), 0.004, "steel"))
    add(bevel_box("gun_shroud_vent_bar_c", (0.07, 0.02, 0.02), (gx, gy - 0.12, 1.18), 0.004, "steel"))
    add(cyl("gun_barrel", 0.040, 0.66, (gx, gy - 0.01, 0.75), "z", "steel"))
    add(cyl("gun_muzzle", 0.062, 0.16, (gx, gy - 0.01, 0.37), "z", "steel"))
    add(bevel_box("gun_muzzle_port_a", (0.028, 0.02, 0.07), (gx - 0.022, gy - 0.072, 0.37), 0.006, "black"))
    add(bevel_box("gun_muzzle_port_b", (0.028, 0.02, 0.07), (gx + 0.022, gy - 0.072, 0.37), 0.006, "black"))
    add(bevel_box("gun_muzzle_port_c", (0.02, 0.028, 0.07), (gx - 0.072, gy - 0.01, 0.37), 0.006, "black"))
    add(torus("gun_band_a", 0.052, 0.012, (gx, gy - 0.01, 0.90), "steel", axis="z"))
    add(torus("gun_band_b", 0.052, 0.012, (gx, gy - 0.01, 0.62), "steel", axis="z"))
    add(torus("gun_barrel_ring_c", 0.052, 0.012, (gx, gy - 0.01, 0.50), "steel", axis="z"))
    add(torus("gun_barrel_ring_d", 0.052, 0.012, (gx, gy - 0.01, 0.76), "steel", axis="z"))
    add(torus("gun_muzzle_ring", 0.066, 0.012, (gx, gy - 0.01, 0.30), "steel", axis="z"))
    add(bevel_box("gun_mag", (0.10, 0.22, 0.34), (gx, gy - 0.22, 1.22), 0.03, "black", rot=(-10, 0, 0)))
    for k, zz in enumerate((1.14, 1.21, 1.28), start=1):
        add(bevel_box(f"gun_mag_rib_{chr(96 + k)}", (0.015, 0.18, 0.02), (gx - 0.055, gy - 0.22, zz), 0.004, "steel", rot=(-10, 0, 0)))
    add(bevel_box("gun_grip", (0.08, 0.12, 0.20), (gx, gy + 0.02, 1.74), 0.02, "black"))
    add(bevel_box("gun_ejection_port", (0.015, 0.10, 0.06), (gx - 0.105, gy + 0.05, 1.58), 0.004, "black"))
    add(cyl("gun_charging_handle", 0.018, 0.12, (gx - 0.16, gy + 0.15, 1.66), "x", "steel", segs=14))
    add(bevel_box("gun_charging_knob", (0.03, 0.05, 0.05), (gx - 0.22, gy + 0.15, 1.66), 0.008, "red_dark"))
    add(bevel_box("gun_trigger_guard_bottom", (0.12, 0.16, 0.025), (gx, gy - 0.03, 1.63), 0.006, "frame"))
    add(bevel_box("gun_trigger_guard_front", (0.08, 0.025, 0.11), (gx, gy - 0.10, 1.68), 0.006, "frame"))
    add(bevel_box("gun_trigger", (0.025, 0.03, 0.06), (gx, gy - 0.04, 1.68), 0.007, "steel"))
    add(bevel_box("gun_scope", (0.06, 0.12, 0.12), (gx, gy - 0.02, 1.80), 0.02, "red_dark"))
    add(cyl("gun_scope_lens", 0.030, 0.02, (gx, gy - 0.09, 1.80), "y", "glow", segs=20))
    add(cyl("gun_scope_turret_top", 0.022, 0.05, (gx, gy - 0.02, 1.88), "z", "steel", segs=16))
    add(cyl("gun_scope_turret_side", 0.020, 0.05, (gx - 0.055, gy - 0.02, 1.80), "x", "steel", segs=16))
    add(torus("gun_scope_lens_rim", 0.034, 0.006, (gx, gy - 0.10, 1.80), "steel", axis="y", segs=24, rings=10))
    add(bevel_box("gun_foregrip_mount", (0.10, 0.10, 0.08), (gx, gy - 0.12, 1.12), 0.015, "frame"))
    add(cyl("gun_foregrip", 0.028, 0.20, (gx, gy - 0.18, 1.04), "z", "black", segs=16))
    add(cyl("gun_foregrip_cap", 0.034, 0.03, (gx, gy - 0.18, 0.93), "z", "steel", segs=16))
    add(cyl("gun_side_scope", 0.035, 0.28, (gx - 0.20, gy - 0.06, 1.48), "z", "frame", segs=20))
    add(cyl("gun_side_scope_cap", 0.045, 0.05, (gx - 0.20, gy - 0.06, 1.64), "z", "steel", segs=20))

    # ---------------------------------------------------------------- legs
    for side, tag in ((1, "r"), (-1, "l")):
        x = 0.52 * side
        add(loft_round("thigh_" + tag, [
            (1.34, 0.26, 0.26, 0.00),
            (1.50, 0.31, 0.30, -0.01),
            (1.70, 0.34, 0.33, -0.01),
            (1.90, 0.35, 0.34, -0.01),
            (2.08, 0.30, 0.29, 0.00),
        ], (x, 0, 0), "red", power=4.4, n=20, segs=64, smooth=40))
        thigh_pts = [
            (-0.17, -0.26), (0.17, -0.26), (0.24, -0.14), (0.25, 0.18),
            (0.15, 0.28), (-0.15, 0.28), (-0.25, 0.18), (-0.24, -0.14),
        ]
        thigh_layer_pts = [
            (-0.14, -0.13), (0.14, -0.13), (0.20, 0.00), (0.14, 0.14),
            (-0.14, 0.14), (-0.20, 0.00),
        ]
        add(torus("thigh_top_cuff_" + tag, 0.31, 0.030, (0.54 * side, 0.0, 2.03), "red_dark", axis="z", segs=48, rings=16))
        add(torus("thigh_top_ring_" + tag, 0.315, 0.012, (0.54 * side, 0.0, 2.065), "steel", axis="z", segs=48, rings=16))
        add(plate_xz("thigh_plate_" + tag, thigh_pts, 0.14, (x, -0.31, 1.65), "red", 0.04,
                      cutouts=[(0.026, 0.16, 0.20, -0.055, -0.10, 0.0),
                               (0.026, 0.16, 0.20, 0.055, -0.10, 0.0)]))
        add(plate_xz("thigh_layer_" + tag, thigh_layer_pts, 0.10, (x, -0.345, 1.80), "red_dark", 0.035))
        add(bolt("thigh_plate_bolt_a_" + tag, x - 0.15, -0.405, 1.86, r=0.014, h=0.018))
        add(bolt("thigh_plate_bolt_b_" + tag, x + 0.15, -0.405, 1.86, r=0.014, h=0.018))

        add(bevel_box("thigh_layer_seam_" + tag, (0.012, 0.02, 0.18), (x, -0.405, 1.80), 0.004, "frame"))
        add(bevel_box("thigh_seam_" + tag, (0.34, 0.02, 0.012), (x, -0.39, 1.52), 0.004, "frame"))
        add(bevel_box("thigh_side_seam_" + tag, (0.012, 0.02, 0.28), (x + 0.16 * side, -0.39, 1.64), 0.004, "frame"))
        add(bolt("thigh_side_seam_bolt_" + tag, x + 0.16 * side, -0.40, 1.52, r=0.012, h=0.012))

        add(bevel_box("thigh_venting_backing_" + tag, (0.15, 0.06, 0.18), (x, -0.27, 1.55), 0.01, "frame"))
        for j, xo in enumerate((-0.055, 0.055), start=1):
            add(bevel_box(f"thigh_inner_bar_{tag}{j}", (0.012, 0.02, 0.14), (x + xo, -0.345, 1.55), 0.003, "steel"))
        add(bevel_box("thigh_side_" + tag, (0.08, 0.22, 0.30), (x + 0.30 * side, 0.0, 1.72), 0.025, "red_dark",
                      cutouts=[(0.16, 0.08, 0.16, 0.0, 0.0, 0.0)]))
        add(bevel_box("thigh_side_plate_" + tag, (0.035, 0.18, 0.24), (x + 0.34 * side, -0.01, 1.74), 0.014, "red",
                      cutouts=[(0.16, 0.06, 0.14, 0.0, 0.0, -0.02)]))
        add(bevel_box("thigh_side_vent_backing_" + tag, (0.05, 0.10, 0.18), (x + 0.275 * side, 0.0, 1.72), 0.008, "frame"))
        add(bevel_box("thigh_side_vent_bar_" + tag, (0.015, 0.02, 0.12), (x + 0.32 * side, 0.0, 1.72), 0.004, "steel"))
        add(cyl("thigh_side_bolt_a_" + tag, 0.018, 0.02, (x + 0.365 * side, -0.08, 1.82), "x", "steel", segs=12))
        add(cyl("thigh_side_bolt_b_" + tag, 0.018, 0.02, (x + 0.365 * side, -0.08, 1.66), "x", "steel", segs=12))
        add(sphere("knee_ball_" + tag, 0.21, (x, 0, 1.29), "frame"))
        knee_pts = [
            (-0.210, -0.210), (0.210, -0.210), (0.268, 0.000), (0.140, 0.268),
            (0.000, 0.350), (-0.140, 0.268), (-0.268, 0.000),
        ]
        add(plate_xz("knee_guard_" + tag, knee_pts, 0.20, (x, -0.24, 1.30), "red", 0.05,
                      cutouts=[(0.10, 0.12, 0.30, 0.0, 0.03, 0.0)]))
        add(bolt("knee_guard_bolt_a_" + tag, x - 0.13, -0.36, 1.30, r=0.014, h=0.014))
        add(bolt("knee_guard_bolt_b_" + tag, x + 0.13, -0.36, 1.30, r=0.014, h=0.014))
        add(bolt("knee_guard_top_bolt_" + tag, x, -0.36, 1.58, r=0.014, h=0.014))
        add(bevel_box("knee_venting_backing_" + tag, (0.12, 0.06, 0.14), (x, -0.15, 1.33), 0.01, "frame"))
        add(bevel_box("knee_inner_bar_" + tag, (0.016, 0.02, 0.10), (x, -0.275, 1.33), 0.004, "steel"))
        add(bevel_box("knee_cuff_top_" + tag, (0.34, 0.08, 0.07), (x, -0.36, 1.56), 0.02, "red_dark"))
        add(bevel_box("knee_cuff_lower_" + tag, (0.30, 0.08, 0.07), (x, -0.34, 1.10), 0.02, "red_dark"))
        add(bolt("knee_lower_bolt_a_" + tag, x - 0.11, -0.385, 1.10, r=0.014, h=0.014))
        add(bolt("knee_lower_bolt_b_" + tag, x + 0.11, -0.385, 1.10, r=0.014, h=0.014))
        add(bolt("knee_cuff_bolt_a_" + tag, x - 0.12, -0.405, 1.56, r=0.014, h=0.014))
        add(bolt("knee_cuff_bolt_b_" + tag, x + 0.12, -0.405, 1.56, r=0.014, h=0.014))
        add(bevel_box("knee_side_plate_" + tag, (0.035, 0.20, 0.20), (x + 0.21 * side, -0.20, 1.30), 0.012, "red_dark"))
        add(cyl("knee_hinge_out_" + tag, 0.10, 0.04, (x + 0.24 * side, 0, 1.30), "x", "frame", segs=24))
        add(cyl("knee_hinge_in_" + tag, 0.10, 0.04, (x - 0.24 * side, 0, 1.30), "x", "frame", segs=24))
        add(cyl("knee_hinge_bolt_" + tag, 0.028, 0.06, (x + 0.265 * side, 0, 1.30), "x", "steel", segs=14))
        add(cyl("knee_hinge_bolt_in_" + tag, 0.028, 0.06, (x - 0.265 * side, 0, 1.30), "x", "steel", segs=14))
        add(torus("knee_hinge_ring_out_" + tag, 0.072, 0.012, (x + 0.262 * side, 0, 1.30), "steel", axis="x", segs=24, rings=10))
        add(torus("knee_hinge_ring_in_" + tag, 0.072, 0.012, (x - 0.262 * side, 0, 1.30), "steel", axis="x", segs=24, rings=10))
        add(bevel_box("knee_trim_" + tag, (0.18, 0.04, 0.10), (x, -0.365, 1.28), 0.02, "red_dark"))
        add(bevel_box("knee_rear_plate_" + tag, (0.28, 0.06, 0.30), (x, 0.24, 1.30), 0.02, "red_dark",
                      cutouts=[(0.10, 0.20, 0.12, 0.0, 0.0, 0.0)]))
        add(bevel_box("knee_rear_bar_" + tag, (0.07, 0.015, 0.015), (x, 0.215, 1.30), 0.004, "steel"))
        add(loft_round("shin_" + tag, [
            (0.34, 0.21, 0.23, 0.00),
            (0.50, 0.24, 0.25, 0.00),
            (0.72, 0.28, 0.29, 0.015),
            (0.94, 0.32, 0.32, 0.03),
            (1.10, 0.31, 0.30, 0.02),
            (1.22, 0.27, 0.27, 0.00),
        ], (0.54 * side, 0, 0), "red", power=4.4, n=20, segs=64, smooth=40))
        shin_pts = [
            (-0.12, -0.30), (0.12, -0.30), (0.19, -0.18), (0.22, 0.12),
            (0.11, 0.26), (0.00, 0.30), (-0.11, 0.26), (-0.22, 0.12), (-0.19, -0.18),
        ]
        shin_layer_pts = [
            (-0.13, -0.10), (0.13, -0.10), (0.18, 0.02), (0.11, 0.15),
            (-0.11, 0.15), (-0.18, 0.02),
        ]
        add(plate_xz("shin_plate_" + tag, shin_pts, 0.14, (0.54 * side, -0.36, 0.78), "red", 0.04,
                      cutouts=[(0.026, 0.20, 0.20, -0.06, -0.06, 0.0),
                               (0.026, 0.20, 0.20, 0.06, -0.06, 0.0)]))
        add(bolt("shin_plate_bolt_a_" + tag, 0.39 * side, -0.44, 0.80, r=0.016, h=0.02))
        add(bolt("shin_plate_bolt_b_" + tag, 0.69 * side, -0.44, 0.80, r=0.016, h=0.02))
        add(plate_xz("shin_layer_" + tag, shin_layer_pts, 0.12, (0.54 * side, -0.39, 1.03), "red_dark", 0.04))
        add(bevel_box("shin_seam_" + tag, (0.36, 0.02, 0.012), (0.54 * side, -0.435, 0.88), 0.004, "frame"))
        add(bevel_box("shin_side_seam_" + tag, (0.012, 0.02, 0.28), (0.70 * side, -0.435, 0.84), 0.004, "frame"))
        add(bolt("shin_side_seam_bolt_" + tag, 0.70 * side, -0.445, 0.72, r=0.012, h=0.012))

        add(bevel_box("shin_venting_backing_" + tag, (0.15, 0.06, 0.24), (0.54 * side, -0.32, 0.72), 0.01, "frame"))
        for j, xo in enumerate((-0.06, 0.06), start=1):
            add(bevel_box(f"shin_inner_bar_{tag}{j}", (0.012, 0.02, 0.18), (0.54 * side + xo, -0.395, 0.72), 0.003, "steel"))
        add(bevel_box("shin_side_base_" + tag, (0.06, 0.26, 0.34), (0.54 * side + 0.30 * side, 0.0, 0.84), 0.02, "red_dark",
                      cutouts=[(0.12, 0.10, 0.18, 0.0, 0.0, 0.0)]))
        add(bevel_box("shin_side_plate_" + tag, (0.035, 0.20, 0.26), (0.54 * side + 0.335 * side, -0.01, 0.86), 0.014, "red",
                      cutouts=[(0.12, 0.08, 0.16, 0.0, 0.0, -0.02)]))
        add(bevel_box("shin_side_vent_backing_" + tag, (0.04, 0.12, 0.20), (0.54 * side + 0.285 * side, 0.0, 0.84), 0.008, "frame"))
        add(bevel_box("shin_side_vent_bar_" + tag, (0.015, 0.02, 0.14), (0.54 * side + 0.32 * side, 0.0, 0.84), 0.004, "steel"))
        add(cyl("shin_side_bolt_a_" + tag, 0.018, 0.02, (0.54 * side + 0.36 * side, -0.09, 0.93), "x", "steel", segs=12))
        add(cyl("shin_side_bolt_b_" + tag, 0.018, 0.02, (0.54 * side + 0.36 * side, -0.09, 0.79), "x", "steel", segs=12))
        add(bevel_box("shin_side_inner_base_" + tag, (0.05, 0.24, 0.30), (0.54 * side - 0.30 * side, 0.0, 0.82), 0.018, "red_dark"))
        add(bevel_box("shin_side_inner_plate_" + tag, (0.03, 0.18, 0.22), (0.54 * side - 0.33 * side, -0.01, 0.84), 0.012, "red"))
        add(bevel_box("shin_cuff_lower_" + tag, (0.30, 0.08, 0.08), (0.54 * side, -0.42, 0.46), 0.02, "red_dark"))
        add(bevel_box("shin_lower_plate_" + tag, (0.26, 0.10, 0.16), (0.54 * side, -0.36, 0.60), 0.02, "red_dark",
                      cutouts=[(0.10, 0.16, 0.05, 0.0, 0.0, 0.0)]))

        add(bevel_box("shin_lower_seam_" + tag, (0.012, 0.02, 0.12), (0.54 * side, -0.425, 0.60), 0.004, "frame"))
        add(bevel_box("shin_lower_backing_" + tag, (0.12, 0.04, 0.09), (0.54 * side, -0.30, 0.60), 0.008, "frame"))
        add(bevel_box("shin_lower_bar_" + tag, (0.08, 0.02, 0.02), (0.54 * side, -0.415, 0.60), 0.004, "steel"))
        add(bevel_box("shin_lower_side_" + tag, (0.06, 0.22, 0.22), (0.54 * side + 0.29 * side, 0.0, 0.60), 0.015, "red_dark",
                      cutouts=[(0.12, 0.10, 0.10, 0.0, 0.0, 0.0)]))
        add(bevel_box("shin_lower_side_backing_" + tag, (0.04, 0.12, 0.12), (0.54 * side + 0.26 * side, 0.0, 0.60), 0.006, "frame"))
        add(bevel_box("shin_lower_side_bar_" + tag, (0.015, 0.08, 0.02), (0.54 * side + 0.335 * side, 0.0, 0.60), 0.004, "steel"))
        add(bolt("shin_lower_side_bolt_a_" + tag, 0.88 * side, -0.07, 0.60, r=0.012, h=0.02))
        add(bolt("shin_lower_side_bolt_b_" + tag, 0.88 * side, 0.07, 0.60, r=0.012, h=0.02))
        for k, xo in enumerate((-0.08, 0.08), start=1):
            add(tube(f"shin_rear_hose_{tag}{k}", [
                (0.54 * side + xo, 0.34, 0.62), (0.54 * side + xo * 0.8, 0.32, 0.57),
                (0.54 * side + xo * 0.6, 0.30, 0.50),
            ], 0.014, "steel"))
            add(bevel_box(f"shin_rear_clamp_{tag}{k}", (0.03, 0.05, 0.05), (0.54 * side + xo * 0.8, 0.33, 0.60), 0.008, "frame"))
        add(torus("boot_cuff_" + tag, 0.22, 0.035, (0.54 * side, 0.0, 0.44), "red_dark", axis="z", segs=32, rings=14))
        add(bolt("shin_cuff_bolt_a_" + tag, 0.54 * side - 0.10, -0.465, 0.46, r=0.014, h=0.014))
        add(bolt("shin_cuff_bolt_b_" + tag, 0.54 * side + 0.10, -0.465, 0.46, r=0.014, h=0.014))
        add(bevel_box("calf_" + tag, (0.30, 0.14, 0.38), (0.54 * side, 0.32, 0.82), 0.04, "frame"))
        add(bevel_box("calf_rear_plate_" + tag, (0.30, 0.06, 0.30), (0.54 * side, 0.43, 0.84), 0.02, "red_dark",
                      cutouts=[(0.10, 0.20, 0.12, 0.0, 0.0, 0.0)]))
        add(bolt("calf_rear_bolt_a_" + tag, 0.54 * side - 0.10, 0.47, 0.90, r=0.013, h=0.013))
        add(bolt("calf_rear_bolt_b_" + tag, 0.54 * side + 0.10, 0.47, 0.90, r=0.013, h=0.013))
        add(bolt("calf_rear_bolt_c_" + tag, 0.54 * side - 0.10, 0.47, 0.77, r=0.013, h=0.013))
        add(bolt("calf_rear_bolt_d_" + tag, 0.54 * side + 0.10, 0.47, 0.77, r=0.013, h=0.013))
        add(bevel_box("calf_rear_bar_" + tag, (0.07, 0.015, 0.015), (0.54 * side, 0.405, 0.84), 0.004, "steel"))
        add(sphere("ankle_" + tag, 0.17, (0.54 * side, 0, 0.32), "frame"))
        add(sphere("foot_roll_" + tag, 0.10, (0.54 * side, 0, 0.32), "frame"))
        add(torus("boot_gasket_" + tag, 0.17, 0.025, (0.54 * side, 0.0, 0.38), "frame", axis="z", segs=32, rings=14))
        add(bevel_box("ankle_guard_" + tag, (0.28, 0.22, 0.18), (0.54 * side, -0.10, 0.26), 0.04, "red",
                      cutouts=[(0.10, 0.20, 0.06, 0.0, 0.0, 0.0)]))

        add(bevel_box("ankle_window_bar_" + tag, (0.08, 0.02, 0.012), (0.54 * side, -0.22, 0.26), 0.004, "steel"))
        add(bevel_box("ankle_front_plate_" + tag, (0.30, 0.10, 0.20), (0.54 * side, -0.31, 0.45), 0.03, "red_dark"))
        add(bevel_box("ankle_front_trim_" + tag, (0.26, 0.03, 0.03), (0.54 * side, -0.365, 0.50), 0.01, "red"))
        add(bolt("ankle_front_bolt_a_" + tag, 0.54 * side - 0.10, -0.38, 0.42, r=0.012, h=0.014))
        add(bolt("ankle_front_bolt_b_" + tag, 0.54 * side + 0.10, -0.38, 0.42, r=0.012, h=0.014))
        add(bevel_box("ankle_guard_trim_" + tag, (0.30, 0.04, 0.025), (0.54 * side, -0.10, 0.36), 0.006, "red_dark"))
        add(cyl("ankle_hinge_out_" + tag, 0.10, 0.05, (0.74 * side, 0.0, 0.32), "x", "frame", segs=20))
        add(cyl("ankle_hinge_in_" + tag, 0.10, 0.05, (0.34 * side, 0.0, 0.32), "x", "frame", segs=20))
        add(cyl("ankle_hinge_bolt_" + tag, 0.025, 0.05, (0.78 * side, 0.0, 0.32), "x", "steel", segs=14))
        add(cyl("ankle_hinge_bolt_in_" + tag, 0.025, 0.05, (0.29 * side, 0.0, 0.32), "x", "steel", segs=14))
        add(torus("ankle_hinge_ring_out_" + tag, 0.070, 0.011, (0.762 * side, 0.0, 0.32), "steel", axis="x", segs=24, rings=10))
        add(torus("ankle_hinge_ring_in_" + tag, 0.070, 0.011, (0.305 * side, 0.0, 0.32), "steel", axis="x", segs=24, rings=10))
        foot_rot = (0, 0, 12.0 * side)
        add(bevel_box("sole_" + tag, (0.44, 0.82, 0.12), (0.55 * side, -0.14, 0.06), 0.03, "black", rot=foot_rot))
        add(bevel_box("foot_" + tag, (0.42, 0.60, 0.22), (0.55 * side, -0.10, 0.20), 0.10, "red", rot=foot_rot,
                      cutouts=[(0.25, 0.18, 0.05, 0.11 * side, -0.08, 0.03)]))
        add(bevel_box("foot_vent_backing_" + tag, (0.04, 0.20, 0.08), (0.60 * side, -0.18, 0.23), 0.01, "frame", rot=foot_rot))
        add(bevel_box("foot_vent_bar_" + tag, (0.015, 0.16, 0.02), (0.78 * side, -0.18, 0.23), 0.004, "steel", rot=foot_rot))
        add(bevel_box("toe_side_" + tag, (0.04, 0.24, 0.10), (0.79 * side, -0.46, 0.16), 0.012, "red_dark", rot=foot_rot))
        add(bevel_box("toe_foot_seam_" + tag, (0.40, 0.035, 0.04), (0.55 * side, -0.34, 0.21), 0.008, "frame", rot=foot_rot))
        add(bevel_box("sole_side_plate_" + tag, (0.03, 0.72, 0.08), (0.79 * side, -0.14, 0.06), 0.008, "red_dark", rot=foot_rot))
        add(bevel_box("toe_lip_" + tag, (0.34, 0.02, 0.04), (0.55 * side, -0.58, 0.08), 0.006, "steel", rot=foot_rot))
        add(bevel_box("heel_plate_" + tag, (0.22, 0.04, 0.14), (0.55 * side, 0.42, 0.12), 0.012, "red_dark", rot=foot_rot))

        add(tube("heel_brace_" + tag, [
            (0.70 * side, 0.38, 0.14), (0.68 * side, 0.28, 0.26), (0.60 * side, 0.10, 0.34),
        ], 0.018, "steel"))
        for k, y in enumerate((-0.50, -0.14, 0.20), start=1):
            add(bevel_box(f"sole_cleat_{tag}{k}", (0.03, 0.10, 0.06), (0.81 * side, y, 0.06), 0.008, "frame", rot=foot_rot))
        add(bevel_box("toe_" + tag, (0.42, 0.34, 0.17), (0.55 * side, -0.40, 0.14), 0.08, "red", rot=foot_rot))
        add(bevel_box("toe_front_seam_" + tag, (0.018, 0.02, 0.14), (0.585 * side, -0.575, 0.15), 0.004, "frame", rot=foot_rot))
        add(bevel_box("toe_ridge_" + tag, (0.30, 0.13, 0.05), (0.55 * side, -0.47, 0.24), 0.04, "red_dark", rot=foot_rot))
        add(cyl("toe_ridge_bolt_a_" + tag, 0.012, 0.012, (0.45 * side, -0.47, 0.27), "z", "steel", segs=12))
        add(cyl("toe_ridge_bolt_b_" + tag, 0.012, 0.012, (0.65 * side, -0.47, 0.27), "z", "steel", segs=12))

        add(bevel_box("heel_cap_" + tag, (0.26, 0.10, 0.14), (0.55 * side, 0.34, 0.16), 0.04, "red_dark", rot=foot_rot))
        add(bevel_box("heel_" + tag, (0.34, 0.26, 0.20), (0.55 * side, 0.24, 0.14), 0.04, "frame", rot=foot_rot))
        add(bevel_box("instep_" + tag, (0.30, 0.26, 0.12), (0.55 * side, -0.02, 0.34), 0.04, "red_dark", rot=foot_rot))
        add(bolt("shin_bolt_a_" + tag, 0.54 * side, -0.46, 1.02))
        add(bolt("shin_bolt_b_" + tag, 0.54 * side, -0.44, 0.60))
        add(bolt("thigh_bolt_a_" + tag, x, -0.405, 1.84))
        add(bolt("thigh_bolt_b_" + tag, x, -0.39, 1.46))
        add(bevel_box("thigh_lower_plate_" + tag, (0.26, 0.08, 0.14), (x, -0.34, 1.45), 0.02, "red_dark",
                      cutouts=[(0.10, 0.16, 0.05, 0.0, 0.0, 0.0)]))
        add(bevel_box("thigh_lower_backing_" + tag, (0.12, 0.04, 0.08), (x, -0.28, 1.45), 0.008, "frame"))
        add(bevel_box("thigh_lower_bar_" + tag, (0.08, 0.02, 0.02), (x, -0.395, 1.45), 0.004, "steel"))
        add(bevel_box("thigh_rear_plate_" + tag, (0.28, 0.08, 0.20), (x, 0.33, 1.80), 0.03, "red_dark",
                      cutouts=[(0.12, 0.16, 0.06, 0.0, 0.0, 0.0)]))
        add(bevel_box("thigh_rear_backing_" + tag, (0.14, 0.04, 0.08), (x, 0.28, 1.80), 0.008, "frame"))
        add(bevel_box("thigh_rear_bar_" + tag, (0.10, 0.02, 0.02), (x, 0.375, 1.80), 0.004, "steel"))
        add(bolt("thigh_rear_bolt_a_" + tag, x - 0.10, 0.38, 1.88, r=0.014, h=0.014))
        add(bolt("thigh_rear_bolt_b_" + tag, x + 0.10, 0.38, 1.88, r=0.014, h=0.014))
        add(bolt("thigh_rear_bolt_c_" + tag, x - 0.10, 0.38, 1.72, r=0.014, h=0.014))
        add(bolt("thigh_rear_bolt_d_" + tag, x + 0.10, 0.38, 1.72, r=0.014, h=0.014))
        add(bevel_box("thigh_inner_plate_" + tag, (0.06, 0.20, 0.26), (x - 0.29 * side, 0.0, 1.70), 0.015, "red_dark",
                      cutouts=[(0.12, 0.10, 0.12, 0.0, 0.0, 0.0)]))
        add(bevel_box("thigh_inner_backing_" + tag, (0.04, 0.12, 0.14), (x - 0.26 * side, 0.0, 1.70), 0.008, "frame"))
        add(bevel_box("thigh_inner_bar_" + tag, (0.015, 0.08, 0.02), (x - 0.335 * side, 0.0, 1.70), 0.004, "steel"))
        for k, xo in enumerate((-0.08, 0.08), start=1):
            add(tube(f"thigh_rear_hose_{tag}{k}", [
                (x + xo, 0.36, 1.70), (x + xo * 0.6, 0.33, 1.58), (x + xo * 0.4, 0.31, 1.48),
            ], 0.014, "steel"))
            add(bevel_box(f"thigh_rear_clamp_{tag}{k}", (0.03, 0.05, 0.05), (x + xo * 0.8, 0.34, 1.64), 0.008, "frame"))

    stay_prefixes = (
        "knee_", "shin_", "calf_", "ankle_", "sole_", "foot_", "toe_",
        "heel_", "instep_", "ground",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if not name.startswith(stay_prefixes):
            parts[i] = element + f"\n  | move(0, 0, {v(LEG_LIFT)})"
    torso_stay = (
        "pelvis_", "hip_", "thigh_", "knee_", "shin_", "calf_", "ankle_",
        "sole_", "foot_", "toe_", "heel_", "instep_", "ground",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if not name.startswith(torso_stay):
            parts[i] = parts[i] + f"\n  | move(0, 0, {v(-TORSO_DROP)})"
    lower_stay = ("ankle_", "sole_", "foot_", "toe_", "heel_", "instep_", "ground")
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if not name.startswith(lower_stay):
            parts[i] = parts[i] + f"\n  | move(0, 0, {v(SHIN_LIFT)})"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("pad_"):
            parts[i] += "\n  | scale(1.00, 1, 1)"
    arm_stretch = (
        "elbow_", "forearm_", "wrist_", "hand_", "finger_", "thumb_",
        "knuckle_", "grip_", "trigger_", "gun_",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(arm_stretch):
            parts[i] += "\n  | move(0, 0, -2.90)"
            parts[i] += "\n  | scale(1, 1, 1.08)"
            parts[i] += "\n  | move(0, 0, 2.90)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        m = re.search(r"_([lr])\d*$", name)
        if m and name.startswith(("upper_", "bicep_")):
            side = -1 if m.group(1) == "l" else 1
            parts[i] += f"\n  | move({v(-1.08 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.08, 1.08, 1)"
            parts[i] += f"\n  | move({v(1.08 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("thigh_") or name.startswith("hip_skirt_"):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.54 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.00, 1.00, 1)"
            parts[i] += f"\n  | move({v(0.54 * side)}, 0, 0)"
    foot_narrow = ("boot_", "sole_", "toe_", "heel_", "foot_", "instep_")
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(foot_narrow):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.54 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.08, 1.06, 1)"
            parts[i] += f"\n  | move({v(0.54 * side)}, 0, 0)"
    shin_shift_stay = (
        "shin_", "calf_", "knee_", "ankle_", "boot_", "sole_", "foot_",
        "toe_", "heel_", "instep_", "ground",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("shin_", "calf_", "knee_")):
            parts[i] += f"\n  | move(0, 0, {v(-0.32)})"
            parts[i] += f"\n  | scale(1, 1, {SHIN_STRETCH})"
            parts[i] += f"\n  | move(0, 0, {v(0.32)})"
        elif not name.startswith(shin_shift_stay):
            parts[i] += f"\n  | move(0, 0, {v(SHIN_EXT)})"
    thigh_shift_stay = (
        "thigh_", "hip_skirt_", "shin_", "calf_", "knee_", "ankle_", "boot_",
        "sole_", "foot_", "toe_", "heel_", "instep_", "ground",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("thigh_", "hip_skirt_")):
            parts[i] += f"\n  | move(0, 0, {v(-SHIN_KNEE_Z)})"
            parts[i] += f"\n  | scale(1, 1, {THIGH_STRETCH})"
            parts[i] += f"\n  | move(0, 0, {v(SHIN_KNEE_Z)})"
        elif not name.startswith(thigh_shift_stay):
            parts[i] += f"\n  | move(0, 0, {v(THIGH_EXT)})"
    finger_lower_prefixes = (
        "finger_lower_", "finger_tip_", "finger_joint2_", "finger_joint_sleeve_b_",
    )
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        m = re.search(r"_r([1-4])$", name)
        if m and name.startswith(finger_lower_prefixes) and not name.startswith(("finger_grip_", "finger_trigger_")):
            yj = (-0.15, -0.07, 0.01, 0.09)[int(m.group(1)) - 1]
            j = int(m.group(1))
            parts[i] += f"\n  | move(0, {v(-yj)}, {v(-1.6293)})"
            parts[i] += f"\n  | rot({v(-(10.0 + 2.0 * j))}, 0, 0)"
            parts[i] += f"\n  | move(0, {v(yj)}, {v(1.6293)})"
            if name.startswith("finger_tip_"):
                parts[i] += f"\n  | move(0, {v(0.0122 - yj)}, {v(-1.4894)})"
                parts[i] += f"\n  | rot({v(-(14.0 + 2.0 * j))}, 0, 0)"
                parts[i] += f"\n  | move(0, {v(yj - 0.0122)}, {v(1.4894)})"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name in ("thumb_tip_r", "thumb_tip_armor_r"):
            parts[i] += f"\n  | move(0, {v(0.22)}, {v(-1.6815)})"
            parts[i] += "\n  | rot(-16.0, 0, 0)"
            parts[i] += f"\n  | move(0, {v(-0.22)}, {v(1.6815)})"
    arm_elbow_z = 2.90 + SHIN_EXT + THIGH_EXT
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(arm_stretch):
            parts[i] += f"\n  | move(0, 0, {v(-arm_elbow_z)})"
            parts[i] += "\n  | scale(1, 1, 1.04)"
            parts[i] += f"\n  | move(0, 0, {v(arm_elbow_z)})"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("pad_"):
            side = -1 if re.search(r"_l\d*$", name) else 1
            parts[i] += f"\n  | move({v(-1.03 * side)}, 0, {v(-3.55)})"
            tilt = 30.0
            parts[i] += f"\n  | rot(0, {v(tilt * side)}, 0)"
            parts[i] += f"\n  | move({v(1.03 * side)}, 0, {v(3.55)})"
            parts[i] += f"\n  | move(0, 0, {v(-3.55)})"
            parts[i] += "\n  | scale(1, 1, 0.96)"
            parts[i] += f"\n  | move(0, 0, {v(3.55)})"
            parts[i] += f"\n  | move({v(-1.03 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.05, 1, 1)"
            parts[i] += f"\n  | move({v(1.03 * side)}, 0, 0)"
            parts[i] += "\n  | move(0, 0, 0.15)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("collar_"):
            parts[i] += f"\n  | move(0, 0, {v(-0.03)})"
            parts[i] += "\n  | scale(0.92, 1, 1)"
    hip_pivot_z = 2.20 + LEG_LIFT + SHIN_LIFT + SHIN_EXT + THIGH_EXT
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("hip_skirt_"):
            side = -1 if re.search(r"_l\d*$", name) else 1
            parts[i] += f"\n  | move({v(-0.47 * side)}, 0, {v(-hip_pivot_z)})"
            parts[i] += f"\n  | rot(0, {v(-8.0 * side)}, 0)"
            parts[i] += f"\n  | move({v(0.47 * side)}, 0, {v(hip_pivot_z)})"
            parts[i] += f"\n  | move({v(-0.47 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.10, 1, 1)"
            parts[i] += f"\n  | move({v(0.47 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("finger_", "thumb_")) and "_r" in name:
            parts[i] += f"\n  | move(0, 0, {v(-1.72)})"
            parts[i] += "\n  | scale(1, 1, 1.10)"
            parts[i] += f"\n  | move(0, 0, {v(1.72)})"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("gun_") and not name.startswith("gun_forearm_mount"):
            parts[i] += "\n  | move(1.20, 0, -1.927)"
            parts[i] += "\n  | rot(0, 12.0, 0)"
            parts[i] += "\n  | move(-1.20, 0, 1.927)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        m = re.search(r"_r([1-4])$", name)
        if m and name.startswith("finger_") and not name.startswith(("finger_grip_", "finger_trigger_")):
            yj = (-0.15, -0.07, 0.01, 0.09)[int(m.group(1)) - 1]
            parts[i] += f"\n  | move(0, {v(-yj)}, {v(-1.72)})"
            parts[i] += "\n  | rot(-8.0, 0, 0)"
            parts[i] += f"\n  | move(0, {v(yj)}, {v(1.72)})"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        m = re.search(r"_r([1-4])$", name)
        if m and name.startswith("finger_") and not name.startswith(("finger_grip_", "finger_trigger_")):
            parts[i] += "\n  | move(0, 0.03, 0)"
            parts[i] += "\n  | scale(1, 1.15, 1)"
            parts[i] += "\n  | move(0, -0.03, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("hand_", "finger_", "thumb_")) and re.search(r"_r[1-4]?$", name):
            parts[i] += "\n  | move(1.10, 0, -1.927)"
            parts[i] += "\n  | scale(1.05, 1.05, 1.05)"
            parts[i] += "\n  | move(-1.10, 0, 1.927)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("core_bezel", "core_ring", "core_hex_frame", "core_glow", "core_hot", "core_bolt_")):
            parts[i] += "\n  | move(0, 0, -3.40)"
            parts[i] += "\n  | scale(0.88, 1, 0.88)"
            parts[i] += "\n  | move(0, 0, 3.40)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("thigh_") and name.endswith(("_l", "_r")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.54 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.08, 1, 1)"
            parts[i] += f"\n  | move({v(0.54 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("thigh_plate_", "thigh_plate_bolt_", "thigh_layer_", "thigh_layer_seam_", "thigh_seam_")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.27 * side)}, 0, 0)"
            parts[i] += f"\n  | rot(0, 0, {v(3.0 * side)})"
            parts[i] += f"\n  | move({v(0.27 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("forearm_plate_", "forearm_plate_bolt_", "forearm_seam_",
                            "forearm_venting_backing_", "forearm_inner_bar_")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.89 * side)}, 0, 0)"
            parts[i] += f"\n  | rot(0, 0, {v(3.0 * side)})"
            parts[i] += f"\n  | move({v(0.89 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("shin_", "calf_")) and name.endswith(("_l", "_r")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.54 * side)}, 0, 0)"
            parts[i] += "\n  | scale(1.04, 1, 1)"
            parts[i] += f"\n  | move({v(0.54 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("shin_plate_", "shin_plate_bolt_", "shin_layer_", "shin_seam_",
                            "shin_inner_bar_", "shin_side_seam_")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.32 * side)}, 0, 0)"
            parts[i] += f"\n  | rot(0, 0, {v(2.5 * side)})"
            parts[i] += f"\n  | move({v(0.32 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("upper_front_plate_", "upper_front_vent_")):
            side = -1 if name.endswith("_l") else 1
            parts[i] += f"\n  | move({v(-0.95 * side)}, 0, 0)"
            parts[i] += f"\n  | rot(0, 0, {v(2.5 * side)})"
            parts[i] += f"\n  | move({v(0.95 * side)}, 0, 0)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith(("pelvis_front", "codpiece_")):
            parts[i] += "\n  | move(0, 0, -2.20)"
            parts[i] += "\n  | scale(1.0, 1, 1.0)"
            parts[i] += "\n  | move(0, 0, 2.20)"
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        if name.startswith("thumb_") and name.endswith("_r"):
            parts[i] += f"\n  | move(0, {v(0.20)}, {v(-1.93)})"
            parts[i] += f"\n  | rot({v(-15.0)}, 0, 0)"
            parts[i] += f"\n  | move(0, {v(-0.20)}, {v(1.93)})"
    finger_splay = {1: -8.0, 2: -3.0, 3: 3.0, 4: 8.0}
    for i, element in enumerate(parts):
        name = element.split("=", 1)[0].strip()
        m = re.search(r"_r([1-4])$", name)
        if m and name.startswith("finger_"):
            angle = finger_splay[int(m.group(1))]
            parts[i] += f"\n  | move({v(-1.21)}, 0, {v(-1.85)})"
            parts[i] += f"\n  | rot(0, {v(angle)}, 0)"
            parts[i] += f"\n  | move({v(1.21)}, 0, {v(1.85)})"
    return "\n\n".join(parts) + "\n"


def leg_ankle_rise(thigh_deg, shin_deg, hip_z=2.20 + LEG_LIFT + SHIN_LIFT + SHIN_EXT + THIGH_EXT,
                   knee_z=SHIN_KNEE_Z, ankle_z=0.32):
    """How far the ankle rises when thigh and shin turn about X.

    With ankle = -(thigh + shin) the foot stays level; this is the vertical part
    of the chain that a root translation must cancel to put the feet back down.
    """
    thigh = math.radians(thigh_deg)
    shin_net = math.radians(thigh_deg + shin_deg)
    knee_world_z = hip_z + (knee_z - hip_z) * math.cos(thigh)
    ankle_world_z = knee_world_z + (ankle_z - knee_z) * math.cos(shin_net)
    return ankle_world_z - ankle_z


def solve_matching_shin(thigh_deg, target_rise):
    """Find the shin angle (increasing branch) that gives the same ankle rise."""
    lo, hi = 10.0, 115.0
    if leg_ankle_rise(thigh_deg, hi) < target_rise:
        raise SystemExit("cannot match the tall-leg rise inside the knee limit")
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if leg_ankle_rise(thigh_deg, mid) < target_rise:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


# Asymmetric reference-like stride: the screen-left (gun-side) leg is forward
# and bent more; the screen-right leg sits back. Solve the right shin so both
# ankles rise by the same amount and can share one root drop.
STRIDE_L_THIGH, STRIDE_L_SHIN = -12.0, 24.0
STRIDE_L_ANKLE = -(STRIDE_L_THIGH + STRIDE_L_SHIN)
STRIDE_R_THIGH = -8.0
STRIDE_RISE = leg_ankle_rise(STRIDE_L_THIGH, STRIDE_L_SHIN)
STRIDE_R_SHIN = solve_matching_shin(STRIDE_R_THIGH, STRIDE_RISE)
STRIDE_R_ANKLE = -(STRIDE_R_THIGH + STRIDE_R_SHIN)
STRIDE_RISE_R = leg_ankle_rise(STRIDE_R_THIGH, STRIDE_R_SHIN)
if abs(STRIDE_RISE - STRIDE_RISE_R) > 1e-9:
    raise SystemExit("left/right stride ankle rises do not match")
STRIDE_ROOT_Z = -STRIDE_RISE

POSE_CHANNELS = [
    ("pelvis", STRIDE_ROOT_Z),
    ("head", 0.0),
    ("hip_roll_r", -10.0),
    ("hip_roll_l", 10.0),
    ("upper_arm_r", -4.0),
    ("forearm_r", -30.0),
    ("upper_arm_l", -16.0),
    ("forearm_l", -28.0),
    ("thigh_l", STRIDE_L_THIGH),
    ("shin_l", STRIDE_L_SHIN),
    ("ankle_l", STRIDE_L_ANKLE),
    ("foot_roll_l", -10.0),
    ("thigh_r", STRIDE_R_THIGH),
    ("shin_r", STRIDE_R_SHIN),
    ("ankle_r", STRIDE_R_ANKLE),
    ("foot_roll_r", 10.0),
]

GUN_PARTS = [
    "gun_receiver", "gun_stock", "gun_top_rail", "gun_rail_tooth_a", "gun_rail_tooth_b", "gun_rail_tooth_c", "gun_rail_tooth_d", "gun_rear_sight", "gun_front_sight", "gun_red_shroud", "gun_red_side",
    "gun_side_inset", "gun_side_rib", "gun_barrel_shroud", "gun_shroud_vent_backing", "gun_shroud_vent_bar_a", "gun_shroud_vent_bar_b", "gun_shroud_vent_bar_c", "gun_barrel", "gun_muzzle",
    "gun_band_a", "gun_band_b", "gun_barrel_ring_c", "gun_barrel_ring_d", "gun_muzzle_ring",
    "gun_muzzle_port_a", "gun_muzzle_port_b", "gun_muzzle_port_c",
    "gun_mag", "gun_mag_rib_a", "gun_mag_rib_b", "gun_mag_rib_c",
    "gun_grip", "gun_ejection_port", "gun_charging_handle", "gun_charging_knob",
    "gun_scope", "gun_scope_lens", "gun_scope_turret_top", "gun_scope_turret_side", "gun_scope_lens_rim",
    "gun_foregrip_mount", "gun_foregrip", "gun_foregrip_cap",
    "gun_vent_backing", "gun_vent_bar_a", "gun_vent_bar_b", "gun_vent_bar_c",
    "gun_side_scope", "gun_side_scope_cap",
    "gun_trigger_guard_bottom", "gun_trigger_guard_front", "gun_trigger",
    "gun_stock_plate", "gun_stock_backing", "gun_stock_bar", "gun_stock_bolt_a",
    "gun_stock_bolt_b", "gun_stock_cheek", "gun_stock_butt", "gun_stock_butt_bolt_a", "gun_stock_butt_bolt_b",
]


def rig(part_names, pose_test=False):
    """Joint list for the red mech. Every part is owned by at most one joint.

    A joint's own name must match a part, because Scene::pose_in_place stops its
    carry loop when the joint has no namesake part. The ankle ball was renamed
    ankle_r/ankle_l for exactly that reason.
    """
    joints = []

    def joint(name, axis, pivot, limits, carries, parent=None):
        item = {
            "name": name,
            "axis": axis,
            "pivot": pivot,
            "limits": limits,
            "carries": carries,
        }
        if parent is not None:
            item["parent"] = parent
        joints.append(item)

    joint("head", [0, 0, 1], [0, 0, 3.90 - HEAD_DROP + LEG_LIFT + SHIN_LIFT - TORSO_DROP + SHIN_EXT + THIGH_EXT], [-40, 40], [
        "faceplate", "brow", "chin", "cheek_r", "eye_socket_r", "eye_r", "eye_bridge", "face_ridge", "ear_r",
        "ear_cap_r", "cheek_l", "eye_socket_l", "eye_l", "ear_l", "ear_cap_l",
        "mouth_vent", "mouth_vent_bar_1", "mouth_vent_bar_2", "mouth_vent_bar_3",
        "crest_base", "head_seam_front",
        "temple_r", "temple_l",
        "jaw_r", "jaw_l", "face_vent_r", "face_vent_l",
        "chin_vent", "ear_ring_r", "ear_ring_l",
        "ear_pod_r", "ear_pod_l", "ear_pod_ring_r", "ear_pod_ring_l",
        "ear_pod_cap_r", "ear_pod_cap_l", "ear_pod_bolt_r", "ear_pod_bolt_l",
        "face_bar_r", "face_bar_l",
        "visor_hood", "cheek_armor_r", "cheek_armor_l",

        "ear_hose_r", "ear_hose_l", "neck_gasket", "neck_bellows_a", "neck_bellows_b",
        "crest_ridge", "ear_bracket_r", "ear_bracket_l",
        "head_rear_plate", "head_rear_backing", "head_rear_bar",
        "head_rear_bolt_a", "head_rear_bolt_b",
        "head_rear_hose_l", "head_rear_hose_r", "head_rear_clamp_l", "head_rear_clamp_r",
    ])

    for tag, side in (("r", 1), ("l", -1)):
        upper = [
            f"shoulder_ball_{tag}", f"shoulder_ball_ring_{tag}", f"shoulder_axle_{tag}", f"socket_{tag}",
            f"pauldron_{tag}", f"pad_rim_{tag}", f"pad_plate_{tag}", f"pad_top_{tag}",
            f"pad_cut_backing_{tag}", f"pad_upper_vent_backing_{tag}", f"pad_upper_vent_bar_{tag}", f"pad_upper_vent_bar_b_{tag}", f"pad_upper_vent_bar_c_{tag}",
            f"pad_rim_bolt_a_{tag}", f"pad_rim_bolt_b_{tag}", f"pad_rim_bolt_c_{tag}",
            f"pad_rim_bolt_d_{tag}", f"pad_rim_bolt_e_{tag}",
            f"pad_face_vent_backing_{tag}", f"pad_face_vent_bar_a_{tag}", f"pad_face_vent_bar_b_{tag}",
            f"pad_face_vent_tall_backing_{tag}", f"pad_face_vent_diag_{tag}",
            f"pad_face_trim_top_{tag}", f"pad_face_trim_bottom_{tag}", f"pad_face_trim_in_{tag}",
            f"pad_face_trim_out_{tag}",
            f"pad_face_vent_bridge_backing_{tag}", f"pad_face_vent_bridge_bar_{tag}",
            f"pad_face_vent_piston_{tag}", f"pad_face_vent_collar_a_{tag}", f"pad_face_vent_collar_b_{tag}",
            f"pad_face_vent_hose_{tag}",
            f"pad_back_vent_backing_{tag}", f"pad_back_vent_bar_a_{tag}", f"pad_back_vent_bar_b_{tag}",
            f"pad_inner_backing_{tag}", f"pad_inner_hose_{tag}", f"pad_lower_backing_{tag}",
            f"pad_lower_hose_{tag}", f"pad_outer_shell_{tag}", f"pad_bay_hose_a_{tag}",
            f"pad_bay_hose_c_{tag}", f"pad_bay_piston_{tag}",
            f"pad_bay_lower_bar_{tag}", f"pad_bay_inner_floor_{tag}", f"pad_bay_inner_wall_{tag}",
            f"pad_bay_inner_wall_backing_{tag}", f"pad_bay_inner_wall_bar_a_{tag}", f"pad_bay_inner_wall_bar_b_{tag}",
            f"pad_bay_trim_top_{tag}", f"pad_bay_trim_bottom_{tag}",
            f"pad_top_vent_backing_{tag}", f"pad_top_slat_a_{tag}", f"pad_top_slat_b_{tag}", f"pad_top_slat_c_{tag}",
            f"pad_top_vent_bolt_a_{tag}", f"pad_top_vent_bolt_b_{tag}",
            f"pad_lip_{tag}", f"pad_lip_slot_{tag}", f"pad_frame_{tag}",
            f"pad_vent_{tag}", f"pad_slat_a_{tag}", f"pad_slat_b_{tag}", f"pad_slat_c_{tag}",
            f"pad_vent_bolt_a_{tag}", f"pad_vent_bolt_b_{tag}", f"pad_vent_bolt_c_{tag}",
            f"pad_vent_bolt_d_{tag}", f"shoulder_guard_{tag}",
            f"shoulder_guard_trim_{tag}", f"shoulder_piston_{tag}", f"shoulder_hose_{tag}",
            f"pad_outer_vent_{tag}", f"pad_outer_slat_a_{tag}", f"pad_outer_slat_b_{tag}", f"pad_outer_slat_c_{tag}",
            f"upper_plate_{tag}", f"upper_outer_plate_{tag}", f"upper_outer_backing_{tag}",
            f"upper_front_plate_{tag}",
            f"upper_front_vent_a_{tag}", f"upper_front_vent_b_{tag}", f"upper_front_vent_c_{tag}",
            f"upper_outer_bar_{tag}", f"upper_outer_bolt_a_{tag}", f"upper_outer_bolt_b_{tag}",
            f"upper_rear_plate_{tag}", f"upper_rear_backing_{tag}", f"upper_rear_bar_{tag}",
            f"upper_inner_plate_{tag}", f"upper_inner_backing_{tag}", f"upper_inner_bar_{tag}",
            f"upper_rear_hose_{tag}1", f"upper_rear_hose_{tag}2", f"upper_rear_clamp_{tag}1",
            f"upper_rear_clamp_{tag}2",
            f"bicep_plate_{tag}", f"bicep_venting_backing_{tag}", f"upper_seam_{tag}",
            f"upper_arm_cuff_lower_{tag}", f"upper_mid_ring_{tag}", f"upper_arm_cuff_bolt_a_{tag}", f"upper_arm_cuff_bolt_b_{tag}",
            f"upper_top_ring_{tag}", f"upper_top_bolt_a_{tag}", f"upper_top_bolt_b_{tag}",
            f"upper_arm_hose_{tag}", f"upper_arm_clamp_{tag}",
            f"bicep_inner_bar_a_{tag}", f"bicep_inner_bar_b_{tag}",
        ]
        # Shoulder shells, sockets and pad armor stay fixed on the torso; only the arm rotates.
        upper = [n for n in upper if not (n.startswith("pad_") or n.startswith("shoulder_")
                                         or n.startswith("socket_") or n.startswith("pauldron_"))]
        fore = [
            f"elbow_ball_{tag}", f"elbow_ball_ring_{tag}", f"elbow_guard_{tag}", f"elbow_guard_bolt_a_{tag}", f"elbow_guard_bolt_b_{tag}",
            f"elbow_inner_bolt_{tag}", f"forearm_plate_{tag}", f"forearm_seam_{tag}",
            f"forearm_plate_bolt_a_{tag}", f"forearm_plate_bolt_b_{tag}",
            f"elbow_vent_backing_{tag}", f"elbow_vent_bar_{tag}",
            f"forearm_venting_backing_{tag}", f"forearm_inner_bar_a_{tag}", f"forearm_inner_bar_b_{tag}",
            f"forearm_inner_bar_c_{tag}", f"forearm_rear_plate_{tag}", f"forearm_rear_backing_{tag}",
            f"forearm_rear_bar_{tag}",
            f"forearm_side_plate_{tag}", f"forearm_side_backing_{tag}", f"forearm_side_bar_a_{tag}",
            f"forearm_side_bar_b_{tag}",
            f"forearm_cuff_{tag}", f"forearm_rear_hose_{tag}1", f"forearm_rear_hose_{tag}2",
            f"forearm_rear_clamp_{tag}1", f"forearm_rear_clamp_{tag}2", f"forearm_lower_cuff_{tag}",
            f"forearm_inner_bar_{tag}", f"wrist_{tag}", f"wrist_guard_{tag}", f"wrist_ring_{tag}",
            f"wrist_hinge_out_{tag}", f"wrist_hinge_in_{tag}", f"wrist_hinge_bolt_{tag}",
            f"wrist_hinge_bolt_in_{tag}", f"wrist_hinge_ring_out_{tag}", f"wrist_hinge_ring_in_{tag}",
            f"hand_vent_backing_{tag}", f"hand_vent_bar_{tag}",
            f"wrist_guard_bolt_{tag}", f"hand_{tag}", f"hand_plate_{tag}",
            f"hand_guard_{tag}",
            f"hand_guard_vent_{tag}", f"hand_guard_slat_{tag}",
            f"knuckle_plate_{tag}", f"knuckle_bolt_a_{tag}", f"knuckle_bolt_b_{tag}",
        ]
        if tag == "r":
            fore += ["knuckle_bolt_r", "thumb_r", "thumb_armor_r", "thumb_joint_r", "thumb_tip_r",
                     "thumb_tip_armor_r"]
            fore += [f"finger_upper_r{i}" for i in range(1, 5)]
            fore += [f"finger_lower_r{i}" for i in range(1, 5)]
            fore += [f"finger_tip_r{i}" for i in range(1, 5)]
            fore += [f"finger_joint_r{i}" for i in range(1, 5)]
            fore += [f"finger_joint2_r{i}" for i in range(1, 5)]
            fore += [f"finger_armor_r{i}" for i in range(1, 5)]
            fore += [f"finger_lower_armor_r{i}" for i in range(1, 5)]
            fore += [f"finger_tip_armor_r{i}" for i in range(1, 5)]
            fore += [f"finger_joint_sleeve_a_r{i}" for i in range(1, 5)]
            fore += [f"finger_joint_sleeve_b_r{i}" for i in range(1, 5)]
            fore += [f"finger_tip_pad_r{i}" for i in range(1, 5)]
        else:
            fore += ["thumb_grip_l", "thumb_grip_armor_l"]
            fore += [f"finger_grip_l{i}" for i in range(1, 5)]
            fore += [f"finger_grip_armor_l{i}" for i in range(1, 5)]
            fore += [f"finger_grip_wrap_l{i}" for i in range(1, 5)]
            fore += [f"finger_grip_wrap_armor_l{i}" for i in range(1, 5)]
            fore += [f"grip_finger_joint_l{i}" for i in range(1, 5)]
            fore += ["finger_trigger_l", "finger_trigger_armor_l", "gun_forearm_mount_l",
                     "gun_forearm_mount_bolt_l", "trigger_finger_joint_l"]
            fore += ["hand_grip_bridge_l"]
            fore += GUN_PARTS
        joint(f"upper_arm_{tag}", [1, 0, 0] if tag == "l" else [0, 1, 0], [1.03 * side, 0, 3.52 + LEG_LIFT + SHIN_LIFT - TORSO_DROP + SHIN_EXT + THIGH_EXT], [-75, 35], upper)
        joint(f"forearm_{tag}", [1, 0, 0], [1.08 * side, 0, 2.78 + LEG_LIFT + SHIN_LIFT - TORSO_DROP + SHIN_EXT + THIGH_EXT], [-100, 115], fore,
              parent=f"upper_arm_{tag}")

        thigh = [
            f"hip_ball_{tag}", f"hip_ball_ring_{tag}", f"hip_axle_{tag}", f"hip_skirt_{tag}",
            f"hip_skirt_trim_{tag}", f"hip_skirt_cap_{tag}", f"hip_skirt_cap_bolt_{tag}", f"hip_skirt_cap_bar_a_{tag}", f"hip_skirt_cap_bar_b_{tag}",
            f"hip_skirt_backing_{tag}", f"hip_skirt_bar_{tag}",
            f"hip_skirt_plate_{tag}", f"hip_skirt_lower_{tag}", f"hip_skirt_bolt_a_{tag}", f"hip_skirt_bolt_b_{tag}", f"hip_skirt_seam_{tag}", f"hip_skirt_seam_bolt_a_{tag}", f"hip_skirt_seam_bolt_b_{tag}",
            f"hip_skirt_rear_plate_{tag}", f"hip_skirt_rear_bolt_a_{tag}", f"hip_skirt_rear_bolt_b_{tag}", f"hip_skirt_rear_backing_{tag}", f"hip_skirt_rear_bar_{tag}",
            f"hip_skirt_side_backing_{tag}", f"hip_skirt_side_bar_{tag}",
            f"thigh_top_cuff_{tag}", f"thigh_top_ring_{tag}",
            f"thigh_plate_{tag}", f"thigh_layer_{tag}", f"thigh_layer_seam_{tag}", f"thigh_seam_{tag}",
            f"thigh_plate_bolt_a_{tag}", f"thigh_plate_bolt_b_{tag}",
            f"thigh_venting_backing_{tag}", f"thigh_inner_bar_{tag}1", f"thigh_inner_bar_{tag}2",
            f"thigh_side_{tag}", f"thigh_side_plate_{tag}", f"thigh_side_bolt_a_{tag}",
            f"thigh_side_bolt_b_{tag}", f"thigh_side_vent_backing_{tag}", f"thigh_side_vent_bar_{tag}",
            f"thigh_bolt_a_{tag}", f"thigh_bolt_b_{tag}", f"thigh_lower_plate_{tag}",
            f"thigh_lower_backing_{tag}", f"thigh_lower_bar_{tag}",
            f"thigh_rear_plate_{tag}", f"thigh_rear_backing_{tag}", f"thigh_rear_bar_{tag}",
            f"thigh_rear_bolt_a_{tag}", f"thigh_rear_bolt_b_{tag}", f"thigh_rear_bolt_c_{tag}", f"thigh_rear_bolt_d_{tag}",
            f"thigh_inner_plate_{tag}", f"thigh_inner_backing_{tag}", f"thigh_inner_bar_{tag}",
            f"thigh_rear_hose_{tag}1", f"thigh_rear_hose_{tag}2", f"thigh_rear_clamp_{tag}1",
            f"thigh_rear_clamp_{tag}2",
        ]
        shin = [
            f"knee_ball_{tag}", f"knee_guard_{tag}", f"knee_guard_bolt_a_{tag}", f"knee_guard_bolt_b_{tag}",
            f"knee_guard_top_bolt_{tag}",
            f"knee_venting_backing_{tag}", f"knee_inner_bar_{tag}", f"knee_side_plate_{tag}", f"knee_trim_{tag}",
            f"knee_rear_plate_{tag}", f"knee_rear_bar_{tag}",
            f"knee_cuff_top_{tag}", f"knee_cuff_bolt_a_{tag}", f"knee_cuff_bolt_b_{tag}",
            f"shin_plate_{tag}", f"shin_layer_{tag}", f"shin_seam_{tag}",
            f"shin_plate_bolt_a_{tag}", f"shin_plate_bolt_b_{tag}",
            f"shin_side_seam_{tag}", f"shin_side_seam_bolt_{tag}", f"shin_venting_backing_{tag}",
            f"shin_inner_bar_{tag}1", f"shin_inner_bar_{tag}2", f"calf_{tag}", f"shin_bolt_a_{tag}",
            f"calf_rear_plate_{tag}", f"calf_rear_bolt_a_{tag}", f"calf_rear_bolt_b_{tag}", f"calf_rear_bolt_c_{tag}", f"calf_rear_bolt_d_{tag}", f"calf_rear_bar_{tag}",
            f"shin_side_base_{tag}", f"shin_side_plate_{tag}", f"shin_side_bolt_a_{tag}", f"shin_side_bolt_b_{tag}",
            f"shin_side_vent_backing_{tag}", f"shin_side_vent_bar_{tag}",
            f"shin_side_inner_base_{tag}", f"shin_side_inner_plate_{tag}",
            f"shin_cuff_lower_{tag}", f"shin_lower_plate_{tag}", f"shin_lower_seam_{tag}", f"shin_lower_backing_{tag}",
            f"shin_lower_bar_{tag}", f"shin_lower_side_{tag}", f"shin_lower_side_backing_{tag}",
            f"shin_lower_side_bar_{tag}", f"shin_lower_side_bolt_a_{tag}", f"shin_lower_side_bolt_b_{tag}", f"shin_rear_hose_{tag}1", f"shin_rear_hose_{tag}2",
            f"shin_rear_clamp_{tag}1", f"shin_rear_clamp_{tag}2", f"boot_cuff_{tag}", f"shin_cuff_bolt_a_{tag}", f"shin_cuff_bolt_b_{tag}",
            f"knee_hinge_out_{tag}", f"knee_hinge_in_{tag}", f"knee_hinge_bolt_{tag}",
            f"knee_hinge_bolt_in_{tag}", f"knee_hinge_ring_out_{tag}", f"knee_hinge_ring_in_{tag}", f"shin_bolt_b_{tag}",
            f"knee_cuff_lower_{tag}", f"knee_lower_bolt_a_{tag}", f"knee_lower_bolt_b_{tag}",
        ]
        ankle = [
            f"ankle_guard_{tag}", f"ankle_window_bar_{tag}", f"ankle_guard_trim_{tag}",
            f"ankle_front_plate_{tag}", f"ankle_front_trim_{tag}",
            f"ankle_front_bolt_a_{tag}", f"ankle_front_bolt_b_{tag}",
            f"ankle_hinge_out_{tag}", f"ankle_hinge_in_{tag}", f"ankle_hinge_bolt_{tag}",
            f"ankle_hinge_bolt_in_{tag}", f"ankle_hinge_ring_out_{tag}", f"ankle_hinge_ring_in_{tag}",
        ]
        foot = [
            f"boot_gasket_{tag}", f"sole_{tag}", f"foot_{tag}", f"toe_{tag}",
            f"toe_front_seam_{tag}",
            f"toe_ridge_{tag}", f"heel_{tag}", f"heel_cap_{tag}", f"instep_{tag}",
            f"toe_ridge_bolt_a_{tag}", f"toe_ridge_bolt_b_{tag}",
            f"foot_vent_backing_{tag}", f"foot_vent_bar_{tag}", f"toe_side_{tag}",
            f"toe_foot_seam_{tag}", f"sole_side_plate_{tag}", f"toe_lip_{tag}",
            f"heel_plate_{tag}", f"heel_brace_{tag}", f"sole_cleat_{tag}1", f"sole_cleat_{tag}2",
            f"sole_cleat_{tag}3",
        ]
        joint(f"hip_roll_{tag}", [0, 1, 0], [0.47 * side, 0, 2.20 + LEG_LIFT + SHIN_LIFT + SHIN_EXT + THIGH_EXT], [-20, 20], [])
        joint(f"thigh_{tag}", [1, 0, 0], [0.47 * side, 0, 2.20 + LEG_LIFT + SHIN_LIFT + SHIN_EXT + THIGH_EXT], [-45, 75], thigh,
              parent=f"hip_roll_{tag}")
        joint(f"shin_{tag}", [1, 0, 0], [0.52 * side, 0, SHIN_KNEE_Z], [0, 115], shin,
              parent=f"thigh_{tag}")
        joint(f"ankle_{tag}", [1, 0, 0], [0.54 * side, 0, 0.32], [-45, 45], ankle,
              parent=f"shin_{tag}")
        joint(f"foot_roll_{tag}", [0, 1, 0], [0.54 * side, 0, 0.32], [-30, 30], foot,
              parent=f"ankle_{tag}")

    child_owned = set()
    for item in joints:
        child_owned.add(item["name"])
        child_owned.update(item["carries"])
    root_carries = sorted(part_names - child_owned - {"ground", "pelvis"})
    for item in joints:
        item.setdefault("parent", "pelvis")
    joints.insert(0, {
        "name": "pelvis",
        "kind": "prismatic",
        "axis": [0, 0, 1],
        "pivot": [0, 0, 0],
        "limits": [-0.25, 0.10],
        "carries": root_carries,
    })

    channels = []
    if pose_test:
        channels = [
            {"joint": name, "easing": "linear", "keys": [[0, value]]}
            for name, value in POSE_CHANNELS
        ]
    return json.dumps({"degrees": True, "joints": joints, "channels": channels}, indent=2) + "\n"


def check_rig(rig_text, part_names):
    data = json.loads(rig_text)
    owner = {}
    seen_joints = set()
    for item in data["joints"]:
        name = item["name"]
        parent = item.get("parent")
        if parent is not None and parent not in seen_joints:
            raise SystemExit(f"joint {name} names unknown or later parent {parent}")
        if name not in part_names:
            raise SystemExit(f"joint {name} has no namesake part")
        if name in owner:
            raise SystemExit(f"part {name} is claimed twice")
        owner[name] = name
        seen_joints.add(name)
    for item in data["joints"]:
        for carried in item["carries"]:
            if carried not in part_names:
                raise SystemExit(f"joint {item['name']} carries missing part {carried}")
            if carried in owner:
                raise SystemExit(
                    f"part {carried} is owned by {owner[carried]} and also carried by {item['name']}"
                )
            owner[carried] = item["name"]
    print(f"rig ok: {len(data['joints'])} joints, {len(owner)} driven parts")


def main():
    pipe_text = build()
    with open(OUT_PIPE, "w", encoding="utf-8", newline="\n") as f:
        f.write("# Generated by tools/mech_red.py - do not hand-edit.\n\n")
        f.write(pipe_text)
    part_names = set(re.findall(r"^([a-z][a-z0-9_]*) = ", pipe_text, flags=re.MULTILINE))
    rest = rig(part_names, False)
    posed = rig(part_names, True)
    check_rig(rest, part_names)
    check_rig(posed, part_names)
    with open(OUT_RIG, "w", encoding="utf-8", newline="\n") as f:
        f.write(rest)
    with open(OUT_POSE, "w", encoding="utf-8", newline="\n") as f:
        f.write(posed)
    print(
        f"pose: ankle_rise_l={STRIDE_RISE:.9f} ankle_rise_r={STRIDE_RISE_R:.9f} "
        f"root_z={STRIDE_ROOT_Z:.9f} right_shin={STRIDE_R_SHIN:.6f}"
    )
    print(f"wrote {OUT_PIPE}, {OUT_RIG}, {OUT_POSE}")


if __name__ == "__main__":
    main()
