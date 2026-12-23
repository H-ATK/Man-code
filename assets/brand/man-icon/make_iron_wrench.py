#!/usr/bin/env python3
"""Q-style IRON double-ended wrench icons — 45° diagonal, metallic top reflection, NO stars/face.

User feedback (2026-12-23):
  - no face;
  - not the previous single-head wrench: a TWO-HEADED nut wrench (double-ended);
  - no star-like sparkles; reflection should be normal metallic sheen/highlight;
  - iron/steel colour (not purple);
  - Q style; rotated 45°; white background.

Variants (same Q/chunky style, iron palette, no face, no stars):
  A wrench-iron-combination : ring (box) end at top + open end at bottom (两用扳手)
  B wrench-iron-double-open : open end at both ends (双头开口扳手)
  C wrench-iron-double-ring : ring (box) end at both ends (双头梅花扳手)
"""
from __future__ import annotations
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageChops

HERE = Path(__file__).resolve().parent
OUT = HERE / "concepts"
S = 2
N = 1024
U = N * S
WHITE = (255, 255, 255, 255)

# iron / steel palette (cool grey metal)
OUTLINE = (38, 43, 53)
TOP = (250, 252, 255)
HI = (222, 228, 236)
MID = (168, 178, 192)
LOW = (112, 122, 138)
DEEP = (72, 80, 94)


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def blank():
    return Image.new("RGBA", (U, U), (0, 0, 0, 0))


def p(x, y):
    return (x * S, y * S)


def open_head_mask(dr, cx, cy, w, h, opening, radius=90, open_dir=1):
    """Rounded head with a U-shaped open jaw. open_dir=1 opens toward top, -1 toward bottom."""
    x0, y0, x1, y1 = cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2
    dr.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], radius=radius * S, fill=255)
    nw = w * 0.40
    if open_dir > 0:
        # slot from above the head into it
        dr.rounded_rectangle([(cx - nw / 2) * S, (y0 - 80) * S, (cx + nw / 2) * S, (cy + h * 0.10) * S],
                             radius=(nw * 0.42) * S, fill=0)
        dr.ellipse([(cx - nw * 0.72) * S, (cy - opening * 0.52) * S, (cx + nw * 0.72) * S, (cy + opening * 0.48) * S], fill=0)
    else:
        dr.rounded_rectangle([(cx - nw / 2) * S, (cy - h * 0.10) * S, (cx + nw / 2) * S, (y1 + 80) * S],
                             radius=(nw * 0.42) * S, fill=0)
        dr.ellipse([(cx - nw * 0.72) * S, (cy - opening * 0.48) * S, (cx + nw * 0.72) * S, (cy + opening * 0.52) * S], fill=0)


def ring_head_mask(dr, cx, cy, w, h):
    """Rounded ring/box head with a hex-ish opening (clear hole)."""
    x0, y0, x1, y1 = cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2
    dr.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], radius=(h * 0.46) * S, fill=255)
    # clear hexagon opening for a nut (Q-simplified box/ring end)
    r = min(w, h) * 0.255
    pts = []
    for i in range(6):
        a = math.radians(30 + i * 60)
        pts.append(p(cx + math.cos(a) * r, cy + math.sin(a) * r))
    dr.polygon(pts, fill=0)
    # soften the hex corners slightly with round cuts at each vertex (Q look)
    for (hx, hy) in pts:
        rr = r * 0.16
        dr.ellipse([hx - rr * S, hy - rr * S, hx + rr * S, hy + rr * S], fill=0)


def build_silhouette(kind: str):
    sil = Image.new("L", (U, U), 0)
    d = ImageDraw.Draw(sil)
    # handle (drawn first; heads overlay)
    d.rounded_rectangle([444 * S, 290 * S, 580 * S, 780 * S], radius=64 * S, fill=255)
    if kind == "combination":
        ring_head_mask(d, 512, 248, 360, 330)
        open_head_mask(d, 512, 786, 356, 300, 136, radius=90, open_dir=-1)
    elif kind == "double-open":
        open_head_mask(d, 512, 250, 356, 300, 132, radius=92, open_dir=1)
        open_head_mask(d, 512, 784, 346, 292, 128, radius=88, open_dir=-1)
    elif kind == "double-ring":
        ring_head_mask(d, 512, 250, 360, 330)
        ring_head_mask(d, 512, 790, 350, 310)
    return sil


