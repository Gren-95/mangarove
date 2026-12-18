"""The secret address: the Atom feed of new chapters, the status for dashboards, and the key."""
import json, urllib.error, urllib.request
import xml.etree.ElementTree as ET
from common import *

ATOM = "{http://www.w3.org/2005/Atom}"


def get(url, headers=None):
    try:
        reply = urllib.request.urlopen(urllib.request.Request(url, headers=headers or {}), timeout=10)
        return reply.status, {k.lower(): v for k, v in reply.headers.items()}, reply.read().decode(errors="replace")
    except urllib.error.HTTPError as error:
        return error.code, dict(error.headers), ""


def test(browser):
    g = browser.page()
    g.goto(APP + "/settings#feeds")
    ok("no address until one is made", get(APP + "/feed/" + "0" * 64 + "/updates.xml")[0] == 404)
    g.click("[data-feed-key=new]")
    g.wait_for_selector("[data-copy*='/feed/']")  # other Copy buttons, such as the e-readers' address, are there already
    feed_url = g.locator("[data-copy*='/feed/']").first.get_attribute("data-copy")
    key = feed_url.split("/feed/")[1].split("/")[0]
    ok("an address with a long random key", len(key) == 64)
    shot(g, "settings-feeds")

    status, headers, body = get(APP + f"/feed/{key}/updates.xml")
    root = ET.fromstring(body)
    entries = root.findall(f"{ATOM}entry")
    ok("the feed is Atom, with entries", status == 200 and root.tag == f"{ATOM}feed" and "atom+xml" in headers["content-type"] and len(entries) > 3, len(entries))
    ok("each entry has an id, a title, a time and links", all(e.find(f"{ATOM}id") is not None and e.find(f"{ATOM}updated") is not None
       and e.find(f"{ATOM}link[@rel='alternate']") is not None for e in entries))
    ids = [e.find(f"{ATOM}id").text for e in entries]
    ok("ids do not repeat and stay the same", len(ids) == len(set(ids)) and ids == [e.find(f"{ATOM}id").text for e in ET.fromstring(get(APP + f"/feed/{key}/updates.xml")[2]).findall(f"{ATOM}entry")])
    ok("odd characters are escaped", 'Fish & Chips <Deluxe> "Edition"' in [e.find(f"{ATOM}author/{ATOM}name").text for e in entries])
    grouped = ET.fromstring(get(APP + f"/feed/{key}/updates.xml?group=1")[2]).findall(f"{ATOM}entry")
    ok("chapters of one title can be one entry", 0 < len(grouped) < len(entries), (len(grouped), len(entries)))
    reading = ET.fromstring(get(APP + f"/feed/{key}/updates.xml?category={READING}")[2]).findall(f"{ATOM}entry")
    ok("one category has its own feed", 0 < len(reading) < len(entries))
    ok("a reader that asks again gets 304 when nothing changed", get(APP + f"/feed/{key}/updates.xml", {"If-None-Match": headers["etag"]})[0] == 304 and headers.get("last-modified"))
    cover = entries[0].find(f"{ATOM}content").text.split('src="')[1].split('"')[0]
    path = cover[cover.index("/feed/"):]  # the feed links to PUBLIC_URL, a made-up address here
    ok("covers open with the key", get(APP + path)[0] == 200 and path.startswith(f"/feed/{key}/cover/"))

    status, _, body = get(APP + f"/feed/{key}/status.json")
    data = json.loads(body)
    ok("status has the numbers", status == 200 and data["version"] == 1 and data["titles"] == LIBRARY_SIZE and data["suwayomi"] is True
       and len(data["latest"]) == 5 and {c["name"] for c in data["categories"]} >= {"Reading", "Finished"}, {k: data[k] for k in ("titles", "unread_chapters", "new_today")})
    mock("/__control", {"down": True})
    status, _, body = get(APP + f"/feed/{key}/status.json")
    ok("status still answers when Suwayomi is down, and says so", status == 200 and json.loads(body)["suwayomi"] is False)
    mock("/__control", {"down": False})

    ok("a wrong key opens nothing", get(APP + "/feed/" + "f" * 64 + "/updates.xml")[0] == 404 and get(APP + f"/feed/{key[:-1]}/status.json")[0] == 404)
    ok("the key opens nothing but the feeds", get(APP + f"/feed/{key}/m/{MIXED}")[0] == 404 and get(APP + f"/feed/{key}/../settings")[0] in (404, 200))
    g.click("[data-feed-key=new]")
    agree(g)
    g.wait_for_function(f"!document.querySelector('[data-copy]').dataset.copy.includes('{key}')")
    ok("a new address ends the old one", get(APP + f"/feed/{key}/updates.xml")[0] == 404)
    g.click("[data-feed-key=remove]")
    agree(g)
    g.wait_for_selector("text=Make an address")
    ok("removing it ends the feeds", get(g.evaluate("location.origin") + "/feed/x/updates.xml")[0] == 404)


run(test)
