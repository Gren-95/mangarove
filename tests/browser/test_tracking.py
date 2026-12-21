"""Trackers, against made-up ones in the stand-in (Tracklist signs in through its site, Readlog with
a name and password): signing in, finding and linking a title (never without asking), reading
forward, rereading an old chapter, a tracker that does not answer, an expired sign in, taking
over a tracker's progress, changing a link, moving a title and unlinking."""
from common import *
from urllib.parse import parse_qs, quote, urlparse

SEND = "([url, body]) => fetch((document.documentElement.dataset.base || '') + url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"
REMOTE = "1002"  # Tracklist's number for title 2 (MIXED), whose chapters are read up to 30
COPY_OF_10 = 60   # the same title as 10 in the other source, to move to


def trackers():
    return mock("/__trackers")


def sent(chapter):
    return [1, REMOTE, chapter] in trackers()["sent"]


def wait_for(check, limit=15.0):
    end = time.time() + limit
    while time.time() < end and not check():
        time.sleep(0.4)
    return check()


def read(g, chapter, page=4):
    g.evaluate(SEND, ["/api/progress", {"id": MIXED * 10000 + chapter, "page": page, "read": True}])


def open_tracking(g, manga=MIXED):
    g.goto(APP + f"/m/{manga}")
    g.click("#tab-other")
    g.wait_for_function("document.querySelector('#tracking') && !document.querySelector('#tracking').textContent.includes('Loading')")
    return g.text_content("#tracking") or ""


def settings_text(g):
    g.goto(APP + "/settings#trackers")
    return g.text_content("#trackers") or ""


