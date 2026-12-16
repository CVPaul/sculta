"""Measure a render against GOAL.md's first criterion: value structure.

    python tools/exposure.py IMAGE.png

Prints the fraction of pixels darker than 10/255 and the fraction brighter than 0.75. The
acceptance band is 8-20% black and 0.01-0.5% highlight, and the whole point of the metric is
that "it looks cinematic" cannot be argued with a histogram.
"""
import sys

import numpy as np
from PIL import Image


def luma(path):
    img = np.asarray(Image.open(path).convert("RGB")).astype(np.float64) / 255.0
    # Rec.709 luma, the same weighting a viewer's eye and a scope both use.
    return 0.2126 * img[:, :, 0] + 0.7152 * img[:, :, 1] + 0.0722 * img[:, :, 2]


def report(path):
    y = luma(path)
    black = float((y < 10.0 / 255.0).mean()) * 100.0
    high = float((y > 0.75).mean()) * 100.0
    print(f"{path}")
    print(f"  mean luma      {y.mean():.4f}")
    print(f"  black <10/255  {black:6.2f}%   target 8-20%   {'OK' if 8 <= black <= 20 else 'OFF'}")
    print(f"  highlight>.75  {high:6.2f}%   target 0.01-0.5% {'OK' if 0.01 <= high <= 0.5 else 'OFF'}")
    # Where the mass actually sits, in eight buckets: a single number can pass while the
    # picture is a grey mush, so print the shape of the histogram too.
    edges = np.histogram(y, bins=8, range=(0.0, 1.0))[0] / y.size * 100.0
    print("  histogram      " + "  ".join(f"{e:5.1f}" for e in edges))


if __name__ == "__main__":
    for p in sys.argv[1:]:
        report(p)
