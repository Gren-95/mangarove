"""Draws the made-up covers and pages the stand-in serves (tests/mock_suwayomi.py): covers as the
backs of patterned playing cards, and comic pages in screentone. Needs Pillow; run it only to change
them, as the pictures are kept beside it.

    python3 tests/pictures/make.py"""
import math, os, random
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
W, H, S = 320, 480, 3  # drawn three times as large, for smooth edges
COVERS, PAGES = 52, 10

# Ground, pattern on it, pale ink, and the colour of the emblem.
INKS = [
    ("#7a1f2b", "#a83a42", "#f6e3c5", "#e9b44c"), ("#17324d", "#2b5876", "#f1ead7", "#e8785a"), ("#1f4b3e", "#3b7a63", "#f3ecd2", "#e6ab2e"),
    ("#3a2a55", "#64499a", "#f0e4f5", "#f29ec4"), ("#22252f", "#4a4f63", "#f2efe6", "#d9534a"), ("#b4552d", "#d98148", "#fdf0d9", "#2e4a5e"),
    ("#0f5c63", "#2f8f92", "#eef6ec", "#f3c14b"), ("#e8ddc6", "#c9b48d", "#7a1f2b", "#17324d"), ("#8c3a5b", "#bf6286", "#fbe8ec", "#f6cf6b"),
    ("#2d4a22", "#5c7f3c", "#f3f0d8", "#e07a45"), ("#d8e3e6", "#9dbac4", "#1f3f57", "#b8413c"),
]


def star(cx, cy, r, points, inner=.45, turn=-90.0):
    return [(cx + (r if i % 2 == 0 else r * inner) * math.cos(math.radians(turn + i * 180 / points)),
             cy + (r if i % 2 == 0 else r * inner) * math.sin(math.radians(turn + i * 180 / points))) for i in range(points * 2)]


def disc(d, x, y, r, **how):
    d.ellipse((x - r, y - r, x + r, y + r), **how)


def heart(cx, cy, r):
    points = []
    for i in range(80):
        t = i / 80 * 2 * math.pi
        points.append((cx + r / 17 * 16 * math.sin(t) ** 3, cy - r / 17 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))))
    return points


