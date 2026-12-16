"""Rank probe renders by the exposure band GOAL.md asks for.

    python tools/rank.py sandbox/probe
"""
import glob
import os
import sys

from PIL import Image


def stats(path):
    img = Image.open(path).convert("RGB")
    px = list(img.getdata())
    n = len(px)
    black = sum(1 for r, g, b in px if (r * 299 + g * 587 + b * 114) // 1000 < 10) / n
    hi = sum(1 for r, g, b in px if (r * 299 + g * 587 + b * 114) // 1000 > 191) / n
    mean = sum((r * 299 + g * 587 + b * 114) // 1000 for r, g, b in px) / n
    return black * 100, hi * 100, mean


def main():
    d = sys.argv[1] if len(sys.argv) > 1 else "sandbox/probe"
    rows = []
    for p in sorted(glob.glob(os.path.join(d, "*.png"))):
        b, h, m = stats(p)
        ok = 8.0 <= b <= 20.0 and 0.01 <= h <= 0.5
        rows.append((ok, os.path.basename(p), b, h, m))
    print(f"{'':2} {'file':14} {'black%':>7} {'high%':>7} {'mean':>6}")
    for ok, name, b, h, m in rows:
        print(f"{'OK' if ok else '  '} {name:14} {b:7.2f} {h:7.2f} {m:6.1f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
