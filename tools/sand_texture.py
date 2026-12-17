"""Paint a tileable wind-rippled sand detail map for the desert hero still.

    python tools/sand_texture.py

Writes sandbox/sand.png, a 1024x1024 greyscale detail map. The material colours
stay the warm sand tones from tools/desert_scene.py; this map multiplies them
with periodic ripples, broad patches, fine grain and sparse dark/light grit.
The ripples use integer wave numbers and the noise is FFT-filtered, so the map
tiles without a seam.
"""
import os

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W = H = 1024
OUT = os.path.join(ROOT, "sandbox", "sand.png")


def fft_noise(rng, sigma):
    white = rng.normal(size=(H, W))
    fy = np.fft.fftfreq(H)[:, None]
    fx = np.fft.fftfreq(W)[None, :]
    kernel = np.exp(-2.0 * (np.pi * sigma) ** 2 * (fx * fx + fy * fy))
    out = np.fft.ifft2(np.fft.fft2(white) * kernel).real
    out -= out.mean()
    return out / (out.std() + 1e-12)


def main():
    rng = np.random.default_rng(20261218)
    u = (np.arange(W, dtype=np.float64) + 0.5) / W
    v = (np.arange(H, dtype=np.float64) + 0.5) / H
    uu, vv = np.meshgrid(u, v)

    broad = fft_noise(rng, 110.0)
    mid = fft_noise(rng, 30.0)
    fine = fft_noise(rng, 2.2)
    micro = fft_noise(rng, 0.9)
    warp = 1.7 * fft_noise(rng, 70.0) + 0.8 * fft_noise(rng, 20.0)
    phase = 2.0 * np.pi * (8.0 * uu + 13.0 * vv) + warp
    ripple = 0.5 + 0.5 * np.sin(phase + 0.45 * np.sin(phase))
    amount = np.clip(0.55 + 0.30 * broad + 0.18 * mid, 0.18, 1.0)

    value = 0.93 + 0.060 * (ripple - 0.5) * amount
    value += 0.030 * broad + 0.012 * mid + 0.010 * fine
    dark = np.clip((micro - 2.05) / 1.4, 0.0, 1.0)
    light = np.clip((fft_noise(rng, 0.9) - 2.2) / 1.4, 0.0, 1.0)
    value -= 0.09 * dark
    value += 0.045 * light
    value = np.clip(value, 0.0, 1.0)

    image = np.uint8(value * 255.0 + 0.5)
    Image.fromarray(image, "L").convert("RGB").save(OUT)
    print(f"wrote {OUT} {os.path.getsize(OUT) / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
