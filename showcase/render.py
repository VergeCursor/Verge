"""Original 1080p motion graphics. Run with Python, Pillow, NumPy and FFmpeg on Windows."""

import subprocess
import sys
import wave
from functools import lru_cache
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

TITLE = "iPad USB Control"
OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "showcase-output")
OUT.mkdir(exist_ok=True)
W, H = 1920, 1080
FPS = 30
DURATION = 21


@lru_cache(None)
def font(n, face):
    return ImageFont.truetype("C:/Windows/Fonts/" + face + ".ttf", n)


def txt(d, x, y, s, n, c, f="segoeui", a="lm"):
    d.text((round(x), round(y)), s, fill=c, font=font(n, f), anchor=a)


def box(d, x, y, w, h, r, fill, edge=None, width=1):
    d.rounded_rectangle(
        (round(x), round(y), round(x + w), round(y + h)), r, fill, edge, width
    )


def dot(d, x, y, r, c):
    d.ellipse((x - r, y - r, x + r, y + r), fill=c)


def ease(x):
    x = min(1, max(0, x))
    return x * x * x * (10 + x * (-15 + x * 6))


def slide(t, a, b):
    return ease((t - a) / (b - a))


def line(d, pts, color, width):
    d.line([(int(x), int(y)) for x, y in pts], fill=color, width=width, joint="curve")


paper = "#f6f7f4"
ink = "#131917"
teal = "#00795d"
sea = "#80eac6"
muted = "#58635f"


def label(d, x, y, s, n=32, c=ink, a="lm", strong=False):
    txt(d, x, y, s, n, c, "seguisb" if strong else "segoeui", a)


def pointer(im, x, y, pad=False):
    d = ImageDraw.Draw(im, "RGBA")
    if pad:
        d.ellipse((x - 24, y - 24, x + 24, y + 24), (0, 122, 91, 165), teal, 3)
    else:
        pts = [
            (x + u, y + v)
            for u, v in [
                (0, 0),
                (1, 62),
                (18, 45),
                (31, 71),
                (45, 64),
                (32, 39),
                (56, 39),
                (0, 0),
            ]
        ]
        d.polygon(pts, ink)
        line(d, pts, paper, 3)


def ring(im, x, y, t, inv=False):
    if 0 <= t < 0.43:
        d = ImageDraw.Draw(im, "RGBA")
        u = t / 0.43
        r = 10 + 50 * (1 - (1 - u) ** 3)
        d.ellipse(
            (x - r, y - r, x + r, y + r),
            outline=(*((128, 234, 198) if inv else (0, 121, 93)), round(170 * (1 - u))),
            width=3,
        )


def header(d, dark=False):
    c = paper if dark else ink
    accent = sea if dark else teal
    box(d, 99, 78, 35, 26, 6, None, c, 3)
    box(d, 127, 88, 26, 21, 5, accent)
    label(d, 174, 92, TITLE, 29, c, strong=True)
    label(d, 1820, 92, "Illustrated preview", 24, "#a7b6af" if dark else muted, "rm")


def heading(d, t, start, title, sub, dark=False):
    off = 30 * (1 - slide(t, start, start + 0.5))
    label(d, 960, 228 + off, title, 91, paper if dark else ink, "mm", True)
    label(d, 960, 332 + off, sub, 36, "#a7b6af" if dark else muted, "mm")


def displays(d, offs):
    x = 156 - offs
    y = 470
    # A clean physical silhouette keeps the crossing edge easy to see.
    box(d, x, y, 848, 465, 26, ink)
    box(d, x + 15, y + 15, 818, 435, 14, "#e1e7e3")
    box(d, x - 52, y + 452, 952, 22, 11, ink)
    box(d, x + 341, y + 450, 166, 9, 4, "#aeb9b2")
    x = 1130 + offs
    box(d, x, 470, 624, 474, 38, ink)
    box(d, x + 18, 488, 588, 438, 23, "#d8f6e8")
    box(d, x + 223, 906, 178, 6, 3, ink)
    line(d, [(1004 - offs, 756), (1050, 756), (1087, 756), (1130 + offs, 756)], ink, 5)
    for px in [1004 - offs, 1106 + offs]:
        box(d, px, 749, 24, 15, 4, ink)


