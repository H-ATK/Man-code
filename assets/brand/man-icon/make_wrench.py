#!/usr/bin/env python3
"""Q-style (chibi/cute) wrench icon — rotated 45 degrees, glossy top reflection.

User request (2026-12-23): "算了还是弄个q版的扳手吧。旋转斜四十五度。扳手顶部带反光的效果"

- chunky/cute open-end wrench: big rounded head, short thick handle, hanging hole;
- rotated 45° clockwise (head top-right, handle bottom-left);
- glossy top: mirror-like highlight sweep on the head/jaws + white speculars,
  rim light + 4-point sparkle;
- white background; purple-metal (brand) primary; silver and "with cute face" variants.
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

OUTLINE = (34, 15, 58)

# palettes
PURPLE = dict(top=(226, 204, 255), hi=(190, 150, 255), mid=(126, 74, 224), low=(76, 34, 160), deep=(48, 18, 112), glow=(184, 120, 255), blush=(255, 150, 214))
SILVER = dict(top=(255, 255, 255), hi=(230, 236, 246), mid=(188, 198, 214), low=(126, 138, 160), deep=(82, 92, 116), glow=(196, 206, 224), blush=(255, 150, 190))


def mix(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def blank():
    return Image.new("RGBA", (U, U), (0, 0, 0, 0))


def star(draw, cx, cy, r, color=(255, 255, 255, 255), rot=0.0, points=4, inner=0.18, outline=None):
    pts = []
    for i in range(points * 2):
        a = rot + i * math.pi / points
        rr = r if i % 2 == 0 else r * inner
        pts.append((cx + math.cos(a) * rr, cy + math.sin(a) * rr))
    if outline:
        draw.polygon(pts, fill=outline)
        inner_pts = [(cx + (x - cx) * 0.78, cy + (y - cy) * 0.78) for (x, y) in pts]
        draw.polygon(inner_pts, fill=color)
    else:
        draw.polygon(pts, fill=color)


def upright(pal, face=False):
    """Draw the upright wrench as an RGBA layer (N*S)."""
    img = blank()
    d = ImageDraw.Draw(img)
    W = U

    def R(x0, y0, x1, y1, r=None):
        if r is None:
            return [x0 * S, y0 * S, x1 * S, y1 * S]
        return [x0 * S, y0 * S, x1 * S, y1 * S, r * S]

    def rrect(dr, x0, y0, x1, y1, r, **kw):
        dr.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], radius=r * S, **kw)

    # --- build silhouette mask ---
    head = Image.new("L", (W, W), 0)
    hd = ImageDraw.Draw(head)
    rrect(hd, 318, 108, 706, 440, 112, fill=255)
    # open-end notch from the top (U-shaped)
    notch = Image.new("L", (W, W), 0)
    nd = ImageDraw.Draw(notch)
    rrect(nd, 436, 40, 588, 236, 42, fill=255)
    nd.ellipse(R(446, 198, 578, 314), fill=255)
    head = ImageChops.subtract(head, notch)

    handle = Image.new("L", (W, W), 0)
    gd = ImageDraw.Draw(handle)
    rrect(gd, 430, 382, 594, 840, 76, fill=255)
    # hanging hole
    hole = Image.new("L", (W, W), 0)
    ImageDraw.Draw(hole).ellipse(R(480, 746, 544, 810), fill=255)
    sil = ImageChops.subtract(ImageChops.lighter(head, handle), hole)

    # --- outline (dilated silhouette) ---
    out_w = 9
    dil = sil.filter(ImageFilter.MaxFilter(2 * (out_w * S) + 1))
    outline = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    outline.paste(OUTLINE + (255,), (0, 0), dil)
    img.alpha_composite(outline)

    # --- metallic gradient fill ---
    ys = [y for y in range(W) if sil.getpixel((512 * S, y)) > 0]
    y0, y1 = (min(ys), max(ys)) if ys else (0, W - 1)
    grad = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    gd2 = ImageDraw.Draw(grad)
    for yy in range(y0, y1 + 1):
        t = (yy - y0) / max(1, y1 - y0)
        if t < 0.30:
            c = mix(pal["top"], pal["hi"], t / 0.30)
        elif t < 0.56:
            c = mix(pal["hi"], pal["mid"], (t - 0.30) / 0.26)
        elif t < 0.82:
            c = mix(pal["mid"], pal["low"], (t - 0.56) / 0.26)
        else:
            c = mix(pal["low"], pal["deep"], (t - 0.82) / 0.18)
        gd2.line([(0, yy), (W, yy)], fill=c + (255,))
    fill = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    fill.paste(grad, (0, 0), sil)
    img.alpha_composite(fill)

    # --- cel shadow on lower-right band ---
    shadow = blank()
    sd = ImageDraw.Draw(shadow)
    # right side of head + right/bottom of handle
    rrect(sd, 560, 150, 730, 860, 90, fill=(36, 12, 82, 70))
    rrect(sd, 440, 700, 600, 880, 80, fill=(30, 10, 72, 60))
    sd.ellipse(R(400, 330, 640, 470), fill=(38, 14, 86, 46))
    shadow.putalpha(ImageChops.multiply(shadow.getchannel("A"), sil))
    img.alpha_composite(shadow)

    # --- glossy top reflection on head & jaws ---
    gloss = blank()
    gl = ImageDraw.Draw(gloss)
    # broad mirror sweep across the head top
    rrect(gl, 338, 118, 686, 208, 40, fill=(255, 255, 255, 135))
    rrect(gl, 356, 130, 560, 170, 18, fill=(255, 255, 255, 220))
    # jaw tips highlights
    rrect(gl, 322, 116, 370, 240, 22, fill=(255, 255, 255, 190))
    rrect(gl, 654, 116, 702, 240, 22, fill=(255, 235, 255, 170))
    # handle long gloss stripe
    rrect(gl, 462, 430, 500, 760, 18, fill=(255, 255, 255, 135))
    rrect(gl, 470, 440, 486, 700, 8, fill=(255, 255, 255, 210))
    # bottom sheen
    gl.ellipse(R(455, 800, 575, 860), fill=(255, 240, 255, 80))
    gloss.putalpha(ImageChops.multiply(gloss.getchannel("A"), sil))
    img.alpha_composite(gloss.filter(ImageFilter.GaussianBlur(1.2 * S)))
    # crisp sharp speculars on top of blur
    sharp = blank()
    sh = ImageDraw.Draw(sharp)
    rrect(sh, 360, 134, 520, 150, 8, fill=(255, 255, 255, 245))
    rrect(sh, 340, 114, 380, 210, 16, fill=(255, 255, 255, 235))
    rrect(sh, 470, 448, 482, 650, 6, fill=(255, 255, 255, 235))
    sharp.putalpha(ImageChops.multiply(sharp.getchannel("A"), sil))
    img.alpha_composite(sharp)

    # --- pink rim light (right/top edge), light purple rim (left) ---
    rim = blank()
    rd = ImageDraw.Draw(rim)
    # derivative edge: silhouette minus silhouette shifted up-left
    shifted = ImageChops.offset(sil, -6 * S, -6 * S)
    edge = ImageChops.subtract(sil, shifted)
    edge = ImageChops.multiply(edge, dil)
    rim.paste(pal["glow"] + (120,), (0, 0), edge)
    img.alpha_composite(rim.filter(ImageFilter.GaussianBlur(1.5 * S)))

    # --- hole inner shadow/ring ---
    hring = blank()
    hr = ImageDraw.Draw(hring)
    hr.ellipse(R(478, 744, 546, 812), outline=(36, 12, 82, 200), width=6 * S)
    hr.arc(R(482, 748, 542, 808), 190, 330, fill=(255, 255, 255, 220), width=4 * S)
    img.alpha_composite(hring)

    # --- cute face (Q version) ---
    if face:
        fc = blank()
        fd = ImageDraw.Draw(fc)
        # eyes: dark ovals with big white highlights
        for ex in (462, 558):
            fd.ellipse(R(ex - 28, 314, ex + 28, 380), fill=(36, 14, 62, 255))
            fd.ellipse(R(ex - 14, 322, ex + 2, 344), fill=(255, 255, 255, 255))
            fd.ellipse(R(ex + 8, 352, ex + 18, 362), fill=(255, 210, 255, 220))
        # blush
        for bx in (418, 602):
            fd.ellipse(R(bx - 24, 378, bx + 24, 410), fill=pal["blush"] + (140,))
        # little smile
        fd.arc(R(490, 374, 534, 414), 20, 160, fill=(36, 14, 62, 255), width=6 * S)
        # tiny fang/cute dot? keep simple
        img.alpha_composite(fc)

    return img


def rotate_cw(img, angle=45):
    return img.rotate(-angle, resample=Image.Resampling.BICUBIC, expand=False)


def add_glints(img, pal):
    """Add 4-point sparkles on/around the rotated head (head ends up top-right)."""
    layer = blank()
    d = ImageDraw.Draw(layer)
    # head top-right after 45° clockwise rotation: approx (760, 250) / upper right
    for cx, cy, r, rot in ((792, 238, 46, 0.18), (716, 176, 24, 0.35), (862, 330, 18, 0.1)):
        star(d, cx * S, cy * S, r * S, color=(255, 255, 255, 255), rot=rot, points=4, inner=0.2)
        # soft glow behind the star
    glow = layer.filter(ImageFilter.GaussianBlur(8 * S))
    img.alpha_composite(glow)
    img.alpha_composite(layer)
    # tiny pink glints
    d2 = ImageDraw.Draw(img)
    for cx, cy, r in ((750, 208, 6), (826, 276, 5), (884, 300, 4)):
        d2.ellipse([(cx - r) * S, (cy - r) * S, (cx + r) * S, (cy + r) * S], fill=(255, 225, 255, 235))


def build(pal, face, tag):
    up = upright(pal, face=face)
    rot = rotate_cw(up, 45)
    # soft drop shadow (pale violet) on white
    canvas = Image.new("RGBA", (U, U), WHITE)
    alpha = rot.getchannel("A")
    sh = Image.new("RGBA", (U, U), (0, 0, 0, 0))
    sh.paste((96, 64, 140, 70), (0, 0), alpha)
    sh = ImageChops.offset(sh, 16 * S, 22 * S).filter(ImageFilter.GaussianBlur(14 * S))
    canvas.alpha_composite(sh)
    canvas.alpha_composite(rot)
    add_glints(canvas, pal)
    out = canvas.resize((N, N), Image.Resampling.LANCZOS).convert("RGB")
    out.save(OUT / f"wrench-{tag}.png", "PNG")
    # sizes / ico for primary later; save 512/256/128/64/48/32/16 for each
    for sz in (512, 256, 128, 64, 48, 32, 16):
        out.resize((sz, sz), Image.Resampling.LANCZOS).save(OUT / f"wrench-{tag}-{sz}.png", "PNG")
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    a = build(PURPLE, True, "q-purple-face")
    b = build(PURPLE, False, "q-purple")
    c = build(SILVER, True, "q-silver-face")
    # primary ico (purple with face)
    a.save(OUT / "wrench-q.ico", format="ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    sheet = Image.new("RGB", (1100, 620), (245, 243, 249))
    sd = ImageDraw.Draw(sheet)
    for i, (im, label) in enumerate(((a, "Q purple + face"), (b, "Q purple"), (c, "Q silver + face"))):
        x = 30 + i * 355
        sheet.paste(im.resize((340, 340), Image.Resampling.LANCZOS), (x, 60))
        sd.rectangle([x - 1, 59, x + 341, 401], outline=(212, 206, 224))
        sd.text((x, 414), label, fill=(54, 42, 72))
    sd.text((30, 480), "Q-style wrench - rotated 45° - glossy top reflection - white background", fill=(80, 68, 100))
    sd.text((30, 516), "purple metal primary; 4-point glints on the head top; hanging hole; optional cute face", fill=(110, 100, 128))
    sheet.save(OUT / "wrench-sheet.png", "PNG")
    print("written", OUT)


if __name__ == "__main__":
    main()

