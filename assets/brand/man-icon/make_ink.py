#!/usr/bin/env python3
"""Ink-wash purple spider lily — single flower, side view (user reference style).

User reference (OIP-C.webp) and request (2026-12-23):
  - watercolour / ink-wash style; clearly separated petals and flower core;
  - dots (anthers) on the stamens must be clearly visible;
  - SIDE VIEW, not top view; only ONE spider lily; purple; (white background for icon use).

Outputs in ./concepts:
  ink-purple-spiderlily.png (1024) and ink-sheet.png (comparison/close-up)
"""
from __future__ import annotations
import math, random
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
OUT = HERE / "concepts"
S = 2
N = 1024
W = H = N * S
WHITE = (255, 255, 255, 255)

# purple ink-wash palette
INK = (42, 18, 62)
INK_SOFT = (74, 40, 102)
DEEP = (78, 22, 136)
MID = (128, 58, 194)
LIGHT = (188, 140, 236)
PALE = (224, 204, 246)
MAGENTA = (164, 60, 190)
WASH = (150, 94, 212)
SPLAT = (112, 34, 154)
ANTHER_DARK = (64, 12, 104)
ANTHER_CORE = (232, 200, 255)
STEM = (58, 30, 84)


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


def petal_geom(base, angle, length, width, recurve=0.36, side=1, wave=0.16, n=80):
    bx, by = base
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    outx = side if side != 0 else (1 if dx >= 0 else -1)
    L = length
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.30, by + dy * L * 0.30)
    p2 = (bx + dx * L * 0.68 + outx * 0.08 * L, by + dy * L * 0.68)
    p3 = (bx + dx * L * 0.88 + outx * recurve * L, by + dy * L * 0.88 + 0.14 * L)
    left, right, cen, nrm, hws = [], [], [], [], []
    for i in range(n + 1):
        t = i / n
        c = cubic(p0, p1, p2, p3, t)
        d = cubic_d(p0, p1, p2, p3, t)
        tl = math.hypot(*d) or 1.0
        ux, uy = -d[1] / tl, d[0] / tl
        prof = (max(0.0, math.sin(math.pi * t)) ** 0.62) * (0.55 + 0.45 * t)
        w = width * prof * (1.0 + wave * math.sin(9.0 * math.pi * t + 0.5) + wave * 0.45 * math.sin(3.0 * math.pi * t))
        left.append((c[0] + ux * w, c[1] + uy * w))
        right.append((c[0] - ux * w, c[1] - uy * w))
        cen.append(c); nrm.append((ux, uy)); hws.append(w)
    return left + list(reversed(right)), cen, nrm, hws


def wash_blob(layer, cx, cy, rx, ry, color, alpha=70, blur=30, seed=1, n=26, jitter=0.22):
    rnd = random.Random(seed)
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n
        r = 1.0 + rnd.uniform(-jitter, jitter)
        pts.append(((cx + math.cos(a) * rx * r) * S, (cy + math.sin(a) * ry * r) * S))
    tmp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(tmp).polygon(pts, fill=color + (alpha,))
    layer.alpha_composite(tmp.filter(ImageFilter.GaussianBlur(blur * S)))


def splatter(layer, cx, cy, spread, count, color, seed=2, rmin=3, rmax=16):
    rnd = random.Random(seed)
    d = ImageDraw.Draw(layer)
    for _ in range(count):
        a = rnd.random() * 2 * math.pi
        r = (rnd.random() ** 1.7) * spread
        x = (cx + math.cos(a) * r) * S
        y = (cy + math.sin(a) * r * 0.8) * S
        rr = rnd.uniform(rmin, rmax) * S
        alpha = rnd.randint(130, 225)
        d.ellipse([x - rr, y - rr * rnd.uniform(0.7, 1.15), x + rr, y + rr * rnd.uniform(0.7, 1.15)], fill=color + (alpha,))