def btn(d, x, y, w, s, active=False):
    box(d, x, y, w, 70, 17, ink if active else "#e8ede9")
    label(d, x + w / 2, y + 35, s, 27, paper if active else ink, "mm", True)


def scene(t):
    dark = 9.1 <= t < 13.5
    im = Image.new("RGB", (W, H), ink if dark else paper)
    d = ImageDraw.Draw(im)
    if t < 4.7:
        heading(
            d, t, 0, "Two screens. One pointer.", "Move from Windows to iPad over USB."
        )
        k = round(92 * (1 - slide(t, 0, 0.74)))
        displays(d, k)
        for x, name in [(580 - k, "Windows"), (1442 + k, "iPad")]:
            label(d, x, 697, name, 48, ink, "mm", True)
        u = slide(t, 0.47, 4.04)
        x = 332 + 1192 * u
        y = 759 - 171 * sin(pi * u)
        pointer(im, x, y, x > 1066)
        ring(im, 1066, 596, t - 2.47)
        ring(im, 1524, 759, t - 3.92)
    elif t < 9.1:
        heading(
            d,
            t,
            4.7,
            "Copy here. Paste there.",
            "Share text, links and images in either direction.",
        )
        for i, x in enumerate([177, 1024]):
            box(d, x, 483, 718, 382, 29, "#ffffff", "#d7dfd9", 2)
            label(d, x + 51, 548, ["Windows", "iPad"][i], 27, muted, strong=True)
            line(d, [(x + 48, 601), (x + 670, 601)], "#e4ebe7", 2)
            if i == 0 and t >= 5.34:
                box(
                    d,
                    x + 46,
                    641,
                    int(470 * slide(t, 5.34, 5.59)) + 1,
                    68,
                    5,
                    "#b8efd9",
                )
            if i == 0 or t >= 7.58:
                label(d, x + 54, 672, "Meet at the north pier.", 43, ink)
            elif int(t * 2) % 2:
                box(d, x + 54, 646, 4, 56, 2, teal)
            btn(
                d,
                x + 51,
                753,
                155,
                ["Ctrl + C", "Ctrl + V"][i],
                0 <= t - [5.61, 7.58][i] < 0.43,
            )
        if 5.61 < t < 7.58:
            u = slide(t, 5.61, 7.58)
            x = 457 + 847 * u
            y = 673 - 203 * sin(pi * u)
            box(d, x - 182, y - 37, 364, 74, 37, teal)
            label(d, x, y, "Meet at the north pier.", 30, "white", "mm")
        ring(im, 305, 789, t - 5.61)
        ring(im, 1152, 789, t - 7.58)
        pointer(
            im,
            360 + 847 * slide(t, 6.16, 7.52),
            806 - 32 * sin(pi * slide(t, 6.16, 7.52)),
            t > 6.91,
        )
    elif dark:
        heading(
            d,
            t,
            9.1,
            "Listen to both.",
            "Mix iPad audio with PC sound in your Windows headphones.",
            True,
        )
        for j, y in enumerate([610, 793]):
            label(d, 261, y, ["Windows", "iPad"][j], 32, paper, strong=True)
            for i in range(57):
                v = 0.5 + 0.5 * sin(i * 0.48 + t * 4 + j)
                h = 4 + (13 + 44 * v) * (0.5 + 0.5 * cos(i * 0.29 - t * 6 + j)) * slide(
                    t, 9.1, 9.65
                )
                box(d, 460 + 15 * i, y - h, 7, h * 2, 3, [paper, sea][j])
        # Two signal paths meet at the headphone outline.
        for j, yy in enumerate([610, 793]):
            pts = []
            for i in range(101):
                u = i / 100
                pts.append((1340 + 162 * u, yy + (701 - yy) * ease(u)))
            line(d, pts, "#53645f", 3)
            x, y = pts[int((t * 1.4) % 1 * 100)]
            dot(d, x, y, 6, [paper, sea][j])
        d.arc((1532, 626, 1682, 776), 180, 360, sea, 10)
        for x in [1532, 1652]:
            box(d, x, 696, 30, 66, 11, sea)
    elif t < 17.8:
        label(d, 139, 372, "Make it yours.", 84, ink, strong=True)
        label(d, 143, 514, "Pick an edge.", 45, muted)
        label(d, 143, 578, "Set your scroll speed.", 45, muted)
        btn(d, 144, 708, 113, "F12", True)
        label(d, 282, 742, "Back to Windows", 32)
        x = 931 + int(190 * (1 - slide(t, 13.5, 14.18)))
        y = 273
        box(d, x, y, 820, 559, 34, "white", "#dce2dc", 2)
        label(d, x + 62, y + 78, "iPad position", 36, ink, strong=True)
        for i, s in enumerate(["Left", "Top", "Right", "Bottom"]):
            on = i == (0 if t < 14.97 else 2)
            btn(d, x + 62 + 177 * i, y + 150, 162, s, on)
        for i, s in enumerate(["Cursor speed", "Scroll speed"]):
            yy = y + 323 + i * 108
            u = 0.32 + 0.34 * slide(t, 15.6 + i * 0.68, 16.19 + i * 0.68)
            label(d, x + 62, yy, s, 28)
            box(d, x + 292, yy - 4, 348, 8, 4, "#d9e2dc")
            box(d, x + 292, yy - 4, 348 * u, 8, 4, teal)
            dot(d, x + 292 + 348 * u, yy, 14, teal)
            label(d, x + 757, yy, f"{0.1 + u * 2.9:.1f}×", 28, teal, "rm", True)
        ring(im, x + 497, y + 185, t - 14.97)
        pointer(
            im,
            x
            + 143
            + 354 * slide(t, 14.2, 14.97)
            - 94 * slide(t, 15, 15.57)
            + 118 * slide(t, 15.6, 16.19)
            - 118 * slide(t, 16.2, 16.28)
            + 118 * slide(t, 16.28, 16.87),
            y + 185 + 138 * slide(t, 15, 15.57) + 108 * slide(t, 16.14, 16.32),
        )
    else:
        box(d, 874, 299, 126, 93, 20, None, ink, 8)
        box(d, 965 + int(114 * (1 - slide(t, 17.82, 18.4))), 337, 85, 71, 15, teal)
        label(
            d, 960, 554 + 30 * (1 - slide(t, 17.8, 18.4)), TITLE, 110, ink, "mm", True
        )
        label(d, 960, 686, "Windows and iPad. Connected by USB.", 43, muted, "mm")
        label(
            d,
            960,
            943,
            "Developer Mode required     /     Preview by jisakai",
            26,
            muted,
            "mm",
        )
    if t < 17.8:
        header(d, dark)
    for cut in [4.7, 9.1, 13.5, 17.8]:
        if abs(t - cut) < 0.17:
            u = slide(t, cut - 0.17, cut + 0.17)
            x = round(-W + 2 * W * u)
            d.rectangle((x, 0, x + W, H), fill=teal if cut == 9.1 else paper)
    return im


