"""Notifications on a device (Web Push): asked for only after the switch, refused or given; the
push is signed and carries nothing; one notification per check, naming the title or opening
Updates; devices that are gone are forgotten; only push services may be named.

Browsers under test have no push service, so the page's PushManager and permission answer are
stood in for; the server's pushes go to the Suwayomi stand-in's /push/<device>."""
import base64
from common import *

# localStorage keeps the stand-in's state across reloads: perm, answer, endpoint, sub
STAND_IN = """
(() => {
  const get = (k) => localStorage.getItem(k);
  Object.defineProperty(Notification, "permission", { get: () => get("perm") || "default", configurable: true });
  Notification.requestPermission = async () => { const a = get("answer") || "granted"; localStorage.setItem("perm", a); localStorage.setItem("asked", "1"); return a; };
  const made = (endpoint) => ({ endpoint, unsubscribe: async () => { localStorage.removeItem("sub"); return true; } });
  PushManager.prototype.getSubscription = async function () { return get("sub") ? made(get("sub")) : null; };
  PushManager.prototype.subscribe = async function (options) {
    localStorage.setItem("key-length", String(new Uint8Array(options.applicationServerKey).length));
    localStorage.setItem("sub", get("endpoint"));
    return made(get("endpoint"));
  };
})();
"""


def pushes():
    return mock("/__push")


def claims(push):
    token = push["headers"]["authorization"].split("t=")[1].split(",")[0]
    part = token.split(".")[1]
    return json.loads(base64.urlsafe_b64decode(part + "=" * (-len(part) % 4)))


def latest(g):
    return g.evaluate("fetch('/api/push/latest').then(r => r.json())")


def wait_push(count, limit=20):
    end = time.time() + limit
    while time.time() < end and len(pushes()) < count:
        time.sleep(0.3)
    return pushes()


def state(g):
    g.wait_for_function("!document.getElementById('push-state').textContent.startsWith('Looking')")
    return g.inner_text("#push-state")


def test(browser):
    g = browser.page(workers="allow")
    g.add_init_script(STAND_IN)
    g.goto(APP + "/settings#automation")
    ok("nothing is asked on opening the page", "Off for this device" in state(g) and not g.evaluate("localStorage.getItem('asked')"), state(g))
    ok("it says the push service sees no titles", "carry no titles" in g.inner_text("#push"))

    # Refused
    g.evaluate("localStorage.setItem('answer', 'denied')")
    g.click("#push-switch")
    g.wait_for_function("document.getElementById('push-state').textContent.includes('blocked')")
    ok("refused: it says how to allow them, and nothing is switched on", "browser's settings" in state(g) and not pushes() and g.locator("#push-devices").count() == 0)

    # Given
    g.evaluate(f"localStorage.removeItem('perm'); localStorage.setItem('answer', 'granted'); localStorage.setItem('endpoint', '{MOCK}/push/phone')")
    g.reload()
    with g.expect_navigation():
        g.click("#push-switch")
    ok("given: this device is on, with the server's key", "On for this device" in state(g) and g.evaluate("localStorage.getItem('key-length')") == "65")
    names = g.evaluate("[...document.querySelectorAll('#push-devices li')].map(li => li.textContent)")
    ok("and listed by browser and system", len(names) == 1 and " on Linux" in names[0], names)
    ok("telling about new chapters is switched on with it", g.is_checked("input[name=notify][value='1']"))

    g.click("#push-test")
    sent = wait_push(1)
    ok("a test notification goes out", len(sent) == 1 and sent[0]["path"] == "/push/phone", sent)
    head = sent[0]["headers"]
    ok("signed for that push service, carrying nothing", head["authorization"].startswith("vapid t=") and ", k=" in head["authorization"]
       and head["ttl"] == "86400" and sent[0]["length"] == 0, head)
    found = claims(sent[0])
    ok("the signature names the push service and this site", found["aud"] == MOCK and found["sub"] == "https://new.example" and found["exp"] > time.time(), found)
    ok("the app learns what it was from Mangarove", latest(g)["title"] == "Mangarove")

    # New chapters: one notification per check
    mock("/__control", {"new_chapters": [9, 10, 13]})
    sent = wait_push(2)
    note = latest(g)
    ok("several new titles: one notification, opening Updates", len(sent) == 2 and note["title"] == "3 new chapters" and note["url"] == "/updates" and note["count"] == 3, note)
    ok("naming them", all(name in note["body"] for name in g.evaluate("""Promise.all([9, 10, 13].map(id => fetch('/m/' + id).then(r => r.text())
        .then(t => new DOMParser().parseFromString(t, 'text/html').querySelector('h1').textContent)))""")), note)
    mock("/__control", {"new_chapters": [14]})
    wait_push(3)
    note = latest(g)
    ok("one title: the notification opens it", note["url"] == "/m/14" and note["count"] == 1, note)

    # A device that is gone
    status = g.evaluate(f"""fetch('/api/push/subscribe', {{method: 'POST', headers: {{'content-type': 'application/json', 'x-mangarove': '1'}},
        body: JSON.stringify({{endpoint: '{MOCK}/push/gone-tablet'}})}}).then(r => r.status)""")
    g.reload()
    ok("another device joins the list", status == 204 and g.locator("#push-devices li").count() == 2)
    mock("/__control", {"new_chapters": [15]})
    wait_push(5)
    g.wait_for_timeout(300)
    g.reload()
    ok("a device its push service no longer knows is forgotten", g.locator("#push-devices li").count() == 1 and len([p for p in pushes() if p["path"] == "/push/phone"]) == 4)

    # Only push services
    status = g.evaluate("""fetch('/api/push/subscribe', {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'},
        body: JSON.stringify({endpoint: 'https://evil.example/x'})}).then(r => r.status)""")
    ok("an address that is not a push service is refused", status == 422, status)

    # What the service worker does with a push: its own code, run here with stand-ins for the
    # browser's parts (headless browsers show no notifications).
    seen = g.evaluate("""async () => {
        const code = await (await fetch('/sw.js')).text();
        const on = {}, shown = [], opened = [];
        let badge = null;
        const fake = { addEventListener: (type, handler) => { on[type] = handler; }, location: { origin: location.origin },
            registration: { scope: location.origin + (document.documentElement.dataset.base || '') + '/', showNotification: async (title, options) => { shown.push([title, options.body, options.data.url]); } },
            navigator: { setAppBadge: async (n) => { badge = n; } },
            clients: { matchAll: async () => [], openWindow: async (url) => { opened.push(url); } } };
        new Function('self', code)(fake);
        let done;
        on.push({ waitUntil: (p) => { done = p; } });
        await done;
        on.notificationclick({ notification: { close() {}, data: { url: shown[0][2] } }, waitUntil: (p) => { done = p; } });
        await done;
        return { shown, badge, opened };
    }""")
    ok("a push shows what Mangarove says is new, with the number on the icon", seen["shown"] == [[latest(g)["title"], latest(g)["body"], at("/m/15")]] and seen["badge"] == 1, seen)
    ok("and tapping it opens the title", seen["opened"] == [APP + "/m/15"], seen["opened"])

    # Off again
    with g.expect_navigation():
        g.click("#push-switch")
    ok("switching off takes the device out", "Off for this device" in state(g) and g.locator("#push-devices").count() == 0)


run(test)
