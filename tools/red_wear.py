"""Generate worn red-paint maps for the new mecha.

    python tools/red_wear.py

Writes sandbox/red_wear.png (sRGB base colour), sandbox/red_wear_orm.png
(R unused, G roughness, B metallic) and sandbox/red_wear_normal.png
(tangent-space relief). Noise is FFT-filtered and therefore
periodic; chips and scratches are drawn wrapped over a 3x3 tile and cropped,
so the textures can repeat without hard seams. The mean is deliberately close
to the old flat red so exposure does not have to change.
"""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W = 1024
RNG = np.random.default_rng(20261217)


def noise(sigma):
    white = RNG.normal(size=(W, W))
    fy = np.fft.fftfreq(W)[:, None]
    fx = np.fft.fftfreq(W)[None, :]
    kernel = np.exp(-2.0 * (np.pi * sigma) ** 2 * (fx * fx + fy * fy))
    out = np.fft.ifft2(np.fft.fft2(white) * kernel).real
    out -= out.mean()
    return out / (out.std() + 1e-12)


def tile_mask():
    return Image.new("L", (W * 3, W * 3), 0)


def crop_mask(image, radius=0.0):
    image = image.crop((W, W, W * 2, W * 2))
    if radius > 0:
        image = image.filter(ImageFilter.GaussianBlur(radius))
    return np.asarray(image).astype(np.float64) / 255.0


def wrapped_offsets(draw, x, y, fn):
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            fn(draw, x + dx * W, y + dy * W)


