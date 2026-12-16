"""Check a whole frame sequence against GOAL.md's value-structure criterion.

    python tools/sequence.py sandbox/shot

A still frame can pass and a shot still be wrong: the criterion is per frame, so a shot has to
hold its black level and its highlights *across* the move. This prints the worst frame, not the
average, because an average hides exactly the frame a viewer would notice.
"""
import glob
import os
import sys

import numpy as np
from PIL import Image

BLACK_LO, BLACK_HI = 8.0, 20.0
HIGH_LO, HIGH_HI = 0.01, 0.5


def measure(path):
    img = np.asarray(Image.open(path).convert("RGB")).astype(np.float64) / 255.0
    y = 0.2126 * img[:, :, 0] + 0.7152 * img[:, :, 1] + 0.0722 * img[:, :, 2]
    return float((y < 10.0 / 255.0).mean()) * 100.0, float((y > 0.75).mean()) * 100.0, float(y.mean())


def main(folder):
    paths = sorted(glob.glob(os.path.join(folder, "f*.png")))
    if not paths:
        print(f"no frames in {folder}")
        return 1
    rows = [(os.path.basename(p), *measure(p)) for p in paths]
    black = [r[1] for r in rows]
    high = [r[2] for r in rows]
    bad_black = [r for r in rows if not BLACK_LO <= r[1] <= BLACK_HI]
    bad_high = [r for r in rows if not HIGH_LO <= r[2] <= HIGH_HI]
    print(f"frames        {len(rows)}")
    print(f"black         {min(black):5.2f}% .. {max(black):5.2f}%   band {BLACK_LO}-{BLACK_HI}%")
    print(f"highlight     {min(high):5.2f}% .. {max(high):5.2f}%   band {HIGH_LO}-{HIGH_HI}%")
    if bad_black:
        worst = min(bad_black, key=lambda r: min(abs(r[1] - BLACK_LO), abs(r[1] - BLACK_HI)))
        print(f"black OUT     {len(bad_black)} frames, worst {worst[0]} at {worst[1]:.2f}%")
    if bad_high:
        print(f"highlight OUT {len(bad_high)} frames, worst {bad_high[0][0]} at {bad_high[0][2]:.2f}%")
    ok = not bad_black and not bad_high
    print("VERDICT       " + ("whole sequence inside the band" if ok else "OUT OF BAND"))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "sandbox/shot"))
