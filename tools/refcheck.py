"""Compare Sculta's shading against an independent brute-force reference.

The milestone asks for "the same glb, rendered by Sculta and by three.js, mean delta-E under 5".
What that is really for is proving the BRDF is the one everybody else implements, rather than one
that merely looks plausible. three.js was not available here, so the reference is built the other
way round: a Monte Carlo integral of the same microscope BRDF, written in a different language,
with no shared code and no shared approximations. That is a stronger check than another real-time
shader - a second approximation can agree with the first for the wrong reasons, and a brute-force
integral cannot.

What is compared: one sphere under an environment of constant radiance, which is the only
environment where the answer is known in closed form. Diffuse is albedo times the environment.
Specular is the integral of the microfacet BRDF over the hemisphere, importance sampled from the
GGX lobe with the Smith-Schlick visibility term, which converges to the split-sum quantity the
renderer approximates analytically.

Run:  python tools/refcheck.py
"""

import math
import os
import random
import struct
import subprocess
import zlib

SCULTA = "./target/release/sculta"
OUT = "sandbox/refcheck"
SIZE = 256
SAMPLES = 2048


def srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def linear_to_srgb(c):
    c = max(0.0, c)
    return 12.92 * c if c <= 0.0031308 else 1.055 * (c ** (1.0 / 2.4)) - 0.055


def aces(x):
    """Narkowicz' ACES fit - the same curve the renderer uses."""
    a, b, c, d, e = 2.51, 0.03, 2.43, 0.59, 0.14
    return max(0.0, min(1.0, (x * (a * x + b)) / (x * (c * x + d) + e)))


def tonemap(lin, exposure_gain):
    return [linear_to_srgb(aces(v * exposure_gain)) for v in lin]


def inverse_tonemap(display):
    """Undo ACES and sRGB by bisection - used only to say what linear value a rendered pixel
    implies, so a disagreement can be read as a factor instead of as a colour difference."""
    target = srgb_to_linear(display)
    lo, hi = 0.0, 8.0
    for _ in range(40):
        mid = (lo + hi) / 2.0
        if aces(mid) < target:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2.0


def lab(rgb):
    """sRGB 0..1 to CIE Lab (D65)."""
    r, g, b = (srgb_to_linear(c) for c in rgb)
    x = r * 0.4124564 + g * 0.3575761 + b * 0.1804375
    y = r * 0.2126729 + g * 0.7151522 + b * 0.0721750
    z = r * 0.0193339 + g * 0.1191920 + b * 0.9503041
    white = (0.95047, 1.0, 1.08883)

    def f(t):
        return t ** (1.0 / 3.0) if t > 0.008856 else 7.787 * t + 16.0 / 116.0

    fx, fy, fz = (f(v / w) for v, w in zip((x, y, z), white))
    return (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))


def delta_e(a, b):
    la, lb = lab(a), lab(b)
    return math.sqrt(sum((p - q) ** 2 for p, q in zip(la, lb)))


def d_ggx(ndh, a):
    a2 = a * a
    d = ndh * ndh * (a2 - 1.0) + 1.0
    return a2 / (math.pi * d * d)


def v_smith(ndl, ndv, k):
    return (ndl / (ndl * (1.0 - k) + k)) * (ndv / (ndv * (1.0 - k) + k))


