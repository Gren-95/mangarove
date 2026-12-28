"""Long strip: only a few chapters stay in the page. Chapters far behind leave it without the view
moving, scrolling back brings them again, and the address, page count and read marking keep up;
also in paged reading and while scrolling by itself."""
from common import *

START = MIXED * 10000 + 31  # the first unread chapter, with many after it

# Watches the page: the most chapters it held, and where the page in the middle of the screen was
# just before chapters came or went, just after, and two frames later.
WATCH = """(() => {
  window.changes = []; window.most = 0; window.biggestStep = 0;
  let held = null, last = null;
  const middlePage = () => {
    const mid = innerHeight / 2;
    return [...document.querySelectorAll('.part .page')].find(p => { const r = p.getBoundingClientRect(); return r.top <= mid && r.bottom > mid; });
  };
  const sample = () => {
    const img = middlePage();
    const top = img && img.getBoundingClientRect().top;
    // Frame to frame, the same page moves only as far as scrolling takes it.
    if (img && last && last[0] === img) window.biggestStep = Math.max(window.biggestStep, Math.abs(top - last[1]));
    held = last = img ? [img, top] : null;
    requestAnimationFrame(sample);
  };
  sample();
  new MutationObserver((records) => {
    const nodes = records.flatMap(r => [...r.addedNodes, ...r.removedNodes]);
    if (!nodes.some(n => n.classList && n.classList.contains('part'))) return;
    window.most = Math.max(window.most, document.querySelectorAll('.part').length);
    const removed = records.some(r => r.removedNodes.length), added = records.some(r => r.addedNodes.length);
    if (!held || !held[0].isConnected) return;
    const [img, before] = held;
    const now = img.getBoundingClientRect().top;
    last = null;  // the step across the change is measured here, not as a frame's step
    requestAnimationFrame(() => requestAnimationFrame(() =>
      window.changes.push({ removed, added, before, now, later: img.getBoundingClientRect().top })));
  }).observe(document.getElementById('strip'), { childList: true });
})()"""

IDS = "[...document.querySelectorAll('.part')].map(p => +p.dataset.id)"
CURRENT = "+location.pathname.split('/').pop()"


def still(change):
    return abs(change["now"] - change["before"]) < 1 and abs(change["later"] - change["before"]) < 1


def forward(g):
    """Scrolls into the chapter after the one being read, and waits until the page has settled."""
    current = g.evaluate(CURRENT)
    # Near the end of it, where the next chapter is added
    g.evaluate(f"(() => {{ const p = document.querySelector('.part[data-id=\"{current}\"]'); if (!p.nextElementSibling) scrollBy(0, p.getBoundingClientRect().bottom - 2 * innerHeight) }})()")
    g.wait_for_function(f"!!document.querySelector('.part[data-id=\"{current}\"]')?.nextElementSibling", timeout=15000)
    following = g.evaluate(f"+document.querySelector('.part[data-id=\"{current}\"]').nextElementSibling.dataset.id")
    g.evaluate(f"scrollBy(0, document.querySelector('.part[data-id=\"{following}\"]').getBoundingClientRect().top + 300)")
    g.wait_for_function(f"{CURRENT} === {following}", timeout=10000)
    g.wait_for_timeout(700)  # scrolling rests, then the page is tidied
    return following


def choose(g, name, value):
    g.evaluate("document.documentElement.classList.remove('immersed')")
    g.click("[data-open='settings']")
    g.evaluate("document.querySelectorAll('#settings [role=tabpanel]').forEach(p => p.hidden = false)")
    g.check(f"#settings-form input[name='{name}'][value='{value}']", force=True)
    g.click("#settings [data-close]")
    g.wait_for_timeout(400)


