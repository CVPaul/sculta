"""Assemble the four verified shots into a first-cut review GIF.

    python tools/first_cut.py

The source frames are the 24 fps masters under sandbox/shot*/ and are gitignored.
Every second frame is kept, matching the 12 fps preview convention used by
tools/encode.py. Shot A is 4:5, so it is pillarboxed into the 2.39:1 review frame
rather than cropped. The cut is A -> B -> C -> D with hard cuts only; no
crossfades, and no source frames are modified.
"""
import os
import sys

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SEGMENTS = [
    ("shot", 288),
    ("shotB", 204),
    ("shotC", 132),
    ("shotD", 67),
]
WIDTH, HEIGHT = 424, 178
STEP = 2
DURATION_MS = 80


def source(shot, index):
    path = os.path.join(ROOT, "sandbox", shot, f"f{index:04d}.png")
    if not os.path.isfile(path):
        raise SystemExit(f"missing source frame: {path}")
    return path


def review_frame(shot, index):
    image = Image.open(source(shot, index)).convert("RGB")
    if shot == "shot":
        # A is the only 4:5 shot: fit by height and centre it, keeping the full frame.
        height = HEIGHT
        width = round(image.width * height / image.height)
        scaled = image.resize((width, height), Image.LANCZOS)
        canvas = Image.new("RGB", (WIDTH, HEIGHT), (0, 0, 0))
        canvas.paste(scaled, ((WIDTH - width) // 2, 0))
        return canvas
    return image.resize((WIDTH, HEIGHT), Image.LANCZOS)


def main():
    for shot, frames in SEGMENTS:
        found = sum(
            1 for name in os.listdir(os.path.join(ROOT, "sandbox", shot))
            if name.startswith("f") and name.endswith(".png")
        )
        if found < frames:
            raise SystemExit(f"{shot}: expected {frames} source frames, found {found}")

    samples = []
    for shot, frames in SEGMENTS:
        samples.extend(review_frame(shot, i) for i in range(STEP - 1, frames, STEP))
    if len(samples) != sum(frames for _, frames in SEGMENTS) // STEP:
        raise SystemExit("unexpected sample count")

    # One shared palette across all four shots, so the hard cuts do not shift the
    # background colour like per-shot palettes would.
    swatches = Image.new("RGB", (WIDTH * len(SEGMENTS), HEIGHT))
    for i, (shot, frames) in enumerate(SEGMENTS):
        swatches.paste(review_frame(shot, frames // 2), (i * WIDTH, 0))
    palette = swatches.quantize(colors=192, method=Image.MEDIANCUT)
    frames = [sample.quantize(palette=palette, dither=Image.FLOYDSTEINBERG) for sample in samples]

    out_dir = os.path.join(ROOT, "sandbox", "film")
    os.makedirs(out_dir, exist_ok=True)
    out = os.path.join(out_dir, "first-cut.gif")
    frames[0].save(
        out,
        save_all=True,
        append_images=frames[1:],
        duration=DURATION_MS,
        loop=0,
        optimize=True,
    )
    total_ms = len(frames) * DURATION_MS
    print(f"wrote {out}")
    print(f"frames {len(frames)}  {WIDTH}x{HEIGHT}  {total_ms / 1000:.2f}s  {os.path.getsize(out) / 1e6:.2f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