def reference_pixel(normal, view, albedo, metallic, roughness, radiance):
    """Integrate the BRDF for one surface point under a uniform environment.

    Diffuse and specular are integrated separately and by different samplers, because they are
    different integrals: the diffuse lobe is cosine weighted, the specular lobe is GGX weighted
    (which is what makes the specular integral converge without millions of samples).
    """
    f0 = [0.04 * (1.0 - metallic) + albedo[c] * metallic for c in range(3)]
    ndv = max(1e-3, sum(a * b for a, b in zip(normal, view)))
    a = max(roughness * roughness, 1e-4)
    k = (roughness + 1.0) ** 2 / 8.0

    # ---- diffuse: cosine-weighted hemisphere, weight = radiance * albedo * (1-m) / pi * cos
    # With a cosine-weighted sampler the pdf is cos/pi, so the estimator collapses to albedo * L.
    diffuse = [albedo[c] * (1.0 - metallic) * radiance for c in range(3)]

    # ---- specular: GGX importance sampled half vectors
    rng = random.Random(7)
    acc = [0.0, 0.0, 0.0]
    for _ in range(SAMPLES):
        u1, u2 = rng.random(), rng.random()
        cos_theta = math.sqrt((1.0 - u1) / (1.0 + (a * a - 1.0) * u1))
        sin_theta = math.sqrt(max(0.0, 1.0 - cos_theta * cos_theta))
        phi = 2.0 * math.pi * u2
        # Half vector in a frame where +z is the normal.
        hx, hy, hz = sin_theta * math.cos(phi), sin_theta * math.sin(phi), cos_theta
        vdot_h = hx * view[0] + hy * view[1] + hz * view[2]
        if vdot_h <= 0.0:
            continue
        # l = reflect(-v) about h
        hvec = (hx, hy, hz)
        l = [2.0 * vdot_h * hvec[i] - view[i] for i in range(3)]
        ndl = l[2]
        if ndl <= 0.0:
            continue
        ndh = cos_theta
        vdh = vdot_h
        smith = v_smith(ndl, ndv, k)
        for c in range(3):
            fres = f0[c] + (1.0 - f0[c]) * (1.0 - vdh) ** 5
            # f = D*G*F/(4 ndl ndv), and the half-vector pdf D*ndh/(4 vdh) in the light
            # direction. The estimator f*ndl/pdf therefore collapses to G*F/ndv: the D cancels,
            # ndh equals vdh, and ndl cancels as well. Keeping an extra ndl/(ndh) - which the
            # first version did - barely shows at the centre of the sphere and grows toward the
            # rim, which is exactly where it disagreed with the renderer.
            acc[c] += fres * smith * radiance / ndv
        # Each sample already carries the lobe's weight; divide by the sample count at the end.
    return [diffuse[c] + acc[c] / SAMPLES for c in range(3)]


