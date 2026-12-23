#!/usr/bin/env python3
"""Spider-lily (Lycoris radiata / 彼岸花) revisions of concept B — text-free Man icon.

User feedback (2026-12-23): "b也行。但你这也不是彼岸花呀" — B (bud) is an acceptable
direction, but the previous 3-petal bud + 3 short stamens did not look like a spider lily.

Spider-lily traits used here:
  - 6 narrow tepals radiating from one point, with strongly recurved / wavy tips;
  - 6 very long, arching stamens with small anthers, extending beyond the tepals;
  - leafless scape (花叶不相见), so no leaves are drawn (only a short scape);
  - purple palette matching Pure (D113).

Outputs in ./concepts:
  concept-b2.png  : single spider-lily bloom (full, 6 tepals + 6 long stamens + short scape)
  concept-b3.png  : half-open / first-bloom spider lily (初绽; fewer opening tepals, long stamens)
  concepts-b-sheet.png : comparison with B (old) and Pure reference.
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
BASE = (82, 34, 148)
MID = (128, 72, 208)
TIP = (196, 158, 248)
EDGE = (50, 22, 98)
HILITE = (230, 214, 255)
STAMEN = (78, 38, 138)
ANTHER = (222, 194, 255)
SCAPE = (68, 36, 110)
SCAPE_LIGHT = (104, 64, 160)


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def cubic(p0, p1, p2, p3, t):
    mt = 1 - t
    return (mt ** 3 * p0[0] + 3 * mt * mt * t * p1[0] + 3 * mt * t * t * p2[0] + t ** 3 * p3[0],
            mt ** 3 * p0[1] + 3 * mt * mt * t * p1[1] + 3 * mt * t * t * p2[1] + t ** 3 * p3[1])


def cubic_d(p0, p1, p2, p3, t):
    mt = 1 - t
    return (3 * mt * mt * (p1[0] - p0[0]) + 6 * mt * t * (p2[0] - p1[0]) + 3 * t * t * (p3[0] - p2[0]),
            3 * mt * mt * (p1[1] - p0[1]) + 6 * mt * t * (p2[1] - p1[1]) + 3 * t * t * (p3[1] - p2[1]))


def spider_tepal(base, angle_deg, length, width, recurve=0.42, side=1.0, wave=0.09, n=80):
    """Narrow recurved, wavy-edged tepal; base at (base), pointing mostly up/out.

    angle_deg: 0 = up; positive = right.  Recurve bends the tip outward and down.
    """
    rad = math.radians(angle_deg)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    # outward horizontal sign relative to fan centre; use global x direction of the petal
    outx = side if side != 0 else (1.0 if dx >= 0 else -1.0)
    bx, by = base
    L = length
    # Cubic: go out along direction, then recurve outward/down at the tip.
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.36 + nx * 0.02 * L, by + dy * L * 0.36 + ny * 0.02 * L)
    p2 = (bx + dx * L * 0.72 + outx * 0.18 * L, by + dy * L * 0.72 - 0.02 * L)
    p3 = (bx + dx * L * 0.86 + outx * recurve * L, by + dy * L * 0.86 + 0.22 * L)
    left, right = [], []
    for i in range(n + 1):
        t = i / n
        c = cubic(p0, p1, p2, p3, t)
        d = cubic_d(p0, p1, p2, p3, t)
        tl = math.hypot(*d) or 1.0
        ux, uy = -d[1] / tl, d[0] / tl
        # narrow wavy blade: pointed at both ends, broadish in the middle; wavy edge
        prof = (max(0.0, math.sin(math.pi * t)) ** 0.62) * (0.55 + 0.45 * t)
        w = width * prof * (1.0 + wave * math.sin(7.0 * math.pi * t + 0.7))
        left.append((c[0] + ux * w, c[1] + uy * w))
        right.append((c[0] - ux * w, c[1] - uy * w))
    return left, right


def draw_tepal(img, base, angle, length, width, side=1.0, recurve=0.42, wave=0.09,
               cbase=BASE, cmid=MID, ctip=TIP, edge_w=4.2):
    left, right = spider_tepal(tuple(v * S for v in base), angle, length * S, width * S,
                               recurve, side, wave)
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
        c = mix(cbase, cmid, t / 0.5) if t < 0.5 else mix(cmid, ctip, (t - 0.5) / 0.5)
        gd.line([(0, yy), (W, yy)], fill=c + (255,))
    img.alpha_composite(Image.composite(grad, Image.new("RGBA", (W, H), (0, 0, 0, 0)), mask))
    ed = ImageDraw.Draw(img)
    ed.line(poly + [poly[0]], fill=EDGE + (255,), width=max(2, int(edge_w * S)), joint="curve")
    # light edge on one side
    hl = [(x - 1.8 * S, y + 0.8 * S) for (x, y) in right]
    ed.line(hl, fill=HILITE + (110,), width=max(1, int(1.3 * S)), joint="curve")


def draw_stamen(img, base, angle, length, bend=0.28, width=6.5, anther=14, side=1.0, color=STAMEN):
    """Long arching filament + oval anther; curves outward/up."""
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    bx, by = base[0] * S, base[1] * S
    L = length * S
    outx = side if side != 0 else (1.0 if dx >= 0 else -1.0)
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.42 + nx * 0.03 * L, by + dy * L * 0.42 + ny * 0.03 * L)
    p2 = (bx + dx * L * 0.82 + outx * bend * 0.45 * L, by + dy * L * 0.82)
    p3 = (bx + dx * L * 0.92 + outx * bend * L, by + dy * L * 0.92 - 0.06 * L)
    pts = [cubic(p0, p1, p2, p3, i / 60) for i in range(61)]
    ed = ImageDraw.Draw(img)
    ed.line(pts, fill=color + (255,), width=max(2, int(width * S)), joint="curve")
    tip = pts[-1]
    ang = math.atan2(tip[1] - pts[-3][1], tip[0] - pts[-3][0])
    ax, ay = math.cos(ang), math.sin(ang)
    # oval anther aligned with stamen tip
    r = anther * S
    poly = []
    for i in range(33):
        th = 2 * math.pi * i / 32
        ex = math.cos(th) * r * 1.35
        ey = math.sin(th) * r * 0.65
        poly.append((tip[0] + ex * ax - ey * ay, tip[1] + ex * ay + ey * ax))
    ed.polygon(poly, fill=ANTHER + (255,), outline=EDGE + (255,))
    ed.line(poly + [poly[0]], fill=EDGE + (255,), width=max(1, int(1.6 * S)), joint="curve")


def draw_scape(img, top, bottom, w_top=14, w_bottom=22):
    """Short leafless scape (stem), curved slightly; no leaves (花叶不相见)."""
    ed = ImageDraw.Draw(img)
    pts_l, pts_r = [], []
    n = 40
    for i in range(n + 1):
        t = i / n
        x = top[0] * S + (bottom[0] - top[0]) * S * t + math.sin(math.pi * t) * 8 * S
        y = top[1] * S + (bottom[1] - top[1]) * S * t
        w = (w_top + (w_bottom - w_top) * t) * S
        pts_l.append((x - w, y))
        pts_r.append((x + w, y))
    poly = pts_l + list(reversed(pts_r))
    ed.polygon(poly, fill=SCAPE + (255,), outline=EDGE + (255,))
    hl = [(x - w * 0.35, y) for (x, y), w in zip(pts_l, [w_top + (w_bottom - w_top) * (i / n) for i in range(n + 1)])]
    ed.line(hl, fill=SCAPE_LIGHT + (190,), width=max(2, int(3 * S)), joint="curve")


def flower(open_level=1.0):
    """Draw a spider lily. open_level 1.0 = full 6-tepal bloom; 0.75 = first bloom."""
    img = Image.new("RGBA", (W, H), WHITE)
    cx, cy = 512, 590  # flower centre
    # short scape below
    draw_scape(img, (512, 610), (512, 890), 15, 23)
    # tepals: back layer (3) then front layer (3); 6 radial, narrow, recurved
    specs = [
        # angle, length, width, side, recurve, layer
        (-118, 248, 42, -1, 0.46, 0),
        ( 118, 248, 42,  1, 0.46, 0),
        ( -62, 286, 44, -1, 0.40, 0),
        (  62, 286, 44,  1, 0.40, 0),
        ( -18, 280, 42, -1, 0.30, 1),
        (  18, 280, 42,  1, 0.30, 1),
    ]
    if open_level < 1.0:
        # closed/younger central pair: shorter, more upright, small recurve
        specs = [
            (-112, 236, 40, -1, 0.42, 0),
            ( 112, 236, 40,  1, 0.42, 0),
            ( -55, 270, 42, -1, 0.34, 0),
            (  55, 270, 42,  1, 0.34, 0),
            ( -12, 172, 36, -1, 0.12, 1),
            (  12, 172, 36,  1, 0.12, 1),
        ]
    for ang, ln, wd, side, rec, layer in sorted(specs, key=lambda z: z[5]):
        draw_tepal(img, (cx, cy), ang, ln, wd, side=side, recurve=rec,
                   cbase=(80, 32, 146) if layer == 0 else (94, 44, 164),
                   cmid=(124, 66, 204) if layer == 0 else (134, 80, 214),
                   ctip=(184, 146, 240) if layer == 0 else (200, 166, 250))
    # 6 long stamens, radiating up/out; draw back first
    st = [
        (-96, 390, -1, 0.25), (96, 390, 1, 0.25),
        (-56, 430, -1, 0.22), (56, 430, 1, 0.22),
        (-16, 450, -1, 0.16), (16, 450, 1, 0.16),
    ]
    for ang, ln, side, bend in st:
        draw_stamen(img, (cx + (-8 if side < 0 else 8), cy - 6), ang, ln, bend=bend,
                    width=6.0, anther=13.5, side=side)
    # small central pistil / style
    draw_stamen(img, (cx, cy - 4), 0, 250, bend=0.02, width=5.5, anther=10.5, side=1.0,
                color=(96, 52, 160))
    return img


def finish(img, name):
    out = img.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    out.save(OUT / f"{name}.png", "PNG")
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    b2 = finish(flower(1.0), "concept-b2")
    b3 = finish(flower(0.75), "concept-b3")
    # sheet with old B, B2, B3, Pure ref
    imgs = [("B old (not lily)", OUT / "concept-b.png"),
            ("B2  spider lily", OUT / "concept-b2.png"),
            ("B3  first bloom", OUT / "concept-b3.png"),
            ("Ref  Pure bloom", OUT / "pure-reference.png")]
    sheet = Image.new("RGB", (1280, 760), (245, 243, 249))
    sd = ImageDraw.Draw(sheet)
    f = ImageFont.truetype(str(FONT), 25)
    for i, (label, path) in enumerate(imgs):
        x = 40 + i * 305
        if Path(path).exists():
            im = Image.open(path).convert("RGB").resize((260, 260), Image.Resampling.LANCZOS)
            sheet.paste(im, (x, 90))
        sd.rectangle([x - 1, 89, x + 261, 351], outline=(214, 208, 226), width=1)
        sd.text((x, 372), label, font=f, fill=(50, 38, 66))
    sd.text((40, 440), "Spider-lily revisions of B - white background, no wordmark", fill=(70, 60, 85))
    sd.text((40, 478), "6 narrow recurved/wavy tepals + 6 long stamens with anthers + short leafless scape", fill=(110, 100, 125))
    sd.text((40, 516), "B2 = single bloom | B3 = first bloom / bud-like (shorter young central tepals)", fill=(110, 100, 125))
    sheet.save(OUT / "concepts-b-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    main()

