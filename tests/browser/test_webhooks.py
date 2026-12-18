"""Webhooks: adding them, the test call with its signature, the forms for Discord, failing and
redirecting receivers, an event from reading, and removing them."""
import hashlib
import hmac
import json
from common import *

SEND = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"


def received(path):
    return [h for h in mock("/__hooks") if h["path"] == path]


def add(g, name, form="json", events=("new_chapters",)):
    g.goto(APP + "/settings#automation")
    g.fill("#new-webhook input[name='url']", f"{MOCK}/__hook/{name}")
    g.select_option("#new-webhook select[name='format']", form)
    for box in g.locator("#new-webhook input[name='events']").all():
        box.set_checked(box.get_attribute("value") in events)
    with g.expect_navigation():
        g.click("#new-webhook button:not([type])")
    return g.locator("#webhooks li").last


def test_call(g, row):
    row.locator("[data-webhook='test']").click()
    g.wait_for_function("(id) => !document.querySelector(`#webhooks li[data-id='${id}'] .webhook-result`).hidden", arg=row.get_attribute("data-id"))
    return row.locator(".webhook-result").inner_text()


def test(browser):
    g = browser.page()
    row = add(g, "ok", events=("new_chapters", "title_finished"))
    text = row.inner_text()
    ok("a webhook is listed with its address shortened and its events", "http://127.0.0.1:" in text and "/…" in text and "New chapters" in text
       and "read to its end" in text and "/__hook/ok" not in g.inner_html("#webhooks"), text)
    ok("a local address gets a second look", "own network" in text)

    # The test call, signed
    ok("Test says it arrived", "Sent" in test_call(g, row))
    calls = received("/__hook/ok")
    ok("the receiver got one call", len(calls) == 1, len(calls))
    call = calls[0]
    secret = row.locator("[data-copy]").get_attribute("data-copy")
    expected = "sha256=" + hmac.new(secret.encode(), f"{call['headers']['x-mangarove-timestamp']}.{call['body']}".encode(), hashlib.sha256).hexdigest()
    ok("it is signed with the webhook's secret", call["headers"]["x-mangarove-signature"] == expected)
    body = json.loads(call["body"])
    ok("the JSON has a version and the event", body["version"] == 1 and body["event"] == "test" and call["headers"]["x-mangarove-event"] == "test", body)

    # Discord gets its own form
    discord = add(g, "discord", "discord")
    test_call(g, discord)
    sent = json.loads(received("/__hook/discord")[0]["body"])
    ok("Discord gets content in its own form", sent.get("username") == "Mangarove" and "reach this address" in sent.get("content", ""), sent)

    # Receivers that fail or send elsewhere
    failing = add(g, "fail")
    ok("a failing receiver is reported", "answered 500" in test_call(g, failing))
    g.reload()
    ok("and the list says since when it fails", "Failing since" in g.locator("#webhooks li").nth(2).inner_text())
    g.locator("#webhooks").scroll_into_view_if_needed()
    shot(g, "webhooks")
    away = add(g, "away")
    ok("a redirect to another host is not followed", "not followed" in test_call(g, away))

    # Wrong addresses
    g.fill("#new-webhook input[name='url']", "ftp://example.com/x")
    g.evaluate("document.querySelector('#new-webhook input[name=url]').type = 'text'")
    g.click("#new-webhook button:not([type])")
    g.wait_for_selector("#new-webhook-error:not([hidden])")
    ok("an address that is not http or https is refused", "http://" in g.inner_text("#new-webhook-error"))

    # Reading a finished title to its end
    first, last = LONG_STRIP * 10000 + 1, LONG_STRIP * 10000 + 3
    g.evaluate(SEND, ["/api/chapters", {"ids": [first, first + 1], "action": "read"}])
    g.evaluate(SEND, ["/api/progress", {"id": last, "page": 2, "read": True}])
    until(g, lambda: any(json.loads(h["body"])["event"] == "title_finished" for h in received("/__hook/ok")), 10)
    finished = [json.loads(h["body"]) for h in received("/__hook/ok") if json.loads(h["body"])["event"] == "title_finished"]
    ok("reading a finished title to its end tells the webhook", finished and finished[0]["titles"][0]["id"] == LONG_STRIP
       and finished[0]["titles"][0]["url"].endswith(f"/m/{LONG_STRIP}"), finished[:1])
    ok("and only webhooks that want it", not any(h["headers"]["x-mangarove-event"] == "title_finished" for h in received("/__hook/discord")))

    # Removing
    count = g.locator("#webhooks li").count()
    with g.expect_navigation():
        g.locator("#webhooks li").first.locator("[data-webhook='remove']").click()
        agree(g)
    ok("a webhook can be removed", g.locator("#webhooks li").count() == count - 1)


run(test)