def upright(kind: str):
    img = blank()
    W = U
    sil = build_silhouette(kind)

    # outline silhouette
    out_w = 10
    dil = sil.filter(ImageFilter.MaxFilter(2 * (out_w * S) + 1))
    outline = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    outline.paste(OUTLINE + (255,), (0, 0), dil)
    img.alpha_composite(outline)

    # metal gradient fill
    ys = [y for y in range(W) if sil.getpixel((512 * S, y)) > 0]
    y0, y1 = min(ys), max(ys)
    grad = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    for yy in range(y0, y1 + 1):
        t = (yy - y0) / max(1, y1 - y0)
        if t < 0.24:
            c = mix(TOP, HI, t / 0.24)
        elif t < 0.50:
            c = mix(HI, MID, (t - 0.24) / 0.26)
        elif t < 0.78:
            c = mix(MID, LOW, (t - 0.50) / 0.28)
        else:
            c = mix(LOW, DEEP, (t - 0.78) / 0.22)
        gd.line([(0, yy), (W, yy)], fill=c + (255,))
    fill = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    fill.paste(grad, (0, 0), sil)
    img.alpha_composite(fill)

    # cel shadow: right side + lower part
    shadow = blank()
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle([(512 + 30) * S, y0 * S, (512 + 260) * S, (y1 + 20) * S], fill=(46, 52, 64, 74))
    sd.ellipse([(512 - 80) * S, (y1 - 90) * S, (512 + 180) * S, (y1 + 40) * S], fill=(46, 52, 64, 52))
    shadow.putalpha(ImageChops.multiply(shadow.getchannel("A"), sil))
    img.alpha_composite(shadow)

    # smooth metallic reflection on the TOP head (no stars, no sparkles)
    gloss = blank()
    gl = ImageDraw.Draw(gloss)
    # broad soft sheen across the top head
    gl.rounded_rectangle([320 * S, 118 * S, 706 * S, 214 * S], radius=46 * S, fill=(255, 255, 255, 150))
    gl.rounded_rectangle([348 * S, 132 * S, 548 * S, 166 * S], radius=16 * S, fill=(255, 255, 255, 230))
    # top-left rim highlight
    gl.rounded_rectangle([330 * S, 122 * S, 372 * S, 250 * S], radius=20 * S, fill=(255, 255, 255, 200))
    # handle sheen (long, soft)
    gl.rounded_rectangle([466 * S, 340 * S, 508 * S, 690 * S], radius=20 * S, fill=(255, 255, 255, 120))
    gl.rounded_rectangle([476 * S, 352 * S, 490 * S, 600 * S], radius=7 * S, fill=(255, 255, 255, 205))
    gloss.putalpha(ImageChops.multiply(gloss.getchannel("A"), sil))
    img.alpha_composite(gloss.filter(ImageFilter.GaussianBlur(1.4 * S)))

    # crisp speculars (straight/curved bands only, no star shapes)
    sharp = blank()
    sh = ImageDraw.Draw(sharp)
    sh.rounded_rectangle([358 * S, 140 * S, 514 * S, 154 * S], radius=7 * S, fill=(255, 255, 255, 250))
    sh.rounded_rectangle([340 * S, 124 * S, 378 * S, 214 * S], radius=14 * S, fill=(255, 255, 255, 240))
    sh.rounded_rectangle([474 * S, 360 * S, 486 * S, 560 * S], radius=6 * S, fill=(255, 255, 255, 245))
    sharp.putalpha(ImageChops.multiply(sharp.getchannel("A"), sil))
    img.alpha_composite(sharp)

    # edge light: right/top rim cool white; left rim softer
    rim = blank()
    rd = ImageDraw.Draw(rim)
    shifted = ImageChops.offset(sil, -7 * S, -7 * S)
    edge = ImageChops.subtract(sil, shifted)
    rim.paste((236, 242, 250, 150), (0, 0), edge)
    img.alpha_composite(rim.filter(ImageFilter.GaussianBlur(1.6 * S)))

    # inner bevel around openings/holes: subtle dark rim + light inner edge
    inner = blank()
    ind = ImageDraw.Draw(inner)
    def hex_outline(dr, cx, cy, r):
        pts = []
        for i in range(7):
            a = math.radians(30 + (i % 6) * 60)
            pts.append((cx + math.cos(a) * r, cy + math.sin(a) * r))
        dr.line([(x * S, y * S) for x, y in pts], fill=(44, 50, 62, 100), width=5 * S, joint="curve")
    if kind == "combination":
        ind.rounded_rectangle([448 * S, 728 * S, 576 * S, 980 * S], radius=30 * S, outline=(44, 50, 62, 110), width=5 * S)
        hex_outline(ind, 512, 248, 92)
    elif kind == "double-open":
        ind.rounded_rectangle([450 * S, 30 * S, 574 * S, 300 * S], radius=30 * S, outline=(44, 50, 62, 100), width=5 * S)
        ind.rounded_rectangle([456 * S, 730 * S, 568 * S, 980 * S], radius=30 * S, outline=(44, 50, 62, 100), width=5 * S)
    elif kind == "double-ring":
        for cy in (250, 790):
            hex_outline(ind, 512, cy, 92)
    img.alpha_composite(inner.filter(ImageFilter.GaussianBlur(0.8 * S)))

    return img


