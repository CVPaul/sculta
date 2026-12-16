"""Paint a panel-line sheet: the map that stops armour from being a flat colour.

    python tools/panels.py [size] [out.png]

Why this is not a "texture pack": a mecha's plates read as plates because of the *seams*
between them and the grime that collects in the corners. A single flat albedo has neither, so
every panel is the same value, the silhouette is the only thing identifying a shape, and the
result looks like painted cardboard however good the lighting is.

The sheet is near-white by design. It is multiplied into the material's base colour, so the
material still decides what colour the armour is and this only decides what shape the plates
have and where the dirt is.
"""
import os
import random
import sys

from PIL import Image, ImageDraw, ImageFilter

SIZE = int(sys.argv[1]) if len(sys.argv) > 1 else 1024
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "sandbox", "panel.png")


def panel_grid(draw, size, rng, cell=256):
    """Seams on a jittered grid, so it tiles without looking like graph paper."""
    for y in range(0, size, cell):
        for x in range(0, size, cell):
            # Each cell holds one or two plates, offset and inset, which is what makes a hull
            # read as assembled rather than drawn.
            inset = rng.randint(4, 14)
            draw.rectangle([x + inset, y + inset, x + cell - inset, y + cell - inset],
                           outline=(118, 118, 118), width=5)
            if rng.random() < 0.34:
                mx = x + cell // 2 + rng.randint(-14, 14)
                draw.line([mx, y + inset, mx, y + cell - inset], fill=(132, 132, 132), width=4)
            if rng.random() < 0.40:
                my = y + cell // 2 + rng.randint(-12, 12)
                draw.line([x + inset, my, x + cell - inset, my], fill=(132, 132, 132), width=4)


def rivets(draw, size, rng, cell=256):
    for y in range(0, size, cell):
        for x in range(0, size, cell):
            if rng.random() < 0.55:
                continue
            for k in range(rng.randint(2, 4)):
                px = x + rng.randint(10, cell - 10)
                py = y + rng.randint(10, cell - 10)
                draw.ellipse([px - 2, py - 2, px + 2, py + 2], fill=(196, 196, 196))


def grime(img, size, rng):
    """Dirt is a low-frequency darkening: high frequency reads as noise, not as dirt."""
    dark = Image.new("L", (size // 8, size // 8), 0)
    d = ImageDraw.Draw(dark)
    for _ in range(220):
        x, y = rng.randrange(size // 8), rng.randrange(size // 8)
        r = rng.randint(3, 14)
        d.ellipse([x - r, y - r, x + r, y + r], fill=rng.randint(40, 130))
    dark = dark.filter(ImageFilter.GaussianBlur(6)).resize((size, size), Image.BICUBIC)
    return Image.composite(Image.new("RGB", (size, size), (90, 88, 84)), img, dark)


def main():
    rng = random.Random(20261216)
    img = Image.new("RGB", (SIZE, SIZE), (238, 238, 238))
    draw = ImageDraw.Draw(img)
    panel_grid(draw, SIZE, rng)
    rivets(draw, SIZE, rng)
    img = grime(img, SIZE, rng)
    # A touch of blur so the seams are not aliased staircases at grazing angles.
    img = img.filter(ImageFilter.GaussianBlur(0.6))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    img.save(OUT)
    print(f"wrote {OUT} at {SIZE}x{SIZE}")


if __name__ == "__main__":
    main()