def test(browser):
    g = browser.page(1280, 900)
    g.goto(APP + f"/r/{START}")
    reader_ready(g)
    g.evaluate(WATCH)
    g.mouse.move(640, 450)
    g.mouse.wheel(0, 300)  # a real gesture: only then is reading counted

    # Twenty chapters in a row
    read, counts = [START], []
    for _ in range(20):
        read.append(forward(g))
        counts.append(g.evaluate("document.querySelectorAll('.part').length"))
    ids = g.evaluate(IDS)
    ok("read through twenty chapters", len(read) == 21 and g.evaluate(CURRENT) == read[-1], read[-3:])
    most = g.evaluate("window.most")
    ok("the page never holds more than four chapters", max(counts) <= 4 and most <= 4, (counts, most))
    ok("chapters far behind left the page", START not in ids and ids[0] >= read[-3], ids)
    seen = g.evaluate("window.changes")
    removals = [c for c in seen if c["removed"]]
    ok("chapters were taken out on the way", len(removals) >= 10, len(removals))
    ok("the visible page did not move when one was taken out", all(still(c) for c in removals), [c for c in removals if not still(c)][:3])
    count = g.evaluate("document.getElementById('count').textContent")
    ok("the page count still describes the chapter being read", count.endswith("/ 5"), count)
    toc = g.evaluate(f"document.querySelector('#toc [aria-current]')?.getAttribute('href')")
    ok("the chapter list marks the chapter being read", own(toc) == f"/r/{read[-1]}", toc)
    g.wait_for_timeout(500)
    marked = {e["variables"]["id"] for e in changes("updateChapter") if e["variables"]["p"].get("isRead")}
    ok("every chapter scrolled past is marked read", set(read[:-1]) <= marked, sorted(set(read[:-1]) - marked)[:5])
    images = g.evaluate("document.querySelectorAll('#strip img').length")
    ok("the number of images stays flat", images <= 4 * 5, images)

    # Scrolling back to the start of the oldest chapter in the page brings the one before it again
    before = len(g.evaluate("window.changes"))
    back = []
    for _ in range(4):
        oldest = g.evaluate(IDS)[0]
        wanted = g.evaluate("+document.querySelector('.part').dataset.prev")
        g.evaluate("scrollBy(0, document.querySelector('.part').getBoundingClientRect().top - 100)")
        try:
            g.wait_for_function(f"+document.querySelector('.part').dataset.id === {wanted}", timeout=8000)
        except Exception:
            pass
        g.wait_for_timeout(700)
        back.append((oldest, wanted, g.evaluate(IDS)))
    ok("scrolling back adds the earlier chapters again", all(ids[0] == wanted and ids[1] == oldest for oldest, wanted, ids in back), back)
    ok("and drops those far ahead, so the page still holds four at most", all(len(ids) <= 4 for _, _, ids in back), [len(i) for _, _, i in back])
    ok("the address follows going back", g.evaluate(CURRENT) == back[-1][0], g.evaluate("location.pathname"))
    additions = [c for c in g.evaluate("window.changes")[before:] if c["added"]]
    ok("the visible page did not move when one was added above", additions and all(still(c) for c in additions), [c for c in additions if not still(c)][:3])
    again = [forward(g) for _ in range(3)]
    ok("and reading on adds the next chapters again", again == sorted(again) and len(set(again)) == 3 and again[0] > back[-1][0], again)

    # Paged reading: turning pages through a few chapters
    choose(g, "mode", "single")
    first = g.evaluate(CURRENT)
    before = len(g.evaluate("window.changes"))
    box = g.evaluate("(() => { const b = document.getElementById('strip').getBoundingClientRect(); return [b.left, b.width] })()")
    for _ in range(24):
        g.mouse.click(box[0] + box[1] * 0.15, 450)  # the left side turns forward, reading right to left
        g.wait_for_timeout(350)
    g.wait_for_timeout(600)
    after = g.evaluate(CURRENT)
    ok("paged, turning pages goes on through the chapters", after >= first + 3, (first, after))
    removals = [c for c in g.evaluate("window.changes")[before:] if c["removed"]]
    ok("paged, chapters behind are taken out too", len(removals) >= 2, len(removals))
    ok("paged, the page shown did not move", all(still(c) for c in removals), [c for c in removals if not still(c)][:3])
    top = g.evaluate("(() => { const mid = innerHeight / 2; const p = [...document.querySelectorAll('.page')].find(p => { const r = p.getBoundingClientRect(); return r.top <= mid && r.bottom > mid; }); return p.getBoundingClientRect().top })()")
    ok("paged, a page still fills the screen exactly", abs(top) < 2, top)
    ok("paged, four chapters at most", g.evaluate("window.most") <= 4, g.evaluate(IDS))

    # Scrolling by itself, fast, across a few chapters
    choose(g, "mode", "strip")
    g.evaluate("document.documentElement.dataset.speed = '240'")
    first = g.evaluate(CURRENT)
    before = len(g.evaluate("window.changes"))
    g.evaluate("window.biggestStep = 0; document.getElementById('auto').click()")
    until(g, lambda: g.evaluate(CURRENT) >= first + 3, 40)
    g.evaluate("document.getElementById('auto-stop').click()")
    ok("scrolling by itself goes on through the chapters", g.evaluate(CURRENT) >= first + 3, (first, g.evaluate(CURRENT)))
    removals = [c for c in g.evaluate("window.changes")[before:] if c["removed"]]
    ok("scrolling by itself, chapters behind are taken out", len(removals) >= 2, len(removals))
    calm = all(abs(c["now"] - c["before"]) < 1500 and abs(c["later"] - c["now"]) < 1500 for c in removals)
    ok("scrolling by itself, taking one out moves the view only as far as scrolling does", calm, [c for c in removals][:3])
    step = g.evaluate("window.biggestStep")
    ok("scrolling by itself, the view never jumps", step < 1500, step)
    ok("scrolling by itself, four chapters at most", g.evaluate("window.most") <= 4, g.evaluate(IDS))

    # Reopening lands on the chapter being read
    current = g.evaluate(CURRENT)
    g.reload()
    reader_ready(g)
    ok("reopening opens the chapter being read", g.evaluate(CURRENT) == current and g.evaluate(IDS)[0] == current, g.evaluate(IDS))


run(test)
