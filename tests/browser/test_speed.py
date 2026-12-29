"""The speed budget: being fast is the point of Mangarove. Sizes of scripts and styles, time to
build pages, requests per page, a library of 2,000 titles, a title with 1,200 chapters, scrolling
very tall pages, and the server's memory while it makes small images. A figure over its limit
fails the test, so a change that makes Mangarove clearly slower or larger is noticed.

Each figure is printed next to the last release's (tests/speed-baseline.json). The figures of this
run are written to tests/speed-latest-<browser>.json; a release copies them into the baseline."""
import re, statistics, urllib.request
from concurrent.futures import ThreadPoolExecutor
from common import *

# name: (limit, unit, what). Times are for the test machine, with room for a busy one.
LIMITS = {
    # 50 since 0.36: the accent colour and the scroll handle for phones added about 1 kB.
    # 51 since 0.43: the line about background work in the menu.
    # 53 since 0.46: browsing page after page, warming titles, and the library filter.
    # 54 since 0.48: a page shown again asks the server whether it is out of date.
    # 56 since 0.57: pages kept as they last were, and opened again once the server answers.
    # 57 since 0.59: tap to scroll.
    # 58 since 0.62: the latest titles of every source, and leaving sources out of them.
    # 60 since 0.65: settings that open as pages, and categories put in order by dragging.
    # 61 since 0.66: spinners on buttons, on slow pages and in the reader.
    # 65 since 0.67: finding by name, swiping and pulling, pages that fade into each other.
    # 67 since 0.69: themes as large as the screen, and leaving sources for adults out everywhere.
    "scripts_kb": (67, "kB", "every script, compressed"),
    # 13.5 since 0.49: browse switches, the hide button on results, Back to top.
    # 14 since 0.58: parts of pages that fold into a line, and the reader's title drawn with its bar.
    # 15 since 0.63: the title page with depth: backdrop, book, panels.
    # 16 since 0.64: the filters of every page in one design.
    # 17 since 0.65: lists, rows and menus in one look.
    # 18 since 0.67: rows that are swiped.
    # 20 since 0.68: a choice of patterns behind the pages.
    # 21 since 0.69: two themes, and their previews.
    # 22 since 0.70.1: the drawn scene in About.
    "styles_kb": (22, "kB", "the style sheet, compressed"),
    "library_ms": (30, "ms", "the library page, built on the server"),
    "title_ms": (60, "ms", "a title with 1,200 chapters"),
    "reader_ms": (30, "ms", "a chapter in the reader"),
    "updates_ms": (30, "ms", "the updates page"),
    "stats_ms": (40, "ms", "the statistics"),
    "library_requests": (12, "", "requests when the library opens, besides covers"),
    "big_library_kb": (40, "kB", "a library of 2,000 titles, the HTML compressed"),
    "big_library_raw_kb": (1000, "kB", "the same, uncompressed"),
    "big_library_ms": (40, "ms", "the same, built on the server"),
    "slow_frames_pct": (10, "%", "frames over 50 ms while scrolling very tall pages"),
    "memory_peak_mb": (200, "MB", "the server's memory after making small images of tall pages"),
}


def fetch(path, compressed=False):
    request = urllib.request.Request(APP + path, headers={"accept-encoding": "br, gzip"} if compressed else {})
    start = time.perf_counter()
    with urllib.request.urlopen(request, timeout=60) as reply:
        body = reply.read()
    return body, (time.perf_counter() - start) * 1000


def build_ms(path):
    """The median of five warm requests: the server's time, not the first fetch from Suwayomi."""
    fetch(path)
    return round(statistics.median(fetch(path)[1] for _ in range(5)))


