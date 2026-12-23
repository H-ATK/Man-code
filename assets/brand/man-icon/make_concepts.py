#!/usr/bin/env python3
"""Concept studies for a text-free Man icon tied to the Pure purple spider-lily.

User follow-up (2026-12-23): try replacing the "Man" text with a symbol, related to
the purple spider-lily (Lycoris radiata) used by Pure (D113).

Concepts (white background, purple petals, no "Man" text):
  A  M-Petal   : three petals — two tall outer petals are the peaks, short centre petal
                 is the valley -> reads as M; derived from the spider-lily petal fan.
  B  Bud       : closed spider-lily bud (three petals) + three long stamens/anthers;
                 Pure's full bloom vs Man's bud ("source in bud").
  C  Bloom+M   : full five-petal bloom with a white negative-space M cut into the heart;
                 direct "M inside the Pure flower".
Reference: Pure-style full five-petal bloom (no letter) for comparison.

Outputs in ./concepts: concept-a.png .. concept-c.png, pure-reference.png,
concepts-sheet.png (comparison sheet). PNG only; ICO can be cut from the chosen one.
"""
from __future__ import annotations
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "concepts"
FONT = Path(r"C:\Windows\Fonts\georgiab.ttf")
S = 3
N = 1024
W = H = N * S

WHITE = (255, 255, 255, 255)
INK = (33, 21, 47, 255)
BASE = (88, 38, 154)
MID = (124, 68, 201)
TIP = (190, 150, 245)
EDGE = (54, 25, 104)
HILITE = (226, 208, 255)
STAMEN = (74, 34, 130)
ANTHER = (214, 183, 255)


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def petal_points(base, angle_deg, length, width, bend=0.12, n=64):
    rad = math.radians(angle_deg)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    bx, by = base
    tip = (bx + dx * length, by + dy * length)
    ctrl = (bx + dx * length * 0.52 + nx * bend * length,
            by + dy * length * 0.52 + ny * bend * length)
    left, right = [], []
    for i in range(n + 1):
        t = i / n
        cx = (1 - t) ** 2 * bx + 2 * (1 - t) * t * ctrl[0] + t ** 2 * tip[0]
        cy = (1 - t) ** 2 * by + 2 * (1 - t) * t * ctrl[1] + t ** 2 * tip[1]
        tx = 2 * (1 - t) * (ctrl[0] - bx) + 2 * t * (tip[0] - ctrl[0])
        ty = 2 * (1 - t) * (ctrl[1] - by) + 2 * t * (tip[1] - ctrl[1])
        tl = math.hypot(tx, ty) or 1.0
        ux, uy = -ty / tl, tx / tl
        hw = width * (max(0.0, math.sin(math.pi * t)) ** 0.72) * (0.78 + 0.22 * t)
        left.append((cx + ux * hw, cy + uy * hw))
        right.append((cx - ux * hw, cy - uy * hw))
    return left, right


def petal(img, base, angle, length, width, bend=0.12, edge=True, hi=True,
          cbase=BASE, cmid=MID, ctip=TIP):
    left, right = petal_points(tuple(v * S for v in base), angle, length * S, width * S, bend)
    poly = left + list(reversed(right))
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).polygon(poly, fill=255)
    ys = [p[1] for p in poly]
    y0, y1 = min(ys), max(ys)
    grad = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    denom = max(1, y1 - y0)
    for yy in range(int(y0), int(y1) + 1):
        t = (yy - y0) / denom
        c = mix(cbase, cmid, t / 0.55) if t < 0.55 else mix(cmid, ctip, (t - 0.55) / 0.45)
        gd.line([(0, yy), (W, yy)], fill=c + (255,))
    img.alpha_composite(Image.composite(grad, Image.new("RGBA", (W, H), (0, 0, 0, 0)), mask))
    ed = ImageDraw.Draw(img)
    if edge:
        ed.line(poly + [poly[0]], fill=EDGE + (255,), width=max(2, int(5 * S)), joint="curve")
    if hi:
        hl = [(x - 2.2 * S * 0.6, y + 1.0 * S) for (x, y) in right]
        ed.line(hl, fill=HILITE + (120,), width=max(1, int(1.6 * S)), joint="curve")


def stamen(img, base, angle, length, bend=0.10, width=7, anther=15, anther_color=ANTHER):
    """Thin curved filament with an oval anther at the tip (drawn above petals)."""
    bx, by = base[0] * S, base[1] * S
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    length *= S
    tipx, tipy = bx + dx * length, by + dy * length
    cx = bx + dx * length * 0.55 + nx * bend * length
    cy = by + dy * length * 0.55 + ny * bend * length
    pts = []
    for i in range(41):
        t = i / 40
        x = (1 - t) ** 2 * bx + 2 * (1 - t) * t * cx + t ** 2 * tipx
        y = (1 - t) ** 2 * by + 2 * (1 - t) * t * cy + t ** 2 * tipy
        pts.append((x, y))
    ed = ImageDraw.Draw(img)
    ed.line(pts, fill=STAMEN + (255,), width=max(2, int(width * S)), joint="curve")
    r = anther * S
    ed.ellipse([tipx - r, tipy - r, tipx + r, tipy + r], fill=anther_color + (255,), outline=EDGE + (255,), width=max(1, int(2 * S)))


