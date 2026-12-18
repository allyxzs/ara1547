#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: a dark banner wall — clauses pinned as red-topped
banners with big days-left numbers, accent #ef4444.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#ef4444"
ACCENT2 = "#f97316"


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


BANNERS = [
    ("HOURS", "Working hours", "-109", "EXPIRED", (127, 29, 29)),
    ("BENEFITS", "Meal allowance", "13", "RENEW NOW", hx(ACCENT)),
    ("UNION", "Contribution window", "28", "RENEW NOW", hx(ACCENT)),
    ("HEALTH", "Health plan", "72", "WATCH", (245, 158, 11)),
    ("WAGES", "Wage adjustment", "133", "ACTIVE", (34, 197, 94)),
    ("STABILITY", "Job stability", "530", "ACTIVE", (34, 197, 94)),
]


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 3, 3))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(18 + int(14 * y / H), 3 + int(4 * y / H), 3 + int(4 * y / H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2) + (40,))
    # top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1547 · Union Rights Notebook", font=font(25, True), fill=(254, 242, 242))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(255, 255, 255) if i == 0 else (254, 202, 202))
    d.text((52, 116), "The banner wall · 3 deadline alerts", font=font(30, True), fill=(254, 242, 242))
    # string the banners hang from
    d.line([(48, 178), (1152, 178)], fill=(254, 202, 202, 150), width=3)
    d.line([(48, 472), (1152, 472)], fill=(254, 202, 202, 110), width=3)
    for i, (theme, title, days, status, col) in enumerate(BANNERS):
        x = 52 + (i % 3) * 372
        y = 178 + (i // 3) * 294 + int(4 * t) * (1 if i % 2 else -1)
        d.rounded_rectangle([x, y, x + 348, y + 262], 18, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
        d.rounded_rectangle([x, y, x + 348, y + 26], 10, fill=col + (235,))
        for px in (x + 26, x + 322):
            d.ellipse([px - 7, y - 7, px + 7, y + 7], fill=(254, 242, 242))
        tw = d.textlength(theme, font=font(17, True))
        d.rounded_rectangle([x + 24, y + 46, x + 52 + tw, y + 78], 16, fill=hx(ACCENT) + (60,))
        d.text((x + 38, y + 52), theme, font=font(17, True), fill=(254, 202, 202))
        d.text((x + 24, y + 92), title, font=font(25, True), fill=(255, 255, 255))
        d.text((x + 24, y + 128), days, font=font(64, True), fill=(255, 255, 255))
        w = d.textlength(days, font=font(64, True))
        d.text((x + 36 + w, y + 168), "days left", font=font(19, True), fill=(252, 165, 165))
        sw = d.textlength(status, font=font(17, True))
        d.rounded_rectangle([x + 24, y + 212, x + 56 + sw, y + 246], 17, fill=col + (255,))
        d.text((x + 40, y + 219), status, font=font(17, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