def test(browser):
    figures = {}
    pages = ["/", f"/m/{MIXED}", f"/r/{MIXED * 10000 + 3}", "/settings", "/updates", "/stats", "/browse"]
    found = set()
    for path in pages:
        found |= set(re.findall(r'/static/[\w.-]+\.(?:js|css)\b(?:\?v=\w+)?', fetch(path)[0].decode()))
    scripts = [p for p in found if ".js" in p] + ["/sw.js"]
    figures["scripts_kb"] = round(sum(len(fetch(p, True)[0]) for p in scripts) / 1024, 1)
    figures["styles_kb"] = round(sum(len(fetch(p, True)[0]) for p in found if ".css" in p) / 1024, 1)
    figures["library_ms"] = build_ms("/?sort=title")
    figures["title_ms"] = build_ms(f"/m/{BIG}")
    figures["reader_ms"] = build_ms(f"/r/{MIXED * 10000 + 3}")
    figures["updates_ms"] = build_ms("/updates")
    figures["stats_ms"] = build_ms("/stats")

    g = browser.page()
    requests = []
    g.on("request", lambda r: requests.append(r.url))
    g.goto(APP + "/?sort=title")
    g.wait_for_load_state("networkidle")
    figures["library_requests"] = len([u for u in requests if "/cover/" not in u])

    # Very tall pages: how smoothly they scroll
    g.goto(APP + f"/r/{LONG_STRIP * 10000 + 1}")
    reader_ready(g)
    g.wait_for_timeout(1500)
    deltas = g.evaluate("""() => new Promise(done => {
        const deltas = []; let last = performance.now(); const end = last + 4000;
        const step = (now) => { deltas.push(now - last); last = now; scrollBy(0, 60); now < end ? requestAnimationFrame(step) : done(deltas); };
        requestAnimationFrame(step);
    })""")
    figures["slow_frames_pct"] = round(100 * sum(d > 50 for d in deltas[5:]) / max(1, len(deltas) - 5), 1)

    # Small images of tall pages, several at once, as a reader scrolling on a phone asks for them
    pictures = [f"/img/{LONG_STRIP}/{order}/{page}?c={LONG_STRIP * 10000 + order}&q={q}" for order in (1, 2, 3) for page in range(3) for q in ("low", "medium")]
    with ThreadPoolExecutor(6) as pool:
        sizes = list(pool.map(lambda p: len(fetch(p)[0]), pictures))
    ok("small images were made", all(sizes), sizes)
    figures["memory_peak_mb"] = json.loads(fetch("/status")[0])["memory_peak_mb"]

    # A library of 2,000 titles
    mock("/__control", {"many_titles": 2000 - LIBRARY_SIZE})
    g.evaluate(f"fetch('/api/note', {{method: 'POST', headers: {{'content-type': 'application/json', 'x-mangarove': '1'}}, body: JSON.stringify({{id: {SPARE}, note: ''}})}})")
    until(g, lambda: b"Extra title 1959" in fetch("/?sort=title")[0], 60)
    body = fetch("/?sort=title", True)[0]
    figures["big_library_kb"] = round(len(body) / 1024, 1)
    figures["big_library_raw_kb"] = round(len(fetch("/?sort=title")[0]) / 1024, 1)
    figures["big_library_ms"] = build_ms("/?sort=title")
    ok("the big library lists every title", fetch("/?sort=title")[0].count(b'class="card"') == 2000)

    baseline = {}
    try:
        baseline = json.load(open("/t/speed-baseline.json"))
    except (OSError, ValueError):
        pass
    before = baseline.get("figures", {}).get(BROWSER, {})
    print(f"  {'':18} {'now':>8} {baseline.get('release', 'before'):>8} {'limit':>8}")
    for name, (limit, unit, what) in LIMITS.items():
        value = figures[name]
        print(f"  {name:18} {value:>8} {before.get(name, '-'):>8} {limit:>8} {unit:3} {what}")
    for name, (limit, unit, what) in LIMITS.items():
        ok(f"{what}: {figures[name]} {unit}, at most {limit}", figures[name] <= limit)
    with open(f"/t/speed-latest-{BROWSER}.json", "w") as out:
        json.dump(figures, out, indent=1)


run(test)
