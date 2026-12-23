#!/usr/bin/env python3
"""Anime-style purple spider-lily (Higanbana) icon studies — white background, no text.

User follow-up (2026-12-23): "要那种动漫风格的彼岸花。"

Anime / cel-shaded treatment:
  - long, slender, strongly recurved/wavy petals (6-7) with a claw-like curl at the tips;
  - 8 very long arching stamens with glowing anthers;
  - deep violet -> vivid purple -> luminous magenta/lavender gradients, hard cel-shaded
    shadow bands, bright rim highlights and bold ink outlines;
  - short glowing scape (no leaves, 花叶不相见);
  - soft violet aura, 4-point sparkles and drifting pollen on a pure white background.

Outputs (concepts/):
  anime-bloom.png : full anime spider-lily bloom
  anime-bud.png   : anime first-bloom (two young central petals still upright)
  anime-sheet.png : comparison sheet
"""
from __future__ import annotations
import math
import random
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
OUT = HERE / "concepts"
S = 2
N = 1024
W = H = N * S
WHITE = (255, 255, 255, 255)

# anime palette
DEEP = (98, 24, 188)
DARK = (142, 48, 238)
MAIN = (196, 88, 255)
BRIGHT = (244, 152, 255)
MAGENTA = (255, 220, 255)
LIGHT = (255, 214, 255)
RIM = (255, 240, 255)
INK = (20, 3, 42)
ANTHER_CORE = (255, 238, 255)
ANTHER = (255, 150, 245)
STAMEN_C = (196, 96, 255)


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


def petal_geom(base, angle, length, width, recurve=0.55, side=1, wave=0.16, n=96):
    """Returns (polygon, centerline, normals, halfwidths)."""
    bx, by = base
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    outx = side if side != 0 else (1 if dx >= 0 else -1)
    L = length
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.30 + nx * 0.02 * L, by + dy * L * 0.30 + ny * 0.02 * L)
    p2 = (bx + dx * L * 0.68 + outx * 0.08 * L, by + dy * L * 0.68 + 0.00 * L)
    # tall arch then recurved claw-like tip (mostly outward, slight downward curl)
    p3 = (bx + dx * L * 0.88 + outx * recurve * L, by + dy * L * 0.88 + 0.10 * L)
    left, right, cen, nrm, hws = [], [], [], [], []
    for i in range(n + 1):
        t = i / n
        c = cubic(p0, p1, p2, p3, t)
        d = cubic_d(p0, p1, p2, p3, t)
        tl = math.hypot(*d) or 1.0
        ux, uy = -d[1] / tl, d[0] / tl
        prof = (max(0.0, math.sin(math.pi * t)) ** 0.58) * (0.6 + 0.4 * t)
        w = width * prof * (1.0 + wave * math.sin(8.0 * math.pi * t + 0.6))
        left.append((c[0] + ux * w, c[1] + uy * w))
        right.append((c[0] - ux * w, c[1] - uy * w))
        cen.append(c); nrm.append((ux, uy)); hws.append(w)
    return left + list(reversed(right)), cen, nrm, hws