def emblem(d, kind, x, y, r, ink, back):
    """One of thirteen signs, `r` around its middle."""
    line = max(2, int(r * .09))
    if kind == 0:  # heart
        d.polygon(heart(x, y, r), fill=ink)
    elif kind == 1:  # spade
        d.polygon([(px, 2 * y - py - r * .2) for px, py in heart(x, y, r * .92)], fill=ink)
        d.polygon([(x, y), (x + r * .4, y + r), (x - r * .4, y + r)], fill=ink)
    elif kind == 2:  # club
        for ax, ay in ((0, -.45), (-.48, .22), (.48, .22)):
            disc(d, x + ax * r, y + ay * r, r * .43, fill=ink)
        d.polygon([(x, y - r * .2), (x + r * .36, y + r), (x - r * .36, y + r)], fill=ink)
    elif kind == 3:  # diamond
        d.polygon([(x, y - r), (x + r * .72, y), (x, y + r), (x - r * .72, y)], fill=ink)
        d.polygon([(x, y - r * .55), (x + r * .4, y), (x, y + r * .55), (x - r * .4, y)], outline=back, width=line)
    elif kind == 4:  # moon and stars
        disc(d, x, y, r * .9, fill=ink)
        disc(d, x + r * .42, y - r * .16, r * .74, fill=back)
        d.polygon(star(x + r * .42, y - r * .15, r * .3, 5), fill=ink)
    elif kind == 5:  # sun
        d.polygon(star(x, y, r, 12, .68), fill=ink)
        disc(d, x, y, r * .52, fill=back)
        disc(d, x, y, r * .4, fill=ink)
    elif kind == 6:  # fish, head to tail
        d.ellipse((x - r * .95, y - r * .42, x + r * .5, y + r * .42), fill=ink)
        d.polygon([(x + r * .3, y), (x + r, y - r * .5), (x + r * .8, y), (x + r, y + r * .5)], fill=ink)
        disc(d, x - r * .58, y - r * .08, r * .09, fill=back)
        for i in range(3):
            d.arc((x - r * (.5 - i * .26), y - r * .3, x - r * (.15 - i * .26), y + r * .3), -70, 70, fill=back, width=line)
    elif kind == 7:  # crown
        d.polygon([(x - r * .9, y + r * .55), (x - r * .9, y - r * .5), (x - r * .42, y), (x, y - r * .8), (x + r * .42, y), (x + r * .9, y - r * .5), (x + r * .9, y + r * .55)], fill=ink)
        for px, py in ((-.9, -.58), (0, -.88), (.9, -.58)):
            disc(d, x + px * r, y + py * r, r * .13, fill=ink)
        d.line((x - r * .75, y + r * .3, x + r * .75, y + r * .3), fill=back, width=line)
    elif kind == 8:  # cat
        disc(d, x, y + r * .12, r * .74, fill=ink)
        for side in (-1, 1):
            d.polygon([(x + side * r * .7, y - r * .95), (x + side * r * .74, y + r * .1), (x + side * r * .12, y - r * .5)], fill=ink)
            disc(d, x + side * r * .3, y + r * .02, r * .13, fill=back)
            for k in (-.08, .1):
                d.line((x + side * r * .3, y + r * .38, x + side * r * .98, y + r * (.38 + k)), fill=back, width=max(2, line // 2))
        d.polygon([(x - r * .1, y + r * .28), (x + r * .1, y + r * .28), (x, y + r * .4)], fill=back)
    elif kind == 9:  # flower
        for i in range(8):
            a = i * math.pi / 4
            disc(d, x + r * .6 * math.cos(a), y + r * .6 * math.sin(a), r * .33, fill=ink)
        disc(d, x, y, r * .42, fill=back)
        disc(d, x, y, r * .28, fill=ink)
    elif kind == 10:  # eye
        d.polygon([(x - r + 2 * r * i / 40, y - r * .6 * math.sin(math.pi * i / 40)) for i in range(41)] + [(x + r - 2 * r * i / 40, y + r * .6 * math.sin(math.pi * i / 40)) for i in range(41)], fill=ink)
        disc(d, x, y, r * .42, fill=back)
        disc(d, x, y, r * .24, fill=ink)
    elif kind == 11:  # key
        disc(d, x, y - r * .5, r * .42, fill=ink)
        disc(d, x, y - r * .5, r * .19, fill=back)
        d.rectangle((x - r * .1, y - r * .2, x + r * .1, y + r), fill=ink)
        for at in (.5, .8):
            d.rectangle((x, y + r * at, x + r * .42, y + r * (at + .15)), fill=ink)
    else:  # lantern
        d.rectangle((x - r * .3, y - r, x + r * .3, y - r * .8), fill=ink)
        d.ellipse((x - r * .7, y - r * .85, x + r * .7, y + r * .65), fill=ink)
        for k in (.18, .45):
            d.ellipse((x - r * k, y - r * .85, x + r * k, y + r * .65), outline=back, width=max(2, line // 2))
        d.rectangle((x - r * .3, y + r * .55, x + r * .3, y + r * .72), fill=ink)
        d.line((x, y + r * .7, x, y + r), fill=ink, width=line)


def pattern(d, kind, box, ink, pale):
    """Fills the box with one of thirteen patterns."""
    x0, y0, x1, y1 = box
    u = 24 * S
    grid = lambda sx, sy, shift=0: ((x0 + (i - 1) * sx + (shift if j % 2 else 0), y0 + (j - 1) * sy, i, j)
                                    for j in range(int((y1 - y0) / sy) + 3) for i in range(int((x1 - x0) / sx) + 3))
    w = 2 * S
    if kind == 0:  # lattice with dots
        for x, y, *_ in grid(u, u):
            d.line((x, y, x + u, y + u), fill=ink, width=w); d.line((x + u, y, x, y + u), fill=ink, width=w)
            disc(d, x + u / 2, y, 2.5 * S, fill=pale)
    elif kind == 1:  # scales
        for x, y, *_ in grid(u, u / 2, u / 2):
            for k, colour in ((1, ink), (.72, None), (.42, pale)):
                r = u / 2 * k
                d.arc((x - r, y - r, x + r, y + r), 0, 180, fill=colour or ink, width=w if k != .42 else S)
    elif kind == 2:  # harlequin
        for x, y, i, j in grid(u, u * 1.5):
            d.polygon([(x + u / 2, y), (x + u, y + u * .75), (x + u / 2, y + u * 1.5), (x, y + u * .75)], fill=ink)
            disc(d, x + u, y + u * 1.5, 2 * S, fill=pale)
    elif kind == 3:  # stars
        for x, y, i, j in grid(u * 1.1, u * 1.1, u * .55):
            d.polygon(star(x, y, u * .36, 4, .32), fill=ink if (i + j) % 3 else pale)
            disc(d, x + u * .55, y, 1.6 * S, fill=ink)
    elif kind == 4:  # basket weave
        for x, y, i, j in grid(u, u):
            for k in range(4):
                at = u * (k + .5) / 4
                d.line((x + 3 * S, y + at, x + u - 3 * S, y + at) if (i + j) % 2 else (x + at, y + 3 * S, x + at, y + u - 3 * S), fill=ink if k in (0, 3) else pale if k == 1 else ink, width=w)
    elif kind == 5:  # chevrons
        for x, y, i, j in grid(u, u * .5):
            d.line((x, y + u / 2, x + u / 2, y, x + u, y + u / 2), fill=pale if j % 4 == 0 else ink, width=int(2.6 * S))
    elif kind == 6:  # rings
        for x, y, *_ in grid(u, u):
            disc(d, x, y, u * .7, outline=ink, width=w); disc(d, x, y, 2.4 * S, fill=pale)
    elif kind == 7:  # clouds of waves
        for x, y, i, j in grid(u * 1.4, u * .62, u * .7):
            d.line([(x + t * u * 1.4 / 16, y + math.sin(t / 16 * 2 * math.pi) * u * .2) for t in range(17)], fill=pale if j % 3 == 0 else ink, width=int(2.4 * S))
    elif kind == 8:  # hexagons
        r = u * .58
        for x, y, i, j in grid(r * math.sqrt(3), r * 1.5, r * math.sqrt(3) / 2):
            d.polygon([(x + r * math.sin(k * math.pi / 3), y + r * math.cos(k * math.pi / 3)) for k in range(6)], outline=ink, width=w)
            d.polygon([(x + r * .4 * math.sin(k * math.pi / 3), y + r * .4 * math.cos(k * math.pi / 3)) for k in range(6)], fill=ink if (i + 2 * j) % 3 else pale)
    elif kind == 9:  # flowers
        for x, y, i, j in grid(u * 1.15, u, u * .57):
            for k in range(5):
                a = k * 2 * math.pi / 5 - math.pi / 2
                disc(d, x + 6 * S * math.cos(a), y + 6 * S * math.sin(a), 4.2 * S, fill=ink)
            disc(d, x, y, 2.6 * S, fill=pale)
    elif kind == 10:  # checks with crosses
        q = u * .8
        for x, y, i, j in grid(q, q):
            if (i + j) % 2:
                d.rectangle((x, y, x + q, y + q), fill=ink)
            else:
                d.line((x + q * .3, y + q / 2, x + q * .7, y + q / 2), fill=pale, width=w); d.line((x + q / 2, y + q * .3, x + q / 2, y + q * .7), fill=pale, width=w)
    elif kind == 11:  # leaves
        for x, y, i, j in grid(u, u * .9, u / 2):
            turn = 1 if j % 2 else -1
            d.polygon([(x, y - u * .42), (x + turn * u * .3, y - u * .05), (x, y + u * .42), (x - u * .08 * turn, y)], fill=ink)
            d.line((x, y - u * .42, x, y + u * .42), fill=pale, width=S)
    else:  # rays from the middle
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        far = math.hypot(x1 - x0, y1 - y0)
        for k in range(48):
            a, b = math.radians(k * 7.5), math.radians(k * 7.5 + 3.75)
            d.polygon([(cx, cy), (cx + far * math.cos(a), cy + far * math.sin(a)), (cx + far * math.cos(b), cy + far * math.sin(b))], fill=ink)
        for r in range(90, 600, 34):
            for k in range(0, 48, 2):
                a = math.radians(k * 7.5 + 5.6)
                disc(d, cx + r * S / 2 * math.cos(a), cy + r * S / 2 * math.sin(a), 1.5 * S, fill=pale)


def cover(n):
    ground, ink, pale, accent = INKS[(n * 7 + n // 11) % len(INKS)]
    image = Image.new("RGB", (W * S, H * S), ground)
    d = ImageDraw.Draw(image)
    edge = 20 * S
    pattern(d, (n * 5) % 13, (0, 0, W * S, H * S), ink, pale)
    # The frame over the pattern, with a sign in each corner
    d.rectangle((0, 0, W * S, H * S), outline=ground, width=edge)
    d.rounded_rectangle((8 * S, 8 * S, (W - 8) * S, (H - 8) * S), 12 * S, outline=pale, width=2 * S)
    d.rectangle((edge, edge, W * S - edge, H * S - edge), outline=pale, width=3 * S)
    kind, small = (n * 3 + n // 13) % 13, (n % 4)
    corner = 23 * S
    for x in (edge + corner - 6 * S, W * S - edge - corner + 6 * S):
        for y in (edge + corner - 6 * S, H * S - edge - corner + 6 * S):
            disc(d, x, y, corner, fill=ground, outline=pale, width=2 * S)
            emblem(d, small, x, y, 11 * S, accent, ground)
    # The medallion
    cx, cy, shape = W * S / 2, H * S * .46, n % 3
    for grow, fill in ((10, pale), (7, ground), (2, accent), (0, ground)):
        rx, ry = (74 + grow) * S, ((74 if shape == 1 else 98) + grow) * S
        if shape == 0:
            d.ellipse((cx - rx, cy - ry, cx + rx, cy + ry), fill=fill)
        elif shape == 1:
            d.polygon(star(cx, cy, rx * 1.2, 8, .86), fill=fill)
        else:
            d.polygon([(cx, cy - ry * 1.12), (cx + rx * 1.06, cy), (cx, cy + ry * 1.12), (cx - rx * 1.06, cy)], fill=fill)
    emblem(d, kind, cx, cy, (52 if shape != 2 else 42) * S, accent, ground)
    for k in range(5):
        disc(d, cx + (k - 2) * 13 * S, H * S - edge - 24 * S, (3.4 if k == 2 else 2.2) * S, fill=pale)
    return image.resize((W, H), Image.LANCZOS)


PW, PH = 720, 1100


def scene(size, rng, kind):
    """One panel in greys: a sky in screentone and something in front of it."""
    w, h = size
    image = Image.new("L", (w * 2, h * 2), 250)
    d = ImageDraw.Draw(image)
    w, h = w * 2, h * 2
    unit = min(w, h)
    def tone(step, low, high):
        for j, y in enumerate(range(0, h + step, step)):
            r = step * (low + (high - low) * y / h)
            for x in range(-(step // 2) * (j % 2), w + step, step):
                disc(d, x, y, r, fill=120)
    if kind == 0:  # a town at night
        d.rectangle((0, 0, w, h), fill=38)
        for _ in range(60):
            disc(d, rng.random() * w, rng.random() * h * .6, rng.choice((2, 3, 5)), fill=240)
        disc(d, w * .76, h * .27, unit * .15, fill=245); disc(d, w * .72, h * .24, unit * .13, fill=38)
        x = -20
        while x < w:
            bw, top = rng.randint(70, 150), h * rng.uniform(.42, .74)
            shade = rng.choice((70, 96, 120))
            d.rectangle((x, top, x + bw, h), fill=shade)
            if rng.random() < .5:
                d.polygon([(x - 8, top), (x + bw / 2, top - 50), (x + bw + 8, top)], fill=shade)
            for wy in range(int(top) + 26, h, 48):
                for wx in range(int(x) + 16, int(x + bw) - 24, 38):
                    d.rectangle((wx, wy, wx + 18, wy + 24), fill=235 if rng.random() < .55 else 50)
            x += bw + 6
    elif kind == 1:  # speed lines around a sign
        for k in range(110):
            a, reach = rng.random() * 2 * math.pi, unit * rng.uniform(.42, .62)
            cx, cy, wide = w / 2, h / 2, rng.uniform(.004, .02)
            d.polygon([(cx + reach * math.cos(a), cy + reach * math.sin(a)), (cx + 2 * w * math.cos(a - wide), cy + 2 * w * math.sin(a - wide)), (cx + 2 * w * math.cos(a + wide), cy + 2 * w * math.sin(a + wide))], fill=30)
        emblem(d, rng.choice((0, 1, 2, 7, 8)), w / 2, h / 2, unit * .26, 25, 250)
    elif kind == 2:  # hills and the sea
        tone(18, .5, .05)
        disc(d, w * .3, h * .3, unit * .17, fill=252, outline=30, width=5)
        for k, (level, shade) in enumerate(((.55, 190), (.67, 140), (.8, 70))):
            phase = rng.random() * 6
            d.polygon([(0, h)] + [(x, h * (level + .06 * math.sin(x / w * (5 + k * 2) + phase))) for x in range(0, w + 20, 20)] + [(w, h)], fill=shade, outline=25)
        for k in range(5):
            x, y = w * rng.uniform(.45, .95), h * rng.uniform(.1, .4)
            d.arc((x - 26, y, x, y + 18), 200, 350, fill=25, width=5); d.arc((x, y, x + 26, y + 18), 190, 340, fill=25, width=5)
    elif kind == 3:  # a cat at the window
        d.rectangle((0, 0, w, h), fill=205)
        d.rectangle((w * .16, h * .1, w * .84, h * .78), fill=250, outline=30, width=10)
        for k in range(24):
            x = w * rng.uniform(.17, .8); y = h * rng.uniform(.11, .62)
            d.line((x, y, x - 14, y + 50), fill=130, width=4)
        d.line((w / 2, h * .1, w / 2, h * .78), fill=30, width=10); d.line((w * .16, h * .42, w * .84, h * .42), fill=30, width=10)
        d.rectangle((0, h * .78, w, h), fill=90); d.line((0, h * .78, w, h * .78), fill=25, width=8)
        d.ellipse((w * .56, h * .48, w * .56 + unit * .3, h * .83), fill=28)
        emblem(d, 8, w * .56 + unit * .15, h * .45, unit * .15, 28, 245)
    else:  # cards in the air
        tone(20, .08, .46)
        for k in range(5):
            card = Image.new("L", (int(unit * .3), int(unit * .44)), 250)
            c = ImageDraw.Draw(card)
            c.rectangle((0, 0, card.width - 1, card.height - 1), outline=25, width=7)
            emblem(c, k % 4, card.width / 2, card.height / 2, unit * .085, 30, 250)
            mask = Image.new("L", card.size, 255)
            turn = rng.uniform(-40, 40)
            card, mask = card.rotate(turn, expand=True, resample=Image.BICUBIC), mask.rotate(turn, expand=True, resample=Image.BICUBIC)
            image.paste(card, (int(w * (.02 + .19 * k)), int(h * rng.uniform(.05, .5))), mask)
    # Words, as far as they can be seen
    if rng.random() < .75:
        bx, by, bw, bh = w * rng.choice((.05, .56)), h * .05, max(w * .36, 190), max(h * .2, 120)
        bx = min(bx, w - bw - 14)
        d.polygon([(bx + bw * .4, by + bh * .8), (bx + bw * .6, by + bh * .8), (bx + bw * .42, by + bh * 1.35)], fill=252, outline=20)
        d.ellipse((bx, by, bx + bw, by + bh), fill=252, outline=20, width=5)
        d.polygon([(bx + bw * .42, by + bh * .8), (bx + bw * .58, by + bh * .8), (bx + bw * .45, by + bh * 1.2)], fill=252)
        for k in range(3):
            half = bw * (.3, .34, .22)[k] * rng.uniform(.8, 1)
            y = by + bh * (.32 + k * .18)
            d.line((bx + bw / 2 - half, y, bx + bw / 2 + half, y), fill=70, width=7)
    return image.resize(size, Image.LANCZOS)


def page(n):
    """Three tiers with white gutters, running off the edges, so nothing counts as an empty border."""
    rng, gutter = random.Random(n + 3), 14
    image = Image.new("L", (PW, PH), 255)
    kinds = [(n + k * 2 + n // 5) % 5 for k in range(5)]
    tiers = [(0, .3, None), (.3, .64, .58), (.64, 1, .36)]
    if n % 3 == 1:
        tiers = [(0, .36, .42), (.36, .7, None), (.7, 1, .6)]
    elif n % 3 == 2:
        tiers = [(0, .28, .62), (.28, .58, .4), (.58, 1, None)]
    for top, end, split in tiers:
        y0, y1 = int(PH * top) + (gutter if top else 0), int(PH * end)
        cuts = [(0, PW)] if split is None else [(0, int(PW * split)), (int(PW * split) + gutter, PW)]
        for x0, x1 in cuts:
            image.paste(scene((x1 - x0, y1 - y0), rng, kinds.pop()), (x0, y0))
            ImageDraw.Draw(image).rectangle((x0 - 3 if x0 == 0 else x0, y0 - 3 if y0 == 0 else y0, x1 + 3 if x1 == PW else x1 - 1, y1 + 3 if end == 1 else y1 - 1), outline=15, width=3)
    return image


if __name__ == "__main__":
    for n in range(COVERS):
        cover(n).quantize(32, dither=Image.Dither.NONE).save(os.path.join(HERE, f"cover-{n:02}.png"), optimize=True)
    for n in range(PAGES):
        page(n).quantize(12, dither=Image.Dither.NONE).save(os.path.join(HERE, f"page-{n}.png"), optimize=True)
