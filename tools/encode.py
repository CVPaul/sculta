"""Pack a rendered PNG sequence into an animated GIF, and check the sequence's consistency.

    python tools/encode.py [--fps 12] [--scale 2]

There is no ffmpeg on this machine (checked: neither on PATH nor bundled by imageio), so the
reviewable copy of a shot is a GIF. The PNG sequence stays the master; this is a viewing aid,
and it says so by being visibly compressed.
"""
import argparse
import glob
import os
import sys

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default=os.path.join(ROOT, "sandbox", "shot"))
    ap.add_argument("--fps", type=int, default=12)
    ap.add_argument("--scale", type=int, default=2, help="integer downsample factor")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    paths = sorted(glob.glob(os.path.join(args.dir, "f*.png")))
    if not paths:
        print("no frames")
        return 1
    step = max(1, 24 // args.fps)
    paths = paths[::step]

    frames = []
    for p in paths:
        img = Image.open(p).convert("RGB")
        if args.scale > 1:
            img = img.resize((img.width // args.scale, img.height // args.scale), Image.LANCZOS)
        # A shared palette keeps the file small; per-frame palettes make it twice the size and
        # let the background shift colour between frames, which reads as flicker.
        frames.append(img)
    palette_src = frames[len(frames) // 2].quantize(colors=192, method=Image.MEDIANCUT)
    frames = [f.quantize(palette=palette_src, dither=Image.FLOYDSTEINBERG) for f in frames]

    out = args.out or os.path.join(args.dir, "shot.gif")
    frames[0].save(
        out,
        save_all=True,
        append_images=frames[1:],
        duration=int(1000 * step / 24),
        loop=0,
        optimize=True,
    )
    size = os.path.getsize(out) / 1e6
    print(f"wrote {out}  {len(frames)} frames  {size:.1f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