def new_canvas():
    return Image.new("RGBA", (W, H), WHITE)


def finish(img, name):
    out = img.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    out.save(OUT / f"{name}.png", "PNG")
    return out


def concept_a():
    """M-Petal: two tall outer petals (peaks) + short centre petal (valley) = M."""
    img = new_canvas()
    # base cluster at bottom centre
    petal(img, (512 - 26, 590), -31, 372, 92, 0.07)
    petal(img, (512 + 26, 590), 31, 372, 92, -0.07)
    petal(img, (512, 600), 0, 232, 84, 0.0, cbase=(74, 30, 134), cmid=(106, 54, 176), ctip=(166, 122, 226))
    # small seed/diamond below the M valley
    d = ImageDraw.Draw(img)
    cx, cy, r = 512 * S, 690 * S, 30 * S
    d.polygon([(cx, cy - r * 1.25), (cx + r, cy), (cx, cy + r * 1.25), (cx - r, cy)],
              fill=(88, 38, 154, 255), outline=EDGE + (255,), width=4 * S)
    return finish(img, "concept-a")


def concept_b():
    """Bud: closed spider-lily bud (3 petals) + 3 long stamens; Man as the bud."""
    img = new_canvas()
    # back to front: outer petals, centre petal
    petal(img, (512 - 34, 720), -27, 336, 98, 0.10)
    petal(img, (512 + 34, 720), 27, 336, 98, -0.10)
    petal(img, (512, 725), 0, 396, 112, 0.0)
    # stamens rising above the bud
    stamen(img, (512 - 12, 640), -14, 470, 0.10, 7, 14)
    stamen(img, (512 + 12, 640), 14, 470, -0.10, 7, 14)
    stamen(img, (512, 645), 0, 400, 0.0, 7, 14)
    return finish(img, "concept-b")


def concept_c():
    """Bloom+M: full 4/5-petal bloom; white negative-space M cut into the heart."""
    img = new_canvas()
    # 5-petal spider-lily fan (same language as the Pure reference), no text
    petal(img, (512 - 72, 560), -52, 236, 54, 0.14)
    petal(img, (512 + 72, 560), 52, 236, 54, -0.14)
    petal(img, (512 - 32, 570), -25, 292, 64, 0.10)
    petal(img, (512 + 32, 570), 25, 292, 64, -0.10)
    petal(img, (512, 575), 0, 334, 76, 0.0)
    # negative-space M cut in the lower centre of the bloom (white = background)
    mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(mask)
    font = ImageFont.truetype(str(FONT), 280 * S)
    md.text((512 * S, 545 * S), "M", font=font, fill=255, anchor="ms")
    white = Image.new("RGBA", (W, H), WHITE)
    img.paste(white, (0, 0), mask)
    # thin violet hairline on the cut M to keep it crisp at small sizes
    # (mask edge highlight not needed on white background)
    return finish(img, "concept-c")


def reference():
    """Pure-style full five-petal bloom, no text (reference for relation)."""
    img = new_canvas()
    petal(img, (512 - 68, 570), -52, 232, 48, 0.14)
    petal(img, (512 + 68, 570), 52, 232, 48, -0.14)
    petal(img, (512 - 30, 580), -25, 286, 58, 0.10)
    petal(img, (512 + 30, 580), 25, 286, 58, -0.10)
    petal(img, (512, 585), 0, 330, 68, 0.0)
    return finish(img, "pure-reference")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    ims = [("A  M-Petal", concept_a()), ("B  Bud", concept_b()), ("C  Bloom+M", concept_c()), ("Ref  Pure bloom", reference())]
    sheet = Image.new("RGB", (1280, 760), (245, 243, 249))
    sd = ImageDraw.Draw(sheet)
    f = ImageFont.truetype(str(FONT), 26)
    for i, (label, im) in enumerate(ims):
        x = 40 + i * 305
        tile = im.resize((260, 260), Image.Resampling.LANCZOS)
        sheet.paste(tile, (x, 90))
        sd.rectangle([x - 1, 89, x + 261, 351], outline=(214, 208, 226), width=1)
        sd.text((x, 372), label, font=f, fill=(50, 38, 66))
    sd.text((40, 440), "Man icon concepts - white background, purple spider-lily; no wordmark", fill=(70, 60, 85))
    sd.text((40, 478), "A: 3 petals form M | B: lily bud + stamens (Pure = full bloom) | C: full bloom, white M negative", fill=(110, 100, 125))
    sd.text((40, 540), "Petals only above the base in A/B; no petals below any symbol.", fill=(110, 100, 125))
    sheet.save(OUT / "concepts-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    main()

