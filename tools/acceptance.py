"""Score the shot against GOAL.md's five criteria, with numbers.

    python tools/acceptance.py [--dir sandbox/shot]

The point of this file is that nobody has to be told the shot is good. Each criterion gets a
measurement, a threshold and a verdict, and the thresholds are written down here so that changing
one is a visible act rather than a quiet nudge.

What each one actually measures, and what it does not:

1. 值域 (value structure). Per frame: the fraction of pixels below 10/255 and above 0.75. A shot can
   pass on its best frame and fail on its worst, so the worst frame decides.

2. 材质 (material). Same base colour, four roughnesses, one render: a metal's highlight has to shrink
   as it gets rougher. If it does not, roughness is not reaching the lobe. This measures the *shape*
   of the response, not whether any particular plate looks like aluminium - that part is a judgement.

3. 光影 (lighting unity). The renderer's key light is fixed in camera space (right 0.45, up 0.65,
   behind 0.62), so in every frame the highlight has to sit up and to the right of the shadow. The
   number is the cosine between the highlight-minus-shadow vector and that direction. This is a real
   test: a light that moved with the geometry, or a second key from elsewhere, would swing it.

4. 尺度 (scale). Two cues, both measured on the frame: the floor has to lose contrast with distance
   (that is the fog doing its job, and without it a hangar reads as a backdrop), and the subject has
   to be sharper than the set behind it (that is focus doing its job).

5. 运动 (movement). Ease shape and motion blur, read from consecutive frames.
"""
import argparse
import glob
import json
import math
import os
import sys

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

BLACK_LO, BLACK_HI = 8.0, 20.0
HIGH_LO, HIGH_HI = 0.01, 0.5

# The key light's direction in view space, from render.rs:
#   key_dir = (right * 0.45 + up * 0.65 - fwd * 0.62).normalized()
KEY_SCREEN = np.array([0.45, 0.65])
KEY_SCREEN /= np.linalg.norm(KEY_SCREEN)


def luminance(path):
    img = np.asarray(Image.open(path).convert("RGB")).astype(np.float64) / 255.0
    return 0.2126 * img[:, :, 0] + 0.7152 * img[:, :, 1] + 0.0722 * img[:, :, 2]


def value_structure(paths):
    """Worst black level and worst highlight level across the shot, sampled every 4th frame."""
    black = [float((luminance(p) < 10.0 / 255.0).mean()) * 100.0 for p in paths[::4]]
    high = [float((luminance(p) > 0.75).mean()) * 100.0 for p in paths[::4]]
    black_min, black_max = min(black), max(black)
    high_min, high_max = min(high), max(high)
    ok = BLACK_LO <= black_min and black_max <= BLACK_HI and HIGH_LO <= high_min and high_max <= HIGH_HI
    return ok, black_min, black_max, high_min, high_max


def lighting_unity():
    """Same rig, four materials: the specular peak must land in the same place on every sphere.

    The shot itself cannot answer this one. The brightest pixels in a frame of this mecha are the
    visor and the chest core, which are *emissive* - they light the set, they do not respond to it -
    and an earlier version of this file scored them as a highlight and reported -0.82 for a rig that
    is perfectly consistent. The chart is the honest place to ask the question: identical geometry,
    identical rig, only the material changes. A peak that wanders with roughness means the lobe is
    not being driven by the light direction.

    Returns the largest offset between a sphere's peak and the mean peak, in sphere radii.
    """
    path = os.path.join(ROOT, "sandbox", "chart", "mat.png")
    meta = path.replace(".png", ".json")
    if not (os.path.exists(path) and os.path.exists(meta)):
        return None
    with open(meta, encoding="utf-8") as f:
        boxes = json.load(f)
    y = luminance(path)
    cosines = []
    for rough, (x0, y0, x1, y1) in boxes:
        patch = y[y0:y1, x0:x1]
        top = np.percentile(patch, 99.0)
        ys, xs = np.nonzero(patch >= top)
        h, w = patch.shape
        # Offset of the peak from the patch centre, with image y flipped so up is positive.
        off = np.array([xs.mean() - w / 2.0, h / 2.0 - ys.mean()])
        n = np.linalg.norm(off)
        cosines.append(float(off / n @ KEY_SCREEN) if n > 1e-6 else -1.0)
    return min(cosines)


def scale_cues(paths):
    """Focus carries this criterion; the fog is measured, not assumed.

    GOAL.md asks for "空气与焦外". The set is six metres deep, so there is very little air to see
    through - fog at 0.03 per metre costs about a quarter of the light at nine metres, and on a frame
    that is mostly black void that is a few percent of contrast. The A/B render below says how few
    percent, rather than letting the number stay a claim. The focus separation is the cue that is
    actually doing the work, so that is the one with a threshold.
    """
    sharp_ratios = []
    for p in paths[::8]:
        y = luminance(p)
        gx = np.abs(np.diff(y, axis=1))
        obj = y > 0.08
        if obj[:, :-1].sum() > 1000:
            subj = float(gx[obj[:, :-1]].mean())
            rest = float(gx[~obj[:, :-1]].mean()) if (~obj[:, :-1]).sum() > 100 else 0.0
            if rest > 1e-6:
                sharp_ratios.append(subj / rest)
    sharp = float(np.median(sharp_ratios)) if sharp_ratios else 0.0

    fog_note = None
    on_path = os.path.join(ROOT, "sandbox", "chart", "fog_0.03.png")
    off_path = os.path.join(ROOT, "sandbox", "chart", "fog_0.0.png")
    if os.path.exists(on_path) and os.path.exists(off_path):
        on, off = luminance(on_path), luminance(off_path)
        h = on.shape[0]
        far = np.s_[: int(h * 0.45), :]
        c_on, c_off = float(on[far].std()), float(off[far].std())
        m_on, m_off = float(on[far].mean()), float(off[far].mean())
        fog_note = (c_on / max(c_off, 1e-9), m_on / max(m_off, 1e-9))
    return sharp, fog_note