def effects():
    rate = 48000
    rng = np.random.default_rng(14)
    out = np.zeros((DURATION * rate, 2))

    def fx(at, duration, style, pan=0):
        n = int(rate * duration)
        t = np.arange(n) / rate
        u = t / duration
        z = rng.standard_normal(n)
        if style == "swish":
            f = np.convolve(z, np.hanning(44) / 22, mode="same")
            s = f * np.sin(pi * u) ** 3 * 0.42
            pan = -0.65 + 1.3 * u
        elif style == "tap":
            s = (
                (0.26 * z + 0.6 * np.sin(2 * pi * t * (1100 - 330 * u)))
                * np.exp(-u * 10)
                * np.minimum(1, u * 70)
            )
        else:
            s = (
                (np.sin(2 * pi * t * (98 - 48 * u)) * 0.24 + z * 0.024)
                * np.exp(-u * 5)
                * np.minimum(1, u * 35)
            )
        ix = int(at * rate)
        out[ix : ix + n, 0] += s * np.sqrt((1 - pan) / 2)
        out[ix : ix + n, 1] += s * np.sqrt((1 + pan) / 2)

    for a in [4.7, 9.1, 13.5, 17.8]:
        fx(a - 0.28, 0.56, "swish")
        fx(a, 0.43, "impact")
    for a in [0.06, 2.4, 7.58, 18.22]:
        fx(a, 0.38, "impact")
    for a, p in [
        (3.92, 0.45),
        (5.61, -0.52),
        (5.69, -0.52),
        (7.58, 0.52),
        (7.65, 0.52),
        (14.97, 0.33),
        (16.19, 0.4),
        (16.87, 0.4),
    ]:
        fx(a, 0.086, "tap", p)
    for a in [2.05, 6.12, 15.59, 16.28]:
        fx(a, 0.57, "swish")
    with wave.open(str(OUT / "Interface-SFX.wav"), "wb") as dst:
        dst.setparams((2, 2, rate, 0, "NONE", "NONE"))
        dst.writeframes((np.clip(out, -1, 1) * 29000).astype("<i2").tobytes())


