"""Build a 2x2 validation sheet: front, gun side, back, hero.

Usage (repo root):
    python tools/make_mech_turnaround.py

Reads sandbox/mechR-pose.png, mechR-side.png, mechR-back.png and
mechR-desert.png; writes sandbox/mechR-turnaround.png.
"""
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SANDBOX = os.path.join(ROOT, "sandbox")
OUT = os.path.join(SANDBOX, "mechR-turnaround.png")

PANELS = [
    ("FRONT - pose", "mechR-pose.png"),
    ("GUN SIDE", "mechR-side.png"),
    ("BACK", "mechR-back.png"),
    ("HERO", "mechR-desert.png"),
]
CELL_W, CELL_H = 760, 900
LABEL_H = 42
PAD = 16

font_path = "C:/Windows/Fonts/segoeui.ttf"
font = ImageFont.truetype(font_path, 24) if os.path.exists(font_path) else ImageFont.load_default()

cols, rows = 2, 2
W = cols * CELL_W + (cols + 1) * PAD
H = rows * (CELL_H + LABEL_H) + (rows + 1) * PAD
sheet = Image.new("RGB", (W, H), (20, 20, 20))
draw = ImageDraw.Draw(sheet)

for idx, (label, filename) in enumerate(PANELS):
    row, col = divmod(idx, cols)
    x = PAD + col * (CELL_W + PAD)
    y = PAD + row * (CELL_H + LABEL_H + PAD)
    draw.text((x + 6, y + 6), label, fill=(235, 235, 235), font=font)
    try:
        im = Image.open(os.path.join(SANDBOX, filename)).convert("RGB")
    except FileNotFoundError:
        draw.rectangle([x, y + LABEL_H, x + CELL_W, y + LABEL_H + CELL_H], outline=(90, 90, 90))
        draw.text((x + 24, y + LABEL_H + 24), "missing", fill=(200, 80, 80), font=font)
        continue
    im.thumbnail((CELL_W, CELL_H), Image.Resampling.LANCZOS)
    px = x + (CELL_W - im.width) // 2
    py = y + LABEL_H + (CELL_H - im.height) // 2
    sheet.paste(im, (px, py))

sheet.save(OUT)
print(f"wrote {OUT}")
