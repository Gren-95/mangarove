"""Draws the PNGs of the Mangarove icon. Run assets/logo/make-icons.sh, not this."""
import base64, re
from pathlib import Path
from playwright.sync_api import sync_playwright

LOGO = Path("assets/logo/mangarove.svg").read_text()
FONT = base64.b64encode(Path("assets/fonts/m-plus-2-latin.woff2").read_bytes()).decode()
INDIGO, YELLOW, PAPER, INK = "#171a27", "#f2cf5b", "#f5f4ef", "#1b1d27"


def square(svg: str) -> str:
    """No round corners: iOS and Android cut their own shape."""
    return re.sub(r'(<rect id="tile"[^>]*?) rx="\d+"', r"\1", svg)


def maskable(svg: str) -> str:
    """The picture inside the middle 80 %, which Android keeps whatever shape it cuts."""
    return square(svg).replace('<g id="art">', '<g id="art" transform="translate(256 256) scale(.78) translate(-256 -256)">')


def page(body: str, background: str = "transparent") -> str:
    return f"""<!doctype html><style>@font-face {{ font-family: M; font-weight: 100 900; src: url(data:font/woff2;base64,{FONT}); }}
html, body {{ margin: 0; background: {background}; }} svg {{ display: block; }}</style>{body}"""


def sized(svg: str, size: int) -> str:
    return svg.replace("<svg ", f'<svg width="{size}" height="{size}" ', 1)


def wordmark(ink: str) -> str:
    return page(f"""<div id="shot" style="display: inline-flex; align-items: center; gap: 22px; padding: 8px 12px 8px 8px;
font: 800 76px/1 M, sans-serif; letter-spacing: -.02em; color: {ink}">{sized(LOGO, 104)}Mangarove</div>""")


SOCIAL = page(f"""<div id="shot" style="width: 1280px; height: 640px; box-sizing: border-box; padding: 0 120px; display: flex;
align-items: center; gap: 64px; background: {INDIGO}; color: #eeecf3; font-family: M, sans-serif">
{sized(LOGO, 300).replace('fill="#171a27"', 'fill="#1f2334"', 1)}
<div><div style="font-size: 104px; font-weight: 800; letter-spacing: -.02em; line-height: 1">Mangarove</div>
<div style="margin-top: 24px; font-size: 32px; white-space: nowrap; color: #c9cbd9; line-height: 1.3">A fast web reader for your Suwayomi library</div>
<div style="margin-top: 36px; width: 180px; height: 14px; background: {YELLOW}"></div></div></div>""")

PNGS = [
    ("assets/icon-180.png", page(sized(square(LOGO), 180))),
    ("assets/icon-192.png", page(sized(LOGO, 192))),
    ("assets/icon-512.png", page(sized(LOGO, 512))),
    ("assets/icon-maskable-512.png", page(sized(maskable(LOGO), 512))),
    ("docs/logo/wordmark-dark.png", wordmark("#eeecf3")),
    ("docs/logo/wordmark-light.png", wordmark(INK)),
    ("docs/logo/social-preview.png", SOCIAL),
]

with sync_playwright() as p:
    browser = p.chromium.launch()
    view = browser.new_page(viewport={"width": 1400, "height": 800})
    for path, html in PNGS:
        view.set_content(html)
        view.evaluate("document.fonts.ready")
        shot = view.locator("#shot") if 'id="shot"' in html else view.locator("svg").first
        shot.screenshot(path=path, omit_background=True)
        print(path)
    browser.close()
