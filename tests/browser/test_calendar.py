"""The calendar: a weekly title expected today and released a week ago, the line on its page,
choosing a category, and the iCalendar feed."""
import datetime
from common import *

SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"


def items(g, day):
    return g.evaluate("(day) => [...document.querySelectorAll(`[data-day='${day}'] .item`)].map(i => [i.className, i.querySelector('a').getAttribute('href').slice((document.documentElement.dataset.base || '').length), i.innerText])", day)


def test(browser):
    g = browser.page()
    g.goto(APP + "/calendar?")
    today = datetime.date.today()
    expected = items(g, today.isoformat())
    ours = [i for i in expected if i[1] == f"/m/{WEEKLY}"]
    weekday = today.strftime("%A")
    ok("a weekly title is expected today, on its weekday", ours and "expected" in ours[0][0] and f"every {weekday}" in ours[0][2], expected)
    ok("a week at a time, with nothing listed under it", g.locator("#coming, #past").count() == 0 and g.locator(".cal-day").count() == 7)
    g.click("a[title='Previous week']")
    g.wait_for_url("**week=-1")
    released = items(g, (today - datetime.timedelta(days=7)).isoformat())
    ok("the week before shows its last chapter a week ago, as out", any(i[1] == f"/m/{WEEKLY}" and "released" in i[0] for i in released), released)
    g.click("text=This week")
    g.wait_for_function("!location.search.includes('week=')")
    g.click("a[title='Next week']")
    g.wait_for_url("**week=1")
    coming = items(g, (today + datetime.timedelta(days=7)).isoformat())
    ok("the next week shows the next chapter expected", any(i[1] == f"/m/{WEEKLY}" and "expected" in i[0] for i in coming), coming)
    for _ in range(10):
        if g.locator("a[title='Next week']").count() == 0:
            break
        g.click("a[title='Next week']")
        g.wait_for_load_state("load")
    ok("it goes as far ahead as the estimates, eight weeks", "week=8" in g.url and g.locator("a[title='Next week']").count() == 0, g.url)
    g.goto(APP + "/calendar?")
    ok("the page says these are estimates", "estimated" in g.text_content("#legend"))
    shot(g, "calendar")
    g.click("[data-open=legend]")
    ok("what the frames of the covers mean opens from a button", g.locator("#legend .cal-swatch").count() == 3 and g.locator("#legend .cal-swatch").first.is_visible())
    g.keyboard.press("Escape")
    wide = browser.page(1920, 1080)
    wide.goto(APP + "/calendar?")
    shot(wide, "calendar-wide")
    wide.context.close()
    g.evaluate("document.documentElement.dataset.theme = 'dark'")
    shot(g, "calendar-dark")
    phone = browser.page(390, 844)
    phone.goto(APP + "/calendar?")
    shown = "[...document.querySelectorAll('.cal-day')].filter(d => d.offsetParent)"
    ok("on a phone, the week starts today and leaves out empty days",
       phone.evaluate(f"{shown}.every(d => (d.querySelector('.item') || d.classList.contains('today')) && !d.classList.contains('past'))"))
    if phone.locator("#cal-earlier").count():
        phone.check("#cal-earlier")
        ok("earlier days of the week open on request", phone.evaluate(f"{shown}.some(d => d.classList.contains('past'))"))
        phone.uncheck("#cal-earlier")
    shot(phone, "calendar-phone")
    g.goto(APP + f"/m/{WEEKLY}")
    ok("the title's page says when the next chapter comes", g.inner_text("#next-chapter") == f"Next chapter: every {weekday}", g.inner_text("#next-chapter"))

    # Only one category, remembered
    g.goto(APP + "/calendar?cat=1")
    ok("another category leaves it out", not any(i[1] == f"/m/{WEEKLY}" for i in items(g, today.isoformat())))
    g.goto(APP + "/calendar")
    ok("and is remembered", not any(i[1] == f"/m/{WEEKLY}" for i in items(g, today.isoformat())) and g.evaluate("document.querySelector('select[data-go]').selectedIndex") > 0)
    g.goto(APP + "/calendar?")

    # The feed for calendar apps
    g.evaluate(SEND, ["/api/feeds", {"op": "new"}])
    g.goto(APP + "/settings#feeds")
    address = g.evaluate("[...document.querySelectorAll('#feeds input[readonly]')].map(i => i.value).find(v => v.endsWith('calendar.ics'))")
    ok("Settings gives the calendar's address", address is not None)
    path = "/feed/" + address.split("/feed/")[1]
    reply = g.evaluate("(url) => fetch(url).then(async r => [r.headers.get('content-type'), await r.text()])", APP + path)
    kind, text = reply
    lines = text.split("\r\n")
    ok("it is an iCalendar file", kind.startswith("text/calendar") and text.startswith("BEGIN:VCALENDAR\r\n") and text.endswith("END:VCALENDAR\r\n"), kind)
    ok("with lines of at most 75 octets", all(len(line.encode()) <= 75 for line in lines))
    unfolded = text.replace("\r\n ", "")
    events = unfolded.split("BEGIN:VEVENT")[1:]
    ours = [e for e in events if f"/m/{WEEKLY}" in e or f"UID:m{WEEKLY}-" in e]
    coming = [e for e in ours if "expected" in e]
    ok("the expected chapter is a whole day event today", coming and f"DTSTART;VALUE=DATE:{today.strftime('%Y%m%d')}" in coming[0], coming[:1])
    number = coming[0].split(f"UID:m{WEEKLY}-c")[1].split("@")[0] if coming else ""
    out = [e for e in ours if "expected" not in e]
    ok("and released ones keep the id of their number", out and any(f"UID:m{WEEKLY}-c{float(number) - 1:g}@" in e or f"UID:m{WEEKLY}-c{float(number) - 1}@" in e for e in out), (number, [e[:120] for e in out[:2]]))
    ok("no reminders", "VALARM" not in text)
    ok("a category that does not exist is refused", status_of(g, APP + path + "?category=999") in (403, 404))


def status_of(g, url):
    return g.evaluate("(url) => fetch(url).then(r => r.status)", url)


run(test)
