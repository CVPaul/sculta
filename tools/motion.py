"""Measure how the frame changes over a shot, frame by frame.

    python tools/motion.py [--dir sandbox/shot]

Two things this can prove without anyone's opinion:

1. Easing. A smoothstep move has near-zero change at both ends and a broad maximum in the
   middle. A linear move has a flat line. If the curve looks like a line, the ease is not in
   the render no matter what the script says.
2. Motion blur. A blurred frame differs from its neighbour more evenly across the image; a
   sharp one concentrates the change at silhouette edges. The ratio of "changed pixels" to
   "total change" separates them, and it has to move together with camera speed.

The number that matters is the shape, not the magnitude: absolute differences depend on
exposure and on how much detail is in frame.
"""
import argparse
import glob
import os
import sys

from PIL import Image, ImageChops, ImageStat

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default=os.path.join(ROOT, "sandbox", "shot"))
    args = ap.parse_args()

    paths = sorted(glob.glob(os.path.join(args.dir, "f*.png")))
    if len(paths) < 2:
        print(f"need at least two frames, found {len(paths)}")
        return 1

    prev = Image.open(paths[0]).convert("L")
    rows = []
    for p in paths[1:]:
        cur = Image.open(p).convert("L")
        diff = ImageChops.difference(prev, cur)
        st = ImageStat.Stat(diff)
        mean = st.mean[0]
        hist = diff.histogram()
        moved = sum(hist[3:])  # pixels that changed by 3 levels or more
        total = diff.width * diff.height
        rows.append((os.path.basename(p), mean, moved / total))
        prev = cur

    means = [r[1] for r in rows]
    peak = max(means) or 1.0
    third = len(rows) // 3
    head = sum(means[:third]) / max(1, third)
    mid = sum(means[third:2 * third]) / max(1, third)
    tail = sum(means[2 * third:]) / max(1, len(rows) - 2 * third)
    print(f"frames compared {len(rows)}")
    print(f"change per frame  mean {min(means):.3f} .. {max(means):.3f}  of 255")
    print(f"first third {head:.3f}  middle {mid:.3f}  last third {tail:.3f}")
    print(f"ease ratio middle/ends {mid / max(1e-6, (head + tail) / 2):.2f}  (a linear move is 1.0)")

    # Where the change happens: a blurred frame spreads it, a sharp one puts it on edges.
    spread = sum(r[2] for r in rows) / len(rows)
    print(f"pixels moving (>=3 levels) {spread * 100:.1f}% of frame")

    sample = [i for i in range(0, len(rows), max(1, len(rows) // 12))]
    print("  ".join(f"{rows[i][1] / peak:.2f}" for i in sample))
    return 0


if __name__ == "__main__":
    sys.exit(main())