def test(browser):
    g = browser.page()

    # Signing in
    text = settings_text(g)
    ok("Settings lists the trackers, none signed in", "Tracklist" in text and "Readlog" in text and text.count("Not signed in") == 2, text)
    text = open_tracking(g)
    ok("a title says where to sign in first", "Settings, under Trackers" in text and g.locator("#tracking [data-track-op=search]").count() == 0, text)

    settings_text(g)
    form = g.locator("#trackers li[data-name=Readlog] form")
    form.locator("[name=username]").fill("reader")
    form.locator("[name=password]").fill("wrong")
    form.locator("button").click()
    g.wait_for_selector("#ask[open]")
    ok("a wrong password is refused, plainly", "did not accept the name or password" in g.text_content("#ask-text"), g.text_content("#ask-text"))
    g.click("#ask-yes")
    form.locator("[name=password]").fill("secret")
    with g.expect_navigation():
        form.locator("button").click()
    text = g.text_content("#trackers")
    ok("the right one signs in", "Signed in" in g.text_content("#trackers li[data-name=Readlog]") and 'value="secret"' not in g.content(), text)

    # Through the site: the tracker sends the browser back through Suwayomi's page with the sign in
    asked = {}

    def tracklist(route):
        url = route.request.url
        state = parse_qs(urlparse(url).query)["state"][0]
        asked["state"] = json.loads(state)
        route.fulfill(status=302, headers={"location": f"{asked['state']['redirectUrl']}?state={quote(state)}&access_token=good"})
    g.route("https://tracklist.example/**", tracklist)
    g.click("#trackers li[data-name=Tracklist] [data-tracker-auth]")
    g.wait_for_url("**/settings#trackers")
    ok("the site is asked to come back to Mangarove", asked.get("state", {}).get("redirectUrl", "").endswith(at("/trackers/signed-in")) and asked["state"]["trackerId"] == 1, asked)
    text = g.text_content("#trackers")
    ok("and back from it, it is signed in", text.count("Signed in") == 2 and "access_token" not in g.content(), text)
    # A link from elsewhere with a sign in of someone else's: not started in this tab, so refused.
    with g.expect_navigation():
        g.click("#trackers li[data-name=Tracklist] [data-tracker-logout]")
    before = len(changes("loginTrackerOAuth") or [])
    foreign = quote(json.dumps({"redirectUrl": APP + "/trackers/signed-in", "trackerId": 1}))
    g.goto(APP + f"/trackers/signed-in?state={foreign}&access_token=theirs")
    g.wait_for_function("document.getElementById('tracker-callback').textContent.includes('not started')")
    ok("a sign in that was not started here is refused", len(changes("loginTrackerOAuth") or []) == before, changes()[-2:])
    g.goto(APP + "/settings#trackers")
    unfold(g)
    g.click("#trackers li[data-name=Tracklist] [data-tracker-auth]")
    g.wait_for_url("**/settings#trackers")

    # Finding and linking
    open_tracking(g)
    ok("a title offers both", g.locator("#tracking [data-track-op=search]").count() == 2)
    g.click("#tracking [data-track-op=search][data-tracker='1']")
    g.wait_for_selector("#track-search li")
    best = g.locator("#track-search li[data-best]")
    ok("the best match is the same name, not the novel listed first",
       best.count() == 1 and "(Novel)" not in best.text_content() and "(Novel)" in g.locator("#track-search li").first.text_content(), g.text_content("#track-search"))
    ok("nothing is linked before choosing", trackers()["tracks"] == [])
    best.locator("[data-track-op=bind]").click()
    g.wait_for_selector("#tracking [data-record]")
    summary = g.text_content("#tracking [data-track-summary]")
    ok("linked, with what was read so far sent", "Reading, chapter 30 of 90" in summary and sent(30), (summary, trackers()["sent"]))

    # Reading forward, and rereading
    read(g, 31)
    ok("finishing the next chapter moves the tracker forward", wait_for(lambda: sent(31)), trackers()["sent"])
    count = len(trackers()["sent"])
    read(g, 5)
    time.sleep(3)
    ok("rereading an old chapter sends nothing", len(trackers()["sent"]) == count, trackers()["sent"])

    # A tracker that does not answer: reading goes on, the page says so, and it is sent later
    mock("/__trackers", {"down": [1]})
    read(g, 32)
    time.sleep(3)
    text = open_tracking(g)
    ok("while Tracklist is down, the page says what did not get there", "Read here up to chapter 32, but Tracklist did not take it yet" in text and not sent(32), text)
    mock("/__trackers", {"down": []})
    ok("once it answers, it is sent by itself", wait_for(lambda: sent(32)), trackers()["sent"])
    text = open_tracking(g)
    ok("and the page no longer says so", "did not take it" not in text and "chapter 32 of 90" in text, text)

    # An expired sign in
    mock("/__trackers", {"expire": 1})
    read(g, 33)
    time.sleep(3)
    text = open_tracking(g)
    ok("an expired sign in is shown on the title", "The sign in to Tracklist has expired" in text and not sent(33), text)
    text = settings_text(g)
    ok("and in Settings, with a way to sign in again",
       "The sign in has expired" in text and g.locator("#trackers li[data-name=Tracklist] [data-tracker-auth]").count() == 1, text)
    mock("/__trackers", {"login": 1})
    ok("signed in again, what waited is sent", wait_for(lambda: sent(33)), trackers()["sent"])

    # Taking over a tracker's progress
    mock("/__trackers", {"remote": {f"1:{REMOTE}": {"lastChapterRead": 40}}})
    open_tracking(g)
    g.click("#tracking details summary")
    g.click("#tracking [data-track-op=refresh]")
    g.wait_for_selector("#tracking [data-track-op=take]")
    what = g.get_attribute("#tracking [data-track-op=take]", "data-what")
    ok("read again, Tracklist is further, and says which chapters it would mark", what == "Marks 7 chapters read here, chapters 34 to 40.", what)
    g.click("#tracking [data-track-op=take]")
    agree(g)
    g.wait_for_function("!document.querySelector('#tracking [data-track-op=take]')")
    g.goto(APP + f"/m/{MIXED}")
    marked = g.evaluate("[34, 40, 41].map(n => document.querySelector(`li.chapter[data-number='${n}']`)?.hasAttribute('data-read'))")
    ok("chapters 34 to 40 are read here, 41 not", marked == [True, True, False], marked)

    # Changing a link
    open_tracking(g)
    g.click("#tracking details summary")
    g.select_option("#tracking [name=status]", label="On hold")
    g.select_option("#tracking [name=score]", "8")
    g.click("#tracking [data-track-update] button:not([type])")
    g.wait_for_function("document.querySelector('#tracking [data-track-summary]')?.textContent.includes('On hold')")
    summary = g.text_content("#tracking [data-track-summary]")
    remote = trackers()["remote"][f"1:{REMOTE}"]
    ok("status and score change there", "On hold, chapter 40 of 90, score 8" in summary and remote["status"] == 3 and remote["score"] == "8", (summary, remote))

    # Moving a title keeps its links
    open_tracking(g, 10)
    g.click("#tracking [data-track-op=search][data-tracker='2']")
    g.wait_for_selector("#track-search li[data-best]")
    g.click("#track-search li[data-best] [data-track-op=bind]")
    g.wait_for_selector("#tracking [data-record]")
    ok("a title is moved", g.evaluate(SEND, ["/api/move", {"from": 10, "to": COPY_OF_10}]) in (200, 204))
    links = [(t["mangaId"], t["trackerId"]) for t in trackers()["tracks"]]
    ok("its link to Readlog comes along", (COPY_OF_10, 2) in links, links)

    # Unlinking, and removing it there too
    open_tracking(g)
    g.click("#tracking details summary")
    g.click("#tracking [data-track-op=unbind]")
    agree(g)
    agree(g)
    g.wait_for_function("!document.querySelector('#tracking [data-record]')")
    ok("unlinked, and removed from the list on Tracklist",
       not any(t["mangaId"] == MIXED for t in trackers()["tracks"]) and f"1:{REMOTE}" not in trackers()["remote"], trackers()["tracks"])

    # Signing out
    settings_text(g)
    unfold(g)
    with g.expect_navigation():
        g.click("#trackers li[data-name=Readlog] [data-tracker-logout]")
    ok("signing out", "Not signed in" in g.text_content("#trackers li[data-name=Readlog]"))


if __name__ == "__main__":
    run(test)