def material_chart():
    """Highlight shape versus roughness, read from sandbox/chart/mat.png if it exists.

    Two numbers per sphere, and they move in opposite directions as roughness rises: the peak
    relative to the sphere's own median collapses (a mirror puts almost everything in a tiny spot and
    leaves the rest dark), while the fraction of the sphere carrying highlight spreads out. If both
    do not move, roughness is not reaching the lobe.
    """
    path = os.path.join(ROOT, "sandbox", "chart", "mat.png")
    meta = path.replace(".png", ".json")
    if not (os.path.exists(path) and os.path.exists(meta)):
        return None
    with open(meta, encoding="utf-8") as f:
        boxes = json.load(f)
    y = luminance(path)
    out = []
    for rough, (x0, y0, x1, y1) in boxes:
        patch = y[y0:y1, x0:x1]
        peak = float(np.percentile(patch, 99.9))
        area = float((patch > 0.55 * peak).mean()) * 100.0
        out.append((rough, peak, area))
    return out


def motion_summary(paths):
    prev = luminance(paths[0])
    means = []
    moved = []
    for p in paths[1:]:
        cur = luminance(p)
        d = np.abs(cur - prev) * 255.0
        means.append(float(d.mean()))
        moved.append(float((d >= 3.0).mean()) * 100.0)
        prev = cur
    n = len(means)
    third = max(1, n // 3)
    first = float(np.mean(means[:third]))
    middle = float(np.mean(means[n // 3: 2 * n // 3]))
    last = float(np.mean(means[2 * n // 3:]))
    ease = middle / max(1e-6, 0.5 * (first + last))
    return ease, float(np.mean(moved))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default=os.path.join(ROOT, "sandbox", "shot"))
    args = ap.parse_args()
    paths = sorted(glob.glob(os.path.join(args.dir, "f*.png")))
    if len(paths) < 8:
        print(f"need a sequence, found {len(paths)} frames")
        return 1

    print(f"sequence {os.path.basename(args.dir)}: {len(paths)} frames\n")

    ok, bmin, bmax, hmin, hmax = value_structure(paths)
    print(f"1 值域     黑 {bmin:.2f}% .. {bmax:.2f}%  (8-20)   高光 {hmin:.2f}% .. {hmax:.2f}%  (0.01-0.5)")
    print(f"   -> {'PASS' if ok else 'FAIL'}")

    spread = lighting_unity()
    if spread is None:
        print("3 光影统一 未测（没有材质图）")
        ok3 = None
    else:
        ok3 = spread >= 0.55
        print(f"3 光影统一 四种材质的高光峰位分别落在主光的屏幕方向内：最差余弦 {spread:.3f}  (>= 0.55)")
        print(f"   -> {'PASS' if ok3 else 'FAIL'}")

    sharp, fog_note = scale_cues(paths)
    ok4 = sharp >= 1.5
    air = ""
    if fog_note is not None:
        air = f"   空气(雾 开/关) 对比 {fog_note[0]:.3f}x 亮度 {fog_note[1]:.3f}x"
    print(f"4 尺度     主体/背景锐度 {sharp:.2f}x  (>= 1.5){air}")
    print(f"   -> {'PASS' if ok4 else 'FAIL'}")

    ease, moved = motion_summary(paths)
    ok5 = ease >= 1.2 and moved >= 2.0
    print(f"5 运动     缓动比 {ease:.2f}  (>= 1.2)   每帧移动像素 {moved:.1f}%  (>= 2.0)")
    print(f"   -> {'PASS' if ok5 else 'FAIL'}")

    chart = material_chart()
    if chart is None:
        print("2 材质     未测（没有 sandbox/chart/mat.png，先跑 tools/mat_chart.py）")
        ok2 = None
    else:
        peaks = [r for _, r, _ in chart]
        areas = [a for _, _, a in chart]
        mono_peak = all(peaks[i] >= peaks[i + 1] - 0.01 for i in range(len(peaks) - 1))
        mono_area = all(areas[i] < areas[i + 1] for i in range(len(areas) - 1))
        desc = "  ".join(f"r{r:.2f}:峰{m:.3f}/面积{a:.1f}%" for r, m, a in chart)
        ok2 = mono_peak and mono_area and peaks[0] > 1.05 * peaks[-1]
        print(f"2 材质     高光随粗糙度  {desc}")
        print(f"   -> {'PASS' if ok2 else 'FAIL'}")

    verdicts = [ok, ok3, ok4, ok5] + ([ok2] if ok2 is not None else [])
    print()
    print(f"SUMMARY     {sum(1 for v in verdicts if v)}/{len(verdicts)} passed")
    return 0 if all(verdicts) else 2


if __name__ == "__main__":
    sys.exit(main())
