"""Generate the Man language icon set from the chosen Lycoris (彼岸花) seed.

Source: assets/brand/seed-sprout/seed-lycoris-icon.svg (transparent master, 1024px)
White master: assets/brand/seed-sprout/seed-lycoris-1024.png

Outputs (this folder):
  man-icon-1024/512/256/128/64/48/32/24/16.png  transparent app icon
  man-icon.ico                                   multi-size Windows ICO (16..256)
  man-icon-white-1024/512.png                    white-background master
  preview.png                                    size preview on soft neutral background

Run from repo root:
  python assets/brand/man-icon/make_icon.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
SRC = HERE.parent / "seed-sprout"
TRANSPARENT = SRC / "seed-lycoris-icon-1024.png"
WHITE = SRC / "seed-lycoris-1024.png"

SIZES = [1024, 512, 256, 128, 64, 48, 32, 24, 16]
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]


def main() -> None:
    raw = Image.open(TRANSPARENT).convert("RGBA")
    # Tight square crop + padding so the seed reads well at 16–32px.
    bbox = raw.getbbox()
    left, top, right, bottom = bbox
    side = max(right - left, bottom - top)
    pad = int(side * 0.08)
    side += pad * 2
    cx, cy = (left + right) // 2, (top + bottom) // 2
    square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    square.paste(raw, (side // 2 - cx, side // 2 - cy))
    base = square.resize((1024, 1024), Image.LANCZOS)

    for s in SIZES:
        base.resize((s, s), Image.LANCZOS).save(HERE / f"man-icon-{s}.png")
    base.save(HERE / "man-icon.ico", format="ICO", sizes=ICO_SIZES)

    white = Image.open(WHITE).convert("RGB")
    for s in (1024, 512):
        white.resize((s, s), Image.LANCZOS).save(HERE / f"man-icon-white-{s}.png")

    # Preview sheet: shows app icon at common sizes on a soft neutral panel
    panel = Image.new("RGB", (1200, 520), "#F5F2F7")
    draw = ImageDraw.Draw(panel)
    try:
        font = ImageFont.truetype(r"C:\Windows\Fonts\segoeui.ttf", 22)
        small = ImageFont.truetype(r"C:\Windows\Fonts\segoeui.ttf", 16)
    except OSError:
        font = ImageFont.load_default()
        small = font
    draw.text((48, 28), "Man language icon — Lycoris seed", fill="#2A1B2A", font=font)
    draw.text((48, 62), "transparent master 1024; ICO 16–256", fill="#7A6A7E", font=small)

    shown = [256, 128, 64, 48, 32, 16]
    x = 56
    baseline = 410
    for s in shown:
        icon = base.resize((s, s), Image.LANCZOS)
        panel.paste(icon, (x, baseline - s), icon)
        draw.text((x, 438), f"{s}px", fill="#6A5A6E", font=small)
        x += s + 44

    # white master thumbnail
    thumb = white.resize((256, 256), Image.LANCZOS)
    panel.paste(thumb, (888, 150))
    draw.rectangle((888, 150, 1143, 405), outline="#D9D0DF", width=1)
    draw.text((888, 438), "white master 1024", fill="#6A5A6E", font=small)

    panel.save(HERE / "preview.png")
    print("generated:", ", ".join(sorted(p.name for p in HERE.glob("man-icon*"))))


if __name__ == "__main__":
    main()