def rotate_cw(img, angle=45):
    return img.rotate(-angle, resample=Image.Resampling.BICUBIC, expand=False)


def build(kind, tag):
    up = upright(kind)
    rot = rotate_cw(up, 45)
    canvas = Image.new("RGBA", (U, U), WHITE)
    # soft neutral shadow (no color)
    alpha = rot.getchannel("A")
    sh = Image.new("RGBA", (U, U), (0, 0, 0, 0))
    sh.paste((70, 76, 88, 62), (0, 0), alpha)
    sh = ImageChops.offset(sh, 14 * S, 20 * S).filter(ImageFilter.GaussianBlur(13 * S))
    canvas.alpha_composite(sh)
    canvas.alpha_composite(rot)
    out = canvas.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    out.save(OUT / f"wrench-iron-{tag}.png", "PNG")
    for sz in (512, 256, 128, 64, 48, 32, 16):
        out.resize((sz, sz), Image.Resampling.LANCZOS).save(OUT / f"wrench-iron-{tag}-{sz}.png", "PNG")
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    imgs = []
    for kind, tag, label in (
        ("combination", "combination", "A combination (ring + open)"),
        ("double-open", "double-open", "B double open-end"),
        ("double-ring", "double-ring", "C double ring/box"),
    ):
        im = build(kind, tag)
        imgs.append((im, label))
    # ico for combination (primary)
    imgs[0][0].save(OUT / "wrench-iron.ico", format="ICO",
                    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    sheet = Image.new("RGB", (1100, 620), (245, 243, 247))
    sd = ImageDraw.Draw(sheet)
    for i, (im, label) in enumerate(imgs):
        x = 30 + i * 355
        sheet.paste(im.resize((340, 340), Image.Resampling.LANCZOS), (x, 60))
        sd.rectangle([x - 1, 59, x + 341, 401], outline=(212, 208, 220))
        sd.text((x, 414), label, fill=(50, 48, 58))
    sd.text((30, 480), "Q-style IRON two-headed wrenches - rotated 45° - smooth metal reflection (no stars, no face)", fill=(70, 68, 80))
    sd.text((30, 516), "A: ring + open (two-head nut wrench) | B: open + open | C: ring + ring", fill=(104, 100, 116))
    sheet.save(OUT / "wrench-iron-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    main()
