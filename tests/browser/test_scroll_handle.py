"""On a touch screen, long pages get a handle to drag through them, since the browser's own
scrollbar there is a hairline. It shows while scrolling, moves the page, and goes away after."""
from common import *


def test(browser):
    phone = browser.browser.new_context(viewport={"width": 390, "height": 844}, has_touch=True, **({"is_mobile": True} if BROWSER == "chromium" else {}))
    g = phone.new_page()
    phone.add_cookies([{"name": "mangarove_open_ok", "value": "1", "url": APP}])
    g.goto(APP + f"/m/{MIXED}?order=new&by=source&f=")
    if not g.evaluate("matchMedia('(pointer: coarse)').matches"):
        ok("this browser does not act as a touch screen here, so there is nothing to check", True)
        return
    handle = g.locator(".scroll-handle")
    ok("there is a handle, hidden from screen readers and not shown yet",
       handle.count() == 1 and handle.get_attribute("aria-hidden") == "true" and "shown" not in handle.get_attribute("class"))
    ok("the browser's own scrollbar is hidden, so there is one bar, not two",
       g.evaluate("getComputedStyle(document.documentElement).scrollbarWidth") == "none")
    g.mouse.wheel(0, 400)
    g.wait_for_timeout(300)
    ok("it shows while the page scrolls", "shown" in handle.get_attribute("class"))
    shot(g, "scroll-handle")
    box = handle.bounding_box()
    ok("it is big enough for a thumb", box["width"] >= 44 and box["height"] >= 44, box)
    g.mouse.move(box["x"] + box["width"] / 2, box["y"] + 10)
    g.mouse.down()
    g.mouse.move(box["x"] + box["width"] / 2, 800, steps=8)
    g.mouse.up()
    room = g.evaluate("document.documentElement.scrollHeight - innerHeight")
    ok("dragging it to the bottom goes to the end of the page", g.evaluate("scrollY") >= room - 5, (g.evaluate("scrollY"), room))
    bar = g.evaluate("document.querySelector('nav.fixed.bottom-0').getBoundingClientRect().top")
    ok("it stays above the menu bar", handle.bounding_box()["y"] + handle.bounding_box()["height"] <= bar, (handle.bounding_box(), bar))
    g.wait_for_timeout(2000)
    ok("and goes away after", "shown" not in handle.get_attribute("class"))
    phone.close()

    desk = browser.page()
    desk.goto(APP + f"/m/{MIXED}")
    ok("with a mouse the browser's own scrollbar is enough", desk.locator(".scroll-handle").count() == 0)
    ok("and it is still there", desk.evaluate("getComputedStyle(document.documentElement).scrollbarWidth") != "none")


if __name__ == "__main__":
    run(test)