def main():
    # ---- paint chips: clustered scuffs plus scattered spots --------------------
    chips = tile_mask()
    dc = ImageDraw.Draw(chips)
    clusters = [(RNG.uniform(0, W), RNG.uniform(0, W), RNG.integers(5, 14)) for _ in range(15)]

    def chip(x, y, rx, ry):
        def one(d, cx, cy):
            d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=255)

        wrapped_offsets(dc, x, y, one)

    for gx, gy, count in clusters:
        for _ in range(count):
            cx = (gx + RNG.normal(0, 0.055 * W)) % W
            cy = (gy + RNG.normal(0, 0.055 * W)) % W
            rx = RNG.uniform(1.2, 6.5)
            chip(cx, cy, rx, rx * RNG.uniform(0.25, 0.9))
    for _ in range(100):
        rx = RNG.uniform(0.8, 3.8)
        chip(RNG.uniform(0, W), RNG.uniform(0, W), rx, rx * RNG.uniform(0.3, 1.0))
    for _ in range(50):
        x, y = RNG.uniform(0, W), RNG.uniform(0, W)
        angle = RNG.uniform(0, math.pi)
        length = RNG.uniform(5, 18)
        width = int(RNG.integers(3, 8))
        x2 = x + length * math.cos(angle)
        y2 = y + length * math.sin(angle)

        def scuff(d, cx, cy):
            d.line([cx, cy, x2 + (cx - x), y2 + (cy - y)], fill=255, width=width)

        wrapped_offsets(dc, x, y, scuff)

    # ---- scratches and gouges ---------------------------------------------------
    scratches = tile_mask()
    ds = ImageDraw.Draw(scratches)
    for i in range(150):
        x, y = RNG.uniform(0, W), RNG.uniform(0, W)
        angle = RNG.uniform(0, np.pi)
        length = RNG.uniform(10, 150) * (0.35 if i < 60 else 1.0)
        width = int(RNG.choice([1, 1, 2, 2, 3]))
        x2 = x + length * np.cos(angle)
        y2 = y + length * np.sin(angle)
        fill = int(RNG.uniform(120, 255))

        def line(d, cx, cy):
            d.line([cx, cy, x2 + (cx - x), y2 + (cy - y)], fill=fill, width=width)

        wrapped_offsets(ds, x, y, line)

    specks = tile_mask()
    dp = ImageDraw.Draw(specks)
    for _ in range(300):
        x, y = RNG.uniform(0, W), RNG.uniform(0, W)
        r = RNG.uniform(0.4, 1.6)

        def dot(d, cx, cy):
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=255)

        wrapped_offsets(dp, x, y, dot)

    chip = crop_mask(chips, 0.6)
    chip_edge = np.clip(crop_mask(chips, 2.6) * 1.3 - chip, 0.0, 1.0)
    scratch = crop_mask(scratches, 0.7)
    speck = crop_mask(specks, 0.3)

    # ---- base colour: red paint, grime, chips, scratches -----------------------
    large = noise(95.0)
    mid = noise(24.0)
    fine = noise(1.7)
    grain = noise(0.75)

    base_red = np.array([0.44, 0.115, 0.080])
    bright = 1.0 + 0.095 * large + 0.045 * mid + 0.018 * fine + 0.012 * grain
    colour = np.clip(base_red[None, None, :] * bright[..., None], 0.0, 1.0)

    grime_noise = noise(70.0) * 0.7 + noise(18.0) * 0.3
    grime = np.clip((grime_noise - 0.90) / 0.70, 0.0, 1.0)
    colour *= 1.0 - 0.46 * grime[..., None]
    colour += np.array([0.030, 0.018, 0.009])[None, None, :] * grime[..., None]
    colour *= 1.0 - 0.35 * speck[..., None]

    metal = np.array([0.32, 0.33, 0.35])[None, None, :] + 0.04 * fine[..., None]
    chip_alpha = np.clip(chip * 1.25, 0.0, 1.0)
    colour = colour * (1.0 - chip_alpha[..., None]) + metal * chip_alpha[..., None]
    colour *= 1.0 - 0.26 * chip_edge[..., None]

    scratch_alpha = np.clip(scratch * 0.72, 0.0, 1.0)
    scratch_colour = np.array([0.58, 0.48, 0.43])[None, None, :]
    colour = colour * (1.0 - scratch_alpha[..., None] * 0.72) + scratch_colour * (
        scratch_alpha[..., None] * 0.72
    )
    dust = np.clip((noise(0.9) - 1.1) / 2.2, 0.0, 1.0)
    colour += 0.018 * dust[..., None]
    colour = np.clip(colour, 0.0, 1.0)

    # ---- ORM: roughness in G, metallic in B -------------------------------------
    roughness = 0.56 + 0.05 * large + 0.03 * mid + 0.02 * fine
    roughness += 0.18 * grime + 0.05 * speck
    roughness = roughness * (1.0 - chip_alpha) + 0.43 * chip_alpha
    roughness = roughness * (1.0 - scratch_alpha) + 0.32 * scratch_alpha
    roughness += 0.05 * chip_edge
    roughness = np.clip(roughness, 0.20, 0.90)

    metallic = 0.16 + 0.035 * large + 0.025 * mid - 0.08 * grime
    metallic = metallic * (1.0 - chip_alpha) + 0.56 * chip_alpha
    metallic = metallic * (1.0 - scratch_alpha) + 0.58 * scratch_alpha
    metallic = np.clip(metallic, 0.0, 0.92)

    out_dir = os.path.join(ROOT, "sandbox")
    os.makedirs(out_dir, exist_ok=True)
    Image.fromarray(np.uint8(colour * 255.0 + 0.5), "RGB").save(
        os.path.join(out_dir, "red_wear.png")
    )
    orm = np.stack(
        [
            np.ones_like(roughness),   # R unused by the renderer
            roughness,
            metallic,
        ],
        axis=-1,
    )
    Image.fromarray(np.uint8(np.clip(orm, 0.0, 1.0) * 255.0 + 0.5), "RGB").save(
        os.path.join(out_dir, "red_wear_orm.png")
    )

    # ---- tangent-space normal map from the paint relief ------------------------
    height = 1.0 - 0.55 * chip - 0.35 * scratch - 0.12 * speck
    gx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * 0.5
    gy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * 0.5
    strength = 1.2
    nx = -gx * strength
    ny = -gy * strength
    nz = np.ones_like(height)
    inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz)
    normal = np.stack([nx * inv, ny * inv, nz * inv], axis=-1) * 0.5 + 0.5
    Image.fromarray(np.uint8(np.clip(normal, 0.0, 1.0) * 255.0 + 0.5), "RGB").save(
        os.path.join(out_dir, "red_wear_normal.png")
    )
    print("wrote sandbox/red_wear.png, red_wear_orm.png and red_wear_normal.png")


if __name__ == "__main__":
    main()