def draw_petal(img, glow, base, angle, length, width, recurve=0.55, side=1, wave=0.16,
               back=False):
    """Cel-shaded anime petal: aura, gradient, hard shadow + rim, ink outline, vein."""
    poly, cen, nrm, hws = petal_geom(tuple(v * S for v in base), angle, length * S, width * S,
                                     recurve, side, wave)
    xs = [p[0] for p in poly]; ys = [p[1] for p in poly]
    x0, x1, y0, y1 = max(0, int(min(xs)) - 8), min(W, int(max(xs)) + 8), max(0, int(min(ys)) - 8), min(H, int(max(ys)) + 8)

    # glow silhouette
    gp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(gp).polygon(poly, fill=(150, 60, 255, 130))
    glow.alpha_composite(gp.filter(ImageFilter.GaussianBlur(22 * S)))

    # gradient ALIGNED WITH THE PETAL (base -> tip): deep base, vivid mid, luminous tip
    left = poly[:len(poly) // 2]
    right = list(reversed(poly[len(poly) // 2:]))
    ed0 = ImageDraw.Draw(img)
    n_seg = len(cen) - 1
    c_deep = (80, 18, 162) if back else DEEP
    c_dark = (116, 34, 208) if back else DARK
    c_main = (164, 62, 248) if back else MAIN
    c_bright = (224, 118, 255) if back else BRIGHT
    c_tip = (255, 196, 255) if back else MAGENTA
    for i in range(n_seg):
        t = (i + 0.5) / n_seg
        if t < 0.25:
            c = mix(c_deep, c_dark, t / 0.25)
        elif t < 0.55:
            c = mix(c_dark, c_main, (t - 0.25) / 0.30)
        elif t < 0.80:
            c = mix(c_main, c_bright, (t - 0.55) / 0.25)
        else:
            c = mix(c_bright, c_tip, (t - 0.80) / 0.20)
        ed0.polygon([left[i], left[i + 1], right[i + 1], right[i]], fill=c + (255,))
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).polygon(poly, fill=255)

    # hard cel shadow band on the right side (inner side)
    shadow = []
    for c, (ux, uy), w in zip(cen, nrm, hws):
        shadow.append((c[0] - ux * 0.86 * w, c[1] - uy * 0.86 * w))
    shadow_poly = shadow + [(x, y) for (x, y) in reversed([(c[0] - ux * 0.18 * w, c[1] - uy * 0.18 * w) for c, (ux, uy), w in zip(cen, nrm, hws)])]
    sh = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(sh).polygon(shadow_poly, fill=(66, 16, 128, 46))
    sh = Image.composite(sh, Image.new("RGBA", (W, H), (0, 0, 0, 0)), mask)
    img.alpha_composite(sh)

    # bright cel rim on the left edge
    rim = []
    for c, (ux, uy), w in zip(cen, nrm, hws):
        rim.append((c[0] + ux * 0.92 * w, c[1] + uy * 0.92 * w))
    rim_poly = rim + [(x, y) for (x, y) in reversed([(c[0] + ux * 0.62 * w, c[1] + uy * 0.62 * w) for c, (ux, uy), w in zip(cen, nrm, hws)])]
    rm = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(rm).polygon(rim_poly, fill=RIM + (200,))
    rm = Image.composite(rm, Image.new("RGBA", (W, H), (0, 0, 0, 0)), mask)
    img.alpha_composite(rm)

    # ink outline + inner vein
    ed = ImageDraw.Draw(img)
    ed.line(poly + [poly[0]], fill=INK + (255,), width=max(3, int(5.8 * S)), joint="curve")
    vein = [(x + (0.0), y + 0.0) for (x, y) in cen[12:-10]]
    ed.line(vein, fill=(80, 24, 150, 90), width=max(1, int(1.2 * S)), joint="curve")
    tip = cen[-1]
    ed.ellipse([tip[0] - 3 * S, tip[1] - 3 * S, tip[0] + 3 * S, tip[1] + 3 * S], fill=(255, 220, 255, 255))


def draw_stamen(img, glow, base, angle, length, bend=0.28, side=1, width=4.2, anther=15,
                color=STAMEN_C, back=False):
    rad = math.radians(angle)
    dx, dy = math.sin(rad), -math.cos(rad)
    nx, ny = math.cos(rad), math.sin(rad)
    bx, by = base[0] * S, base[1] * S
    L = length * S
    outx = side if side != 0 else (1 if dx >= 0 else -1)
    p0 = (bx, by)
    p1 = (bx + dx * L * 0.35 + nx * 0.02 * L, by + dy * L * 0.35 + ny * 0.02 * L)
    p2 = (bx + dx * L * 0.78 + outx * bend * 0.55 * L, by + dy * L * 0.78 + 0.02 * L)
    p3 = (bx + dx * L * 0.88 + outx * bend * L, by + dy * L * 0.88 - 0.10 * L)
    pts = [cubic(p0, p1, p2, p3, i / 64) for i in range(65)]
    # glow line
    gp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(gp).line(pts, fill=(255, 120, 255, 130), width=max(2, int(width * S * 2.2)), joint="curve")
    glow.alpha_composite(gp.filter(ImageFilter.GaussianBlur(8 * S)))
    ed = ImageDraw.Draw(img)
    ed.line(pts, fill=INK + (255,), width=max(2, int((width + 2.2) * S)), joint="curve")
    ed.line(pts, fill=color + (255,), width=max(1, int(width * S)), joint="curve")
    # anther: glowing oval
    tip = pts[-1]
    prev = pts[-4]
    ang = math.atan2(tip[1] - prev[1], tip[0] - prev[0])
    ax, ay = math.cos(ang), math.sin(ang)
    r = anther * S
    poly = []
    for i in range(33):
        th = 2 * math.pi * i / 32
        ex, ey = math.cos(th) * r * 1.55, math.sin(th) * r * 0.72
        poly.append((tip[0] + ex * ax - ey * ay, tip[1] + ex * ay + ey * ax))
    ga = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(ga).polygon(poly, fill=(255, 120, 250, 180))
    glow.alpha_composite(ga.filter(ImageFilter.GaussianBlur(11 * S)))
    ed.polygon(poly, fill=ANTHER + (255,), outline=INK + (255,))
    ed.line(poly + [poly[0]], fill=INK + (255,), width=max(2, int(2.0 * S)), joint="curve")
    ed.ellipse([tip[0] - r * 0.55, tip[1] - r * 0.33, tip[0] + r * 0.55, tip[1] + r * 0.33], fill=ANTHER_CORE + (255,))


def draw_scape(img, glow, top, bottom, w_top=14, w_bottom=26):
    pts_l, pts_r, mids = [], [], []
    n = 48
    for i in range(n + 1):
        t = i / n
        x = (top[0] + (bottom[0] - top[0]) * t + math.sin(math.pi * t) * 22) * S
        y = (top[1] + (bottom[1] - top[1]) * t) * S
        w = (w_top + (w_bottom - w_top) * t) * S
        pts_l.append((x - w, y)); pts_r.append((x + w, y)); mids.append((x, y, w))
    poly = pts_l + list(reversed(pts_r))
    g = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ImageDraw.Draw(g).polygon(poly, fill=(120, 40, 230, 110))
    glow.alpha_composite(g.filter(ImageFilter.GaussianBlur(12 * S)))
    ed = ImageDraw.Draw(img)
    ed.polygon(poly, fill=(52, 16, 104, 255), outline=INK + (255,))
    ed.line(pts_l + list(reversed(pts_r)) + [pts_l[0]], fill=INK + (255,), width=max(3, int(4.5 * S)), joint="curve")
    # rim light
    hl = [(x - w * 0.55, y) for (x, y, w) in mids]
    ed.line(hl, fill=(170, 96, 255, 210), width=max(2, int(3.4 * S)), joint="curve")


def sparkle(img, cx, cy, r, color=(255, 240, 255), rot=0.0, points=4):
    pts = []
    for i in range(points * 2):
        a = rot + i * math.pi / points
        rr = r if i % 2 == 0 else r * 0.22
        pts.append((cx + math.cos(a) * rr, cy + math.sin(a) * rr))
    ImageDraw.Draw(img).polygon(pts, fill=color + (255,))


def flower(first_bloom=False):
    base_img = Image.new("RGBA", (W, H), WHITE)
    glow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    cx, cy = 512, 560
    # soft aura
    aura = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ad = ImageDraw.Draw(aura)
    ad.ellipse([(cx - 380) * S, (cy - 410) * S, (cx + 380) * S, (cy + 380) * S], fill=(190, 90, 255, 70))
    aura = aura.filter(ImageFilter.GaussianBlur(90 * S))
    base_img.alpha_composite(aura)

    draw_scape(base_img, glow, (512, 590), (556, 930), 15, 27)

    # 7 petals; slightly asymmetric for anime dynamism
    # back layer first (lower/side), then front upper
    specs = [
        # angle, length, width, recurve, side, wave, back
        (-140, 330, 19, 0.62, -1, 0.30, True),
        ( 138, 326, 19, 0.60,  1, 0.30, True),
        ( -85, 320, 20, 0.58, -1, 0.28, True),
        (  83, 326, 20, 0.56,  1, 0.28, True),
        ( -32, 500, 22, 0.48, -1, 0.26, False),
        (  30, 510, 22, 0.46,  1, 0.26, False),
    ]
    if first_bloom:
        # young centre: two shorter upright petals; side petals partly open; still spider lily
        specs = [
            (-138, 310, 18, 0.60, -1, 0.29, True),
            ( 136, 308, 18, 0.58,  1, 0.29, True),
            ( -82, 300, 19, 0.54, -1, 0.27, True),
            (  80, 304, 19, 0.52,  1, 0.27, True),
            ( -20, 360, 20, 0.32, -1, 0.24, False),
            (  20, 366, 20, 0.32,  1, 0.24, False),
        ]
    for ang, ln, wd, rec, side, wv, back in sorted(specs, key=lambda z: not z[6]):
        draw_petal(base_img, glow, (cx, cy), ang, ln, wd, rec, side, wv, back=back)

    # glowing core at the base of the flower
    core = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    cd = ImageDraw.Draw(core)
    cd.ellipse([(cx - 36) * S, (cy - 36) * S, (cx + 36) * S, (cy + 36) * S], fill=(255, 120, 250, 240))
    cd.ellipse([(cx - 13) * S, (cy - 13) * S, (cx + 13) * S, (cy + 13) * S], fill=(255, 255, 255, 255))
    base_img.alpha_composite(core.filter(ImageFilter.GaussianBlur(9 * S)))
    base_img.alpha_composite(core.filter(ImageFilter.GaussianBlur(0.4 * S)))

    st = [
        (-122, 560, -1, 0.40, True), (122, 560, 1, 0.40, True),
        (-82, 640, -1, 0.32, True), (82, 640, 1, 0.32, True),
        (-42, 690, -1, 0.22, False), (42, 690, 1, 0.22, False),
        (-12, 640, -1, 0.10, False), (12, 640, 1, 0.10, False),
    ]
    for ang, ln, side, bend, back in st:
        draw_stamen(base_img, glow, (cx + (-10 if side < 0 else 10), cy - 6), ang, ln, bend, side,
                    width=4.0, anther=15.0, back=back)

    # central glowing core / style
    draw_stamen(base_img, glow, (cx, cy - 2), 0, 330, 0.02, 1, width=3.8, anther=12.0, color=(255, 150, 250))

    # composite glow under the ink layer? glow already blended on top; add additive-ish layer
    glow = glow.point(lambda a: int(a * 0.72))
    base_img.alpha_composite(glow.filter(ImageFilter.GaussianBlur(1.2 * S)))

    # sparkles and drifting pollen (anime accents)
    rnd = random.Random(7 if not first_bloom else 11)
    sp = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    for _ in range(8):
        x, y = rnd.choice([(220, 190), (820, 200), (180, 560), (850, 520), (300, 760), (760, 780), (260, 330), (800, 360)])
        r = rnd.choice([12, 16, 22, 28]) * S
        sparkle(sp, x * S, y * S, r, color=rnd.choice([(255, 170, 255), (240, 140, 255), (210, 160, 255)]), rot=rnd.random() * 0.5)
    for _ in range(22):
        x, y = rnd.randint(150, 870), rnd.randint(130, 850)
        r = rnd.choice([2, 3, 4, 5]) * S
        a = rnd.choice([150, 190, 230])
        ImageDraw.Draw(sp).ellipse([x * S - r, y * S - r, x * S + r, y * S + r], fill=(255, 190, 255, a))
    base_img.alpha_composite(sp)

    out = base_img.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    a = flower(False); a.save(OUT / "anime-bloom.png", "PNG")
    b = flower(True); b.save(OUT / "anime-bud.png", "PNG")
    sheet = Image.new("RGB", (1000, 620), (245, 243, 249))
    sd = ImageDraw.Draw(sheet)
    sheet.paste(a.resize((430, 430), Image.Resampling.LANCZOS), (40, 70))
    sheet.paste(b.resize((430, 430), Image.Resampling.LANCZOS), (520, 70))
    sd.rectangle([39, 69, 470, 500], outline=(214, 208, 226)); sd.rectangle([519, 69, 950, 500], outline=(214, 208, 226))
    sd.text((40, 520), "ANIME BLOOM  (full)", fill=(50, 38, 66))
    sd.text((520, 520), "ANIME BUD / first bloom", fill=(50, 38, 66))
    sd.text((40, 556), "purple spider lily (Higanbana) - white background - no wordmark", fill=(110, 100, 125))
    sheet.save(OUT / "anime-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    main()



