#!/usr/bin/env python3
"""Generate the Man brand icon (white background, purple spider-lily petals above "Man").

Design (user request 2026-12-23):
  - white background;
  - central wordmark "Man";
  - petals ONLY above the text (no petals beside/below the wordmark).

Outputs (in this directory):
  man-icon-1024.png, 512, 256, 128, 64, 48, 32, 16; man-icon.ico (16..256);
  preview.png (presentation sheet); optionally man-icon.svg (paths approximated;
  PNG/ICO are canonical).

Deps: Pillow.  Run from the repo root (or anywhere; paths are script-relative).
"""
from __future__ import annotations
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
FONT = Path(r"C:\Windows\Fonts\georgiab.ttf")  # Georgia Bold (fallback below)
FALLBACK_FONTS = [r"C:\Windows\Fonts\cambriab.ttf", r"C:\Windows\Fonts\arialbd.ttf"]

# ---------- palette ----------
WHITE = (255, 255, 255, 255)
INK = (33, 21, 47, 255)            # deep ink-purple for "Man"
PETAL_BASE = (88, 38, 154)        # deep violet at petal base
PETAL_MID = (124, 68, 201)
PETAL_TIP = (190, 150, 245)       # light violet at petal tip
PETAL_EDGE = (54, 25, 104)
PETAL_HILITE = (226, 208, 255)

S = 3  # supersampling factor
N = 1024
W = H = N * S


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def petal_points(base, angle_deg, length, width, bend=0.12, n=64):
    """Return left/right outlines of one curved petal (upward fan).

    angle_deg: 0 = straight up; positive = leans right.
    """
    rad = math.radians(angle_deg)
    dx, dy = math.sin(rad), -math.cos(rad)          # along petal
    nx, ny = math.cos(rad), math.sin(rad)           # perpendicular
    bx, by = base
    tip = (bx + dx * length, by + dy * length)
    ctrl = (bx + dx * length * 0.52 + nx * bend * length,
            by + dy * length * 0.52 + ny * bend * length)
    left, right = [], []
    for i in range(n + 1):
        t = i / n
        # quadratic Bezier centreline
        cx = (1 - t) ** 2 * bx + 2 * (1 - t) * t * ctrl[0] + t ** 2 * tip[0]
        cy = (1 - t) ** 2 * by + 2 * (1 - t) * t * ctrl[1] + t ** 2 * tip[1]
        # derivative -> normal
        tx = 2 * (1 - t) * (ctrl[0] - bx) + 2 * t * (tip[0] - ctrl[0])
        ty = 2 * (1 - t) * (ctrl[1] - by) + 2 * t * (tip[1] - ctrl[1])
        tl = math.hypot(tx, ty) or 1.0
        ux, uy = -ty / tl, tx / tl
        # width profile: pointed at both ends, fullest around t=0.42
        hw = width * (max(0.0, math.sin(math.pi * t)) ** 0.72) * (0.78 + 0.22 * t)
        left.append((cx + ux * hw, cy + uy * hw))
        right.append((cx - ux * hw, cy - uy * hw))
    return left, right


def draw_petal(draw, mask_draw, base, angle, length, width, bend, z, out_dir=None, outline=True):
    """Draw one petal with vertical gradient + dark edge + soft highlight."""
    left, right = petal_points(tuple(v * S for v in base), angle, length * S, width * S, bend)
    poly = left + list(reversed(right))
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).polygon(poly, fill=255)
    # gradient (base dark -> mid -> tip light) mapped over bbox y
    ys = [p[1] for p in poly]
    y0, y1 = min(ys), max(ys)
    grad = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    denom = max(1, y1 - y0)
    for yy in range(int(y0), int(y1) + 1):
        t = (yy - y0) / denom
        if t < 0.55:
            c = mix(PETAL_BASE, PETAL_MID, t / 0.55)
        else:
            c = mix(PETAL_MID, PETAL_TIP, (t - 0.55) / 0.45)
        gd.line([(0, yy), (W, yy)], fill=c + (255,))
    petal_img = Image.composite(grad, Image.new("RGBA", (W, H), (0, 0, 0, 0)), mask)
    if out_dir is not None:
        out_dir.alpha_composite(petal_img)
    # edge
    if outline:
        ed = ImageDraw.Draw(out_dir)
        ed.line(poly + [poly[0]], fill=PETAL_EDGE + (255,), width=max(2, int(5 * S)), joint="curve")
        # soft highlight along the inner (right) edge for depth
        hl = [(x - 2.2 * S * 0.6, y + 1.0 * S) for (x, y) in right]
        ed.line(hl, fill=PETAL_HILITE + (120,), width=max(1, int(1.6 * S)), joint="curve")


def build():
    # pick font
    fpath = FONT
    if not fpath.exists():
        for f in FALLBACK_FONTS:
            if Path(f).exists():
                fpath = Path(f)
                break
    font_size = 360 * S
    font = ImageFont.truetype(str(fpath), font_size)
    img = Image.new("RGBA", (W, H), WHITE)
    # petals (back to front): outer pair -> inner pair -> centre
    petals = [
        (-52, 232, 48, 0.14, (-68, 520)),
        ( 52, 232, 48, -0.14, ( 68, 520)),
        (-25, 286, 58, 0.10, (-30, 523)),
        ( 25, 286, 58, -0.10, ( 30, 523)),
        (  0, 330, 68, 0.0,  (  0, 520)),
    ]
    for ang, ln, wd, bend, (bx, by) in petals:
        draw_petal(None, None, (512 + bx, by), ang, ln, wd, bend, 0, out_dir=img)
    # wordmark "Man" — ink purple, Georgia Bold
    d = ImageDraw.Draw(img)
    # baseline at y=800 (scaled); centre x=512
    tx = 512 * S
    ty = 802 * S
    d.text((tx, ty), "Man", font=font, fill=INK, anchor="ms", stroke_width=0)
    # downsample
    out = img.resize((N, N), Image.Resampling.LANCZOS)
    out.save(HERE / "man-icon-1024.png", "PNG")
    for sz in (512, 256, 128, 64, 48, 32, 16):
        out.resize((sz, sz), Image.Resampling.LANCZOS).save(HERE / f"man-icon-{sz}.png", "PNG")
    # ICO: multi-resolution
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    out.save(HERE / "man-icon.ico", format="ICO", sizes=[(s, s) for s in ico_sizes])
    # preview sheet: primary + small sizes on a light neutral backdrop
    sheet = Image.new("RGB", (1100, 620), (245, 243, 249))
    sd = ImageDraw.Draw(sheet)
    big = out.resize((440, 440), Image.Resampling.LANCZOS)
    sheet.paste(big, (70, 60), big)
    sd.rectangle([69, 59, 510, 500], outline=(214, 208, 226), width=1)
    x = 590
    for sz in (128, 64, 48, 32, 16):
        im = out.resize((sz, sz), Image.Resampling.LANCZOS)
        sheet.paste(im, (x, 110 - sz // 2 + 10), im)
        sd.text((x, 280), f"{sz}px", fill=(70, 60, 85))
        x += sz + 28
    sd.text((590, 350), "Man icon - white background, petals above wordmark", fill=(70, 60, 85))
    sd.text((590, 382), "petals only above the text; purple spider-lily fan", fill=(110, 100, 125))
    sheet.save(HERE / "preview.png", "PNG")
    print("written", HERE)


if __name__ == "__main__":
    build()

