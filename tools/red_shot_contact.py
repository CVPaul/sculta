"""Make a review contact sheet for the red-mech desert shot."""
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHOT = os.path.join(ROOT, "sandbox", "film", "red-shot")
OUT = os.path.join(ROOT, "sandbox", "film", "red-shot-contact.png")

PICKS = [("f0000.png", "0.0 s  WIDE"), ("f0036.png", "1.5 s  PUSH"), ("f0071.png", "3.0 s  END")]
W, H = 848, 356


def main():
    canvas = Image.new("RGB", (W, (H + 46) * len(PICKS)), (18, 18, 18))
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.truetype(r"C:\Windows\Fonts\segoeui.ttf", 26)
    for i, (name, label) in enumerate(PICKS):
        img = Image.open(os.path.join(SHOT, name)).convert("RGB")
        y = i * (H + 46)
        draw.text((18, y + 8), label, fill=(235, 235, 235), font=font)
        canvas.paste(img, (0, y + 46))
    canvas.save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