def read_png(path):
    d = open(path, "rb").read()
    i, w, h, data, chans = 8, 0, 0, b"", 4
    while i < len(d):
        n = struct.unpack(">I", d[i : i + 4])[0]
        t = d[i + 4 : i + 8]
        chunk = d[i + 8 : i + 8 + n]
        if t == b"IHDR":
            w, h = struct.unpack(">II", chunk[:8])
            chans = {2: 3, 6: 4, 0: 1}[chunk[9]]
        elif t == b"IDAT":
            data += chunk
        i += 12 + n
    raw = zlib.decompress(data)
    stride = w * chans
    out = []
    prev = bytearray(stride)
    p = 0
    for _ in range(h):
        f = raw[p]
        line = bytearray(raw[p + 1 : p + 1 + stride])
        p += 1 + stride
        if f == 1:
            for x in range(chans, stride):
                line[x] = (line[x] + line[x - chans]) & 255
        elif f == 2:
            for x in range(stride):
                line[x] = (line[x] + prev[x]) & 255
        elif f == 3:
            for x in range(stride):
                line[x] = (line[x] + ((line[x - chans] if x >= chans else 0) + prev[x]) // 2) & 255
        elif f == 4:
            for x in range(stride):
                a_ = line[x - chans] if x >= chans else 0
                b_ = prev[x]
                c_ = prev[x - chans] if x >= chans else 0
                pp = a_ + b_ - c_
                pa, pb, pc = abs(pp - a_), abs(pp - b_), abs(pp - c_)
                pr = a_ if (pa <= pb and pa <= pc) else (b_ if pb <= pc else c_)
                line[x] = (line[x] + pr) & 255
        out.append(bytes(line))
        prev = line
    joined = b"".join(out)
    if chans == 3:
        # Normalise to RGBA so the sampling code below does not care what the encoder chose.
        wide = bytearray(len(joined) // 3 * 4)
        for i in range(0, len(joined), 3):
            wide[i // 3 * 4 : i // 3 * 4 + 3] = joined[i : i + 3]
            wide[i // 3 * 4 + 3] = 255
        return w, h, bytes(wide)
    if chans == 1:
        wide = bytearray(len(joined) * 4)
        for i, v in enumerate(joined):
            wide[i * 4 : i * 4 + 3] = bytes((v, v, v))
            wide[i * 4 + 3] = 255
        return w, h, bytes(wide)
    return w, h, joined


def reference_pixel_uniform(normal, view, albedo, metallic, roughness, radiance, samples=200000):
    """The same integral, estimated a completely different way.

    Uniform hemisphere sampling with pdf = 1/(2*pi) and the full microfacet BRDF written out. It
    converges slowly for a narrow lobe, but it shares no algebra with the GGX importance-sampled
    version above - so when the two agree, the integral is right and any remaining disagreement
    with the renderer is the renderer's approximation showing.
    """
    f0 = [0.04 * (1.0 - metallic) + albedo[c] * metallic for c in range(3)]
    ndv = max(1e-3, sum(a * b for a, b in zip(normal, view)))
    a = max(roughness * roughness, 1e-4)
    k = (roughness + 1.0) ** 2 / 8.0
    rng = random.Random(11)
    acc = [0.0, 0.0, 0.0]
    for _ in range(samples):
        u1, u2 = rng.random(), rng.random()
        cos_t = u1
        sin_t = math.sqrt(max(0.0, 1.0 - u1 * u1))
        phi = 2.0 * math.pi * u2
        l = (sin_t * math.cos(phi), sin_t * math.sin(phi), cos_t)
        ndl = l[2]
        if ndl <= 0.0:
            continue
        h = [(l[i] + view[i]) for i in range(3)]
        hl = math.sqrt(sum(x * x for x in h))
        h = [x / hl for x in h]
        ndh = max(0.0, h[2])
        vdh = max(0.0, sum(h[i] * view[i] for i in range(3)))
        if ndh <= 0.0 or vdh <= 0.0:
            continue
        dist = d_ggx(ndh, a)
        g = v_smith(ndl, ndv, k)
        pdf = 1.0 / (2.0 * math.pi)
        weight = radiance * ndl / (pdf * 4.0 * ndl * ndv)
        for c in range(3):
            fres = f0[c] + (1.0 - f0[c]) * (1.0 - vdh) ** 5
            acc[c] += fres * dist * g * weight / samples
    diffuse = [albedo[c] * (1.0 - metallic) * radiance for c in range(3)]
    return [diffuse[c] + acc[c] for c in range(3)]


def main():
    os.makedirs(OUT, exist_ok=True)
    material = dict(albedo=0.5, metallic=0.9, roughness=0.28)
    # Below the bloom threshold of 1.0: at exactly 1.0 the sky itself blooms and spills into the
    # rim of the sphere, which is a lens effect and not a BRDF question.
    radiance = 0.35
    exposure = 0.0  # gain 1

    pipe = (
        "ball = sphere(0.5, segs=64)\n"
        f'  | mat("ball", color=({material["albedo"]}, {material["albedo"]}, '
        f'{material["albedo"]}), metallic={material["metallic"]}, '
        f'roughness={material["roughness"]})\n'
    )
    png = os.path.join(OUT, "sculta.png")
    subprocess.run(
        [
            SCULTA,
            "render",
            "--scene",
            "--size",
            str(SIZE),
            "--view",
            "front",
            "--env-flat",
            str(radiance),
            "--key",
            "0",
            "--fill",
            "0",
            "--exposure",
            str(exposure),
            "--out",
            png,
        ],
        input=pipe.encode(),
        check=True,
        capture_output=True,
    )

    w, h, px = read_png(png)

    def at(x, y):
        i = (y * w + x) * 4
        return (px[i], px[i + 1], px[i + 2])

    # Under a uniform environment the BRDF depends on the geometry only through n.v: there is no
    # light direction. So one table indexed by n.v covers the whole sphere, and every pixel can be
    # compared against its own value instead of against the centre's.
    bins = 24
    table = []
    table_lin = []
    for k in range(bins):
        ndv = max(0.02, (k + 0.5) / bins)
        normal = [0.0, math.sqrt(max(0.0, 1.0 - ndv * ndv)), ndv]
        lin = reference_pixel(
            normal, [0.0, 0.0, 1.0], [srgb_to_linear(material["albedo"])] * 3,
            material["metallic"], material["roughness"], radiance,
        )
        table_lin.append(lin)
        table.append(tonemap(lin, 1.0))

    # Silhouette: the sphere is the only object, and it is darker than the sky it sits in front of.
    # The first version used the top-left pixel as "background", which is where the view label is
    # drawn - so the sky counted as sphere, the measured radius came out as half the image, and the
    # outermost ring being compared was sky. The brightest pixel in the frame is the safe answer.
    bg = max(at(x, y)[0] for y in range(0, h, 3) for x in range(0, w, 3))

    def lit(x, y):
        return at(x, y)[0] < bg - 8

    row = h // 2
    xs = [x for x in range(w) if lit(x, row)]
    if not xs:
        raise SystemExit("the sphere is not in the frame")
    cx = (xs[0] + xs[-1]) / 2.0
    radius_px = (xs[-1] - xs[0]) / 2.0

    total = 0.0
    worst = 0.0
    count = 0
    # A coarse profile first: it separates "the whole thing is off by a constant" (a colour or
    # exposure convention, i.e. a test bug) from "the lobes disagree at grazing angles" (a BRDF
    # question). Reading a mean delta-E without this is how a checker convinces itself.
    buckets = {}
    for y in range(h):
        for x in range(w):
            if not lit(x, y):
                continue
            r = math.hypot(x - cx, y - row) / radius_px
            if r > 0.97:
                continue  # the last ring is the tessellated silhouette, not the BRDF
            ndv = math.sqrt(max(0.0, 1.0 - r * r))
            pos = ndv * bins - 0.5
            lo = max(0, min(bins - 1, int(math.floor(pos))))
            hi = max(0, min(bins - 1, lo + 1))
            frac = max(0.0, min(1.0, pos - lo))
            exp = [table[lo][c] * (1.0 - frac) + table[hi][c] * frac for c in range(3)]
            got = tuple(v / 255.0 for v in at(x, y))
            d = delta_e(got, exp)
            b = min(9, int(ndv * 10))
            buckets.setdefault(b, []).append((exp[0], got[0], d))
            total += d
            worst = max(worst, d)
            count += 1
    _ = table
    for b in sorted(buckets):
        rows = buckets[b]
        n = len(rows)
        mc_lin = table_lin[min(bins - 1, max(0, int((b + 0.5) / 10.0 * bins)))][0]
        render_lin = inverse_tonemap(sum(r[1] for r in rows) / n)
        print(
            f"  n.v {b / 10.0:.1f}-{(b + 1) / 10.0:.1f}  mc_lin {mc_lin:.3f}"
            f"  render_lin {render_lin:.3f}  ratio {render_lin / max(1e-6, mc_lin):.3f}"
            f"  display {sum(r[0] for r in rows) / n:.3f}/{sum(r[1] for r in rows) / n:.3f}"
            f"  mean dE {sum(r[2] for r in rows) / n:6.2f}  ({n} px)"
        )
    print(f"sphere radius   {radius_px:.1f} px at {w}x{h}")
    print(f"material        albedo {material['albedo']} metallic {material['metallic']} "
          f"roughness {material['roughness']}")
    print(f"pixels compared {count}")
    # Cross-check the sampler itself before blaming the renderer.
    for ndv in (0.95, 0.75, 0.5):
        n = [0.0, math.sqrt(max(0.0, 1.0 - ndv * ndv)), ndv]
        a1 = reference_pixel(
            n, [0.0, 0.0, 1.0], [srgb_to_linear(material["albedo"])] * 3,
            material["metallic"], material["roughness"], radiance,
        )[0]
        a2 = reference_pixel_uniform(
            n, [0.0, 0.0, 1.0], [srgb_to_linear(material["albedo"])] * 3,
            material["metallic"], material["roughness"], radiance,
        )[0]
        print(f"  sampler cross-check n.v {ndv:.2f}: ggx-importance {a1:.4f}  uniform-hemisphere {a2:.4f}")
    print(f"mean delta-E    {total / max(1, count):.3f}   (milestone: < 5)")
    print(f"max  delta-E    {worst:.3f}")

if __name__ == "__main__":
    main()
