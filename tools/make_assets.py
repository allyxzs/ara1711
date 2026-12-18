#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Hero: three-sport ring (swim sky / bike lime / run rose) mirroring the web UI.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SWIM, BIKE, RUN = (56, 189, 248), (163, 230, 53), (251, 113, 133)


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (3, 13, 23))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(3 + int(6 * y / H), 13 + int(22 * y / H), 23 + int(30 * y / H)))
    d.ellipse([-200, -240, 440, 300], fill=SWIM + (52,))
    d.ellipse([840, 440, 1380, 920], fill=BIKE + (36,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1711 · Triathlon Race Planner", font=font(25, True), fill=(224, 242, 254))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=SWIM if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(8, 47, 73) if i == 0 else (220, 240, 250))
    # ring hero (Iron Coast Half shares: swim 12.1, trans 1.9, bike 50.6, run 35.5)
    cx, cy, r, wdt = 330, 420, 205, 62
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, 28), width=wdt)
    shares = [(SWIM, 12.1), (BIKE, 50.6), (RUN, 35.5)]
    start = -90.0
    grow = 0.55 + 0.45 * t
    for col, share in shares:
        sweep = share * 3.6 * grow
        d.arc([cx - r, cy - r, cx + r, cy + r], start + 2, start + sweep - 2, fill=col, width=wdt)
        start += share * 3.6
    d.text((cx, cy - 42), "5:14:39", font=font(56, True), fill=(255, 255, 255), anchor="ma")
    d.text((cx, cy + 26), "half distance", font=font(24, True), fill=(186, 230, 253), anchor="ma")
    for i, (lab, col) in enumerate([("SWIM", SWIM), ("BIKE", BIKE), ("RUN", RUN)]):
        x = 150 + i * 150
        d.rounded_rectangle([x, 668, x + 132, 712], 22, fill=(255, 255, 255, 18))
        d.text((x + 66, 678), lab, font=font(20, True), fill=col, anchor="ma")
    # side split + nutrition cards
    cards = [("SWIM 0:38:00", "12.1% of total", SWIM), ("BIKE 2:38:49", "50.6% of total", BIKE),
             ("RUN 1:51:50", "35.5% of total", RUN), ("FUEL 75 g/h · 675 ml/h", "14 gels · 5 bottles", (125, 211, 252))]
    for i, (val, sub, col) in enumerate(cards):
        y = 150 + i * 132
        d.rounded_rectangle([650, y, 1152, y + 112], 28, fill=(255, 255, 255, 16), outline=col + (200,), width=2)
        d.text((682, y + 20), val, font=font(34, True), fill=(255, 255, 255))
        d.text((682, y + 66), sub, font=font(21), fill=(165, 216, 245))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