def petal(img, base, angle, length, width, recurve=0.36, side=1, wave=0.16,
          depth=0, seed=1, ink_w=3.2):
    """Watercolour petal with soft wash, pigment edge, thin ink line and veins."""
    poly, cen, nrm, hws = petal_geom(tuple(v * S for v in base), angle, length * S, width * S,
                                     recurve, side, wave)
    # soft watercolour body
    m = Image.new("L", (W, H), 0)
    ImageDraw.Draw(m).polygon(poly, fill=255)
    # gradient aligned with petal: pale tip, deeper base; depth darkens back petals
    left = poly[:len(poly) // 2]
    right = list(reversed(poly[len(poly) // 2:]))
    n_seg = len(cen) - 1
    body = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    bd = ImageDraw.Draw(body)
    for i in range(n_seg):
        t = (i + 0.5) / n_seg
        if t < 0.4:
            c = mix(DEEP, MID, t / 0.4)
        elif t < 0.75:
            c = mix(MID, LIGHT, (t - 0.4) / 0.35)
        else:
            c = mix(LIGHT, PALE, (t - 0.75) / 0.25)
        if depth == 0:
            c = mix(c, (68, 26, 116), 0.35)
        a = 172 if depth else 142
        bd.polygon([left[i], left[i + 1], right[i + 1], right[i]], fill=c + (a,))
    body = Image.composite(body, Image.new("RGBA", (W, H), (0, 0, 0, 0)), m)
    img.alpha_composite(body.filter(ImageFilter.GaussianBlur(1.2 * S)))

    # pigment pooling: darker wash near base and along one edge
    edge = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ed = ImageDraw.Draw(edge)
    ed.polygon(left + list(reversed([(c[0] + ux * 0.3 * w, c[1] + uy * 0.3 * w) for c, (ux, uy), w in zip(cen, nrm, hws)])),
               fill=(86, 28, 150, 78))
    edge = Image.composite(edge, Image.new("RGBA", (W, H), (0, 0, 0, 0)), m)
    img.alpha_composite(edge.filter(ImageFilter.GaussianBlur(5 * S)))

    # thin ink contour (slightly translucent, hand-inked feel)
    d = ImageDraw.Draw(img)
    pts = poly + [poly[0]]
    d.line(pts, fill=INK + (200,), width=max(2, int(ink_w * S)), joint="curve")
    # second, lighter inner contour for painted edge
    d.line([(x * 0.997 + 0.003 * cen[0][0], y) for (x, y) in pts], fill=INK_SOFT + (90,), width=max(1, int(1.1 * S)), joint="curve")
    # ink veins: central + 2 side veins
    d.line(cen[6:-8], fill=INK_SOFT + (150,), width=max(1, int(1.3 * S)), joint="curve")
    for frac in (0.42, 0.68):
        side_pts = []
        for j, (c, (ux, uy), w) in enumerate(zip(cen, nrm, hws)):
            if j / len(cen) < 0.18:
                continue
            t = j / len(cen)
            side_pts.append((c[0] + ux * w * frac * (1 - 0.3 * t), c[1] + uy * w * frac * (1 - 0.3 * t)))
        d.line(side_pts[::4], fill=INK_SOFT + (95,), width=max(1, int(0.9 * S)), joint="curve")
    # a few pale watercolour spots inside the petal
    # (no white spots: keep the wash clean; ink veins above carry the texture)


def draw_stamen(img, base, angle, length, bend=0.30, side=1, width=3.4, anther=12.5, seed=1):
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    bx, by = base[0] * S, base[1] * S
    L = length * S
    outx = side if side != 0 else (1 if dx >= 0 else -1)
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.36, by + dy * L * 0.36)
    p2 = (bx + dx * L * 0.74 + outx * bend * 0.45 * L, by + dy * L * 0.74 + 0.02 * L)
    p3 = (bx + dx * L * 0.90 + outx * bend * L, by + dy * L * 0.90 - 0.10 * L)
    pts = [cubic(p0, p1, p2, p3, i / 48) for i in range(49)]
    d = ImageDraw.Draw(img)
    # ink filament, slightly tapering (approximate with 2 passes)
    d.line(pts, fill=INK_SOFT + (210,), width=max(2, int((width + 1.4) * S)), joint="curve")
    d.line(pts, fill=(94, 46, 138, 230), width=max(1, int(width * S)), joint="curve")
    # anther: clear round/oval dot, dark rim + pale core (visible at icon size)
    tip = pts[-1]; prev = pts[-4]
    ang = math.atan2(tip[1] - prev[1], tip[0] - prev[0])
    ax, ay = math.cos(ang), math.sin(ang)
    r = anther * S
    poly = []
    for i in range(33):
        th = 2 * math.pi * i / 32
        ex, ey = math.cos(th) * r * 1.35, math.sin(th) * r * 0.82
        poly.append((tip[0] + ex * ax - ey * ay, tip[1] + ex * ay + ey * ax))
    d.polygon(poly, fill=ANTHER_DARK + (255,))
    d.line(poly + [poly[0]], fill=INK + (255,), width=max(1, int(1.4 * S)), joint="curve")
    # pale core highlight (keeps the dot readable)
    d.ellipse([tip[0] - r * 0.55, tip[1] - r * 0.38, tip[0] + r * 0.35, tip[1] + r * 0.30], fill=ANTHER_CORE + (235,))
    # tiny pollen dots near anther
    rnd = random.Random(seed)
    for _ in range(3):
        px = tip[0] + rnd.uniform(-2.2, 2.2) * r
        py = tip[1] + rnd.uniform(-2.0, 2.0) * r
        rr = rnd.uniform(1.0, 2.2) * S
        d.ellipse([px - rr, py - rr, px + rr, py + rr], fill=(166, 70, 196, rnd.randint(110, 190)))


def draw_stem(img, wash, pts_ctrl, width=8.0):
    # watercolour under-wash
    gw = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(gw).line([(x * S, y * S) for x, y in pts_ctrl], fill=(130, 78, 178, 120), width=int(width * 2.1 * S), joint="curve")
    img.alpha_composite(gw.filter(ImageFilter.GaussianBlur(5 * S)))
    d = ImageDraw.Draw(img)
    d.line([(x * S, y * S) for x, y in pts_ctrl], fill=STEM + (255,), width=int(width * S), joint="curve")
    d.line([(x * S - width * 0.25 * S, y * S) for x, y in pts_ctrl], fill=(126, 80, 168, 160), width=int(width * 0.35 * S), joint="curve")


def build():
    rnd = random.Random(20261223)
    img = Image.new("RGBA", (W, H), WHITE)

    # ---------- pale watercolour washes (behind) ----------
    wash = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    wash_blob(wash, 500, 600, 310, 240, (176, 128, 224), alpha=48, blur=42, seed=1)
    wash_blob(wash, 600, 720, 270, 190, (204, 160, 236), alpha=40, blur=48, seed=2)
    wash_blob(wash, 380, 520, 200, 160, (146, 96, 206), alpha=34, blur=50, seed=3)
    wash_blob(wash, 470, 820, 200, 120, (230, 205, 244), alpha=70, blur=36, seed=4)

    # splatters / ink drops (like the reference, purple)
    splatter(wash, 258, 720, 95, 26, SPLAT, seed=11, rmin=3, rmax=15)
    splatter(wash, 760, 730, 110, 22, SPLAT, seed=12, rmin=3, rmax=13)
    splatter(wash, 650, 820, 70, 12, MAGENTA, seed=13, rmin=2, rmax=9)
    splatter(wash, 250, 620, 55, 8, MAGENTA, seed=14, rmin=2, rmax=7)
    img.alpha_composite(wash)

    # ---------- stem (one flower, side view) ----------
    stem_pts = [(505, 936), (514, 860), (509, 790), (515, 720), (512, 660), (512, 594)]
    draw_stem(img, wash, stem_pts, width=8.5)

    # ---------- petals: side-view fan from the receptacle ----------
    cx, cy = 512, 585
    # back petals (darker / behind), then front
    specs = [
        # angle, length, width, recurve, side, wave, depth, seed
        (-100, 238, 28, 0.34, -1, 0.17, 1, 21),
        (  98, 236, 28, 0.34,  1, 0.17, 1, 22),
        ( -66, 292, 32, 0.36, -1, 0.16, 1, 23),
        (  64, 288, 32, 0.34,  1, 0.16, 1, 24),
        ( -30, 326, 36, 0.32, -1, 0.15, 0, 25),
        (  28, 330, 36, 0.30,  1, 0.15, 0, 26),
        (   0, 300, 30, 0.24,  1, 0.14, 0, 27),
    ]
    for ang, ln, wd, rec, side, wv, dep, sd in specs:
        petal(img, (cx, cy), ang, ln, wd, rec, side, wv, depth=dep, seed=sd)

    # ---------- flower core: distinct calyx / knot so core and petals stay separate ----------
    d = ImageDraw.Draw(img)
    d.ellipse([(cx - 30) * S, (cy - 26) * S, (cx + 30) * S, (cy + 26) * S], fill=(58, 20, 86, 255), outline=INK + (255,), width=5 * S)
    d.ellipse([(cx - 18) * S, (cy - 16) * S, (cx + 18) * S, (cy + 16) * S], fill=(96, 44, 142, 255))
    d.ellipse([(cx - 9) * S, (cy - 8) * S, (cx + 9) * S, (cy + 8) * S], fill=(232, 202, 250, 255))
    # short bracts under the knot
    for ang, ln in ((112, 76), (68, 70), (132, 58), (48, 55)):
        rad = math.radians(ang)
        bx, by = cx, cy + 14
        ex, ey = bx + math.sin(rad) * ln, by - math.cos(rad) * ln
        d.line([(bx * S, by * S), (ex * S, ey * S)], fill=INK + (230,), width=5 * S)
        d.line([((bx + 4) * S, by * S), ((ex + 4) * S, ey * S)], fill=(110, 62, 152, 200), width=2 * S)

    # ---------- long stamens with clear anther dots ----------
    st = [
        # angle, length, bend, side, width, anther, seed, base_y_offset
        (-92, 382, 0.34, -1, 3.2, 11.5, 31, 0),
        ( 90, 388, 0.34,  1, 3.2, 11.5, 32, 0),
        (-58, 448, 0.30, -1, 3.2, 12.5, 33, 0),
        ( 56, 456, 0.30,  1, 3.2, 12.5, 34, 0),
        (-22, 486, 0.20, -1, 3.4, 13.5, 35, 0),
        ( 21, 494, 0.20,  1, 3.4, 13.5, 36, 0),
        (  0, 430, 0.04,  1, 3.2, 12.0, 37, 0),
    ]
    for ang, ln, bend, side, wd, ant, sd, yo in st:
        draw_stamen(img, (cx + (-8 if side < 0 else 8), cy - 8 + yo), ang, ln, bend, side, wd, ant, sd)

    # small dots in the core (visible stamens bases)
    for dx, dy, r in ((-14, -4, 3.2), (13, -2, 3.0), (-4, 6, 2.6), (7, 8, 2.4)):
        d.ellipse([(cx + dx - r) * S, (cy + dy - r) * S, (cx + dx + r) * S, (cy + dy + r) * S], fill=ANTHER_DARK + (255,))

    # extra ink splatters on top (foreground, sparse)
    top = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    splatter(top, 790, 610, 60, 8, SPLAT, seed=41, rmin=2, rmax=8)
    splatter(top, 210, 790, 50, 6, MAGENTA, seed=42, rmin=2, rmax=7)
    img.alpha_composite(top)

    out = img.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    out.save(OUT / "ink-purple-spiderlily.png", "PNG")
    # close-up sheet with a 2x detail crop of the flower centre (dots + core)
    sheet = Image.new("RGB", (1100, 560), (250, 249, 252))
    sd = ImageDraw.Draw(sheet)
    sheet.paste(out.resize((500, 500), Image.Resampling.LANCZOS), (30, 30))
    detail = out.crop((260, 90, 760, 590)).resize((420, 420), Image.Resampling.LANCZOS)
    sheet.paste(detail, (590, 60))
    sd.rectangle([29, 29, 531, 531], outline=(220, 214, 230))
    sd.rectangle([589, 59, 1011, 481], outline=(220, 214, 230))
    sd.text((590, 496), "detail: petals / core / anther dots", fill=(60, 50, 80))
    sheet.save(OUT / "ink-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    build()