def portrait(t):
    dark = 9.1 <= t < 13.5
    bg = ink if dark else paper
    fg = paper if dark else ink
    sub = "#b3c3bc" if dark else muted
    im = Image.new("RGB", (1080, 1920), bg)
    d = ImageDraw.Draw(im)
    if t < 17.8:
        label(d, 540, 203, TITLE, 36, fg, "mm", True)
        label(d, 540, 1650, "Illustrated preview", 29, sub, "mm")

        def head(title, desc, start):
            off = 32 * (1 - slide(t, start, start + 0.48))
            label(d, 540, 360 + off, title, 73, fg, "mm", True)
            label(d, 540, 469 + off, desc, 35, sub, "mm")

    if t < 4.7:
        head("One pointer.", "Move from Windows to iPad over USB.", 0)
        k = int(80 * (1 - slide(t, 0, 0.68)))
        box(d, 164, 603 - k, 752, 396, 24, ink)
        box(d, 178, 617 - k, 724, 369, 13, "#e1e7e3")
        box(d, 120, 987 - k, 840, 21, 10, ink)
        label(d, 540, 785 - k, "Windows", 48, ink, "mm", True)
        box(d, 250, 1114 + k, 580, 440, 40, ink)
        box(d, 267, 1131 + k, 546, 406, 23, "#d8f6e8")
        box(d, 458, 1515 + k, 164, 6, 3, ink)
        label(d, 540, 1334 + k, "iPad", 48, ink, "mm", True)
        box(d, 536, 1000 - k, 8, 122 + k * 2, 3, ink)
        for y in (1001 - k, 1090 + k):
            box(d, 532, y, 16, 25, 3, ink)
        u = slide(t, 0.5, 4.24)
        x = 348 + 40 * u + 35 * sin(pi * u)
        y = 680 + 765 * u
        pointer(im, x, y, y > 1058)
        ring(im, 403, 1062, t - 2.37)
        ring(im, x, y, t - 3.94)
    elif t < 9.1:
        head("Copy. Paste.", "Share text, links and images both ways.", 4.7)
        for i, y in enumerate([617, 1160]):
            box(d, 130, y, 820, 362, 35, "white", "#d7dfd9", 2)
            label(d, 184, y + 65, ["Windows", "iPad"][i], 34, muted, strong=True)
            line(d, [(184, y + 119), (885, y + 119)], "#d7dfd9", 2)
            if not i and t > 5.34:
                box(d, 183, y + 145, 465 * slide(t, 5.34, 5.59) + 1, 64, 5, "#b8efd9")
            if not i or t >= 7.58:
                label(d, 188, y + 173, "Meet at the north pier.", 43)
            elif int(t * 2) % 2:
                box(d, 184, y + 147, 4, 60, 2, teal)
            btn(
                d,
                185,
                y + 243,
                175,
                ["Ctrl + C", "Ctrl + V"][i],
                0 <= t - [5.61, 7.58][i] < 0.43,
            )
        if 5.61 < t < 7.58:
            u = slide(t, 5.61, 7.58)
            x = 409 + 142 * sin(pi * u)
            y = 790 + 543 * u
            box(d, x - 202, y - 40, 404, 80, 40, teal)
            label(d, x, y, "Meet at the north pier.", 33, "white", "mm")
        pointer(im, 345, 918 + 543 * slide(t, 6.16, 7.52), t > 6.91)
    elif t < 13.5:
        head("Listen to both.", "Mix iPad and PC audio in your headphones.", 9.1)
        for j, y in enumerate([700, 991]):
            label(d, 153, y, ["Windows", "iPad"][j], 35, fg, strong=True)
            for i in range(52):
                v = 0.5 + 0.5 * sin(i * 0.48 + t * 4 + j)
                h = 4 + (13 + 44 * v) * (0.5 + 0.5 * cos(i * 0.29 - t * 6 + j)) * slide(
                    t, 9.1, 9.65
                )
                box(d, 154 + 15 * i, y + 121 - h, 7, 2 * h, 3, [paper, sea][j])
        d.arc((444, 1310, 636, 1502), 180, 360, sea, 12)
        for x in [444, 598]:
            box(d, x, 1390, 38, 85, 12, sea)
        ring(im, 540, 1406, (t - 9.2) % 1, True)
    elif t < 17.8:
        head("Make it yours.", "Choose an edge and set your scroll speed.", 13.5)
        # Frame just the animated control panel. Keep text at native size.
        if t >= 13.68 and t < 17.63:
            panel = scene(t).crop((920, 250, 1770, 860))
            im.paste(panel, (115, 694))
        btn(d, 302, 1435, 136, "F12", True)
        label(d, 474, 1470, "Back to Windows", 34)
    else:
        box(d, 449, 665, 126, 93, 20, None, ink, 8)
        box(d, 540 + int(114 * (1 - slide(t, 17.82, 18.4))), 703, 85, 71, 15, teal)
        label(d, 540, 945, TITLE, 85, ink, "mm", True)
        label(d, 540, 1080, "Windows and iPad. One USB cable.", 40, muted, "mm")
        label(d, 540, 1440, "Developer Mode required", 29, muted, "mm")
        label(d, 540, 1500, "Preview by jisakai", 29, muted, "mm")
    for cut in [4.7, 9.1, 13.5, 17.8]:
        if abs(t - cut) < 0.17:
            x = round(-1080 + 2160 * slide(t, cut - 0.17, cut + 0.17))
            d.rectangle((x, 0, x + 1080, 1920), fill=teal if cut == 9.1 else paper)
    return im


if __name__ == "__main__":
    vertical = "--portrait" in sys.argv
    draw = portrait if vertical else scene
    effects()
    for stamp, name in [
        (2.83, "Handoff"),
        (6.54, "Clipboard"),
        (11.3, "Audio"),
        (16.8, "Settings"),
        (19, "Title"),
    ]:
        draw(stamp).save(OUT / (name + ("-portrait" if vertical else "") + ".png"))
    if "--stills" in sys.argv:
        sys.exit()
    proc = subprocess.Popen(
        [
            "ffmpeg",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-s",
            "1080x1920" if vertical else "1920x1080",
            "-r",
            str(FPS),
            "-i",
            "-",
            "-i",
            str(OUT / "Interface-SFX.wav"),
            "-c:v",
            "libx264",
            "-threads",
            "4",
            "-preset",
            "veryfast",
            "-crf",
            "17",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
            str(OUT / ("Showcase-portrait.mp4" if vertical else "Showcase.mp4")),
        ],
        stdin=subprocess.PIPE,
    )
    for j in range(FPS * DURATION):
        proc.stdin.write(draw(j / FPS).tobytes())
    proc.stdin.close()
    sys.exit(proc.wait())
