"""Connecting Telegram from the Automation page, against a stand-in for its API: a wrong token,
a wrong and the right code, a bot used elsewhere, typing the chat in, a blocked bot, and that the
token never shows up in the page."""
from common import *


def setup(g):
    g.goto("about:blank")  # so it is a real load each time, not a jump within the page
    g.goto(APP + "/settings#automation")
    return g.get_attribute("#telegram-setup", "data-state")


def write(text, chat):
    mock("/__telegram", {"text": text, "chat": chat})


def sent():
    return mock("/__telegram")["sent"]


def check(g, token):
    g.fill("#telegram-token", token)
    g.click("#telegram-check")


def test(browser):
    g = browser.page()
    ok("nothing is connected at first", setup(g) == "none" and "@BotFather" in g.inner_text("#telegram-setup"))

    check(g, "123:wrong")
    g.wait_for_selector("#telegram-error:not([hidden])")
    ok("a wrong token is refused, saying where to get it", "did not accept" in g.inner_text("#telegram-error"))

    with g.expect_navigation():
        check(g, "123:good")
    link = g.get_attribute("#telegram-open", "href")
    code = link.split("start=")[1]
    ok("a good token gives a button that opens the bot with a code", link.startswith("https://t.me/mangarove_test_bot?start=") and len(code) >= 12, link)
    ok("and the page waits for Start", g.get_attribute("#telegram-setup", "data-state") == "waiting")
    g.locator("#telegram-setup").scroll_into_view_if_needed()
    shot(g, "telegram-waiting")

    write(f"/start {'0' * len(code)}", {"id": 42, "first_name": "Someone", "type": "private"})
    g.wait_for_timeout(4500)
    ok("a wrong code connects nothing", g.get_attribute("#telegram-setup", "data-state") == "waiting" and not sent())

    with g.expect_navigation(timeout=15000):
        write(f"/start {code}", {"id": 7, "first_name": "Reader", "type": "private"})
    ok("the right code connects that chat", "@mangarove_test_bot sends messages to Reader" in g.inner_text("#telegram-connected"))
    ok("with a welcome message there", sent() and sent()[-1]["chat_id"] == "7" and "connected" in sent()[-1]["text"], sent())
    ok("the token is not in the page, only its end", "123:good" not in g.content() and "…good" in g.inner_text("#telegram-connected"))
    ok("messages can be switched on now", g.locator("input[name='notify']").count() == 2)

    status = g.evaluate("fetch('/api/automation/test', {method: 'POST', headers: {'x-mangarove': '1'}}).then(r => r.status)")
    ok("a test message arrives", status in (200, 204) and "can reach you" in sent()[-1]["text"], status)

    # Telegram refuses for good: the page says so
    mock("/__telegram", {"blocked": True})
    g.evaluate("fetch('/api/automation/test', {method: 'POST', headers: {'x-mangarove': '1'}})")
    g.wait_for_timeout(500)
    setup(g)
    ok("a blocked bot is shown on the page", "blocked" in g.inner_text("#telegram-refused"))
    mock("/__telegram", {"blocked": False})

    with g.expect_navigation():
        g.click("#telegram-disconnect")
        agree(g)
    ok("disconnecting forgets the bot", g.get_attribute("#telegram-setup", "data-state") == "none")

    # A bot that hands its messages to a webhook: type the chat in
    with g.expect_navigation():
        check(g, "123:hooked")
    ok("a bot with a webhook says why, and asks for the chat", "webhook" in g.inner_text("#telegram-problem") and g.locator("#telegram-chat").count() == 1)
    g.fill("#telegram-chat", "not a chat")
    g.click("#telegram-chat-save")
    g.wait_for_selector("#telegram-error:not([hidden])")
    ok("a chat ID that is not one is refused", "number" in g.inner_text("#telegram-error"))
    g.fill("#telegram-chat", "-100123")
    with g.expect_navigation():
        g.click("#telegram-chat-save")
    ok("a typed chat connects", "sends messages to -100123" in g.inner_text("#telegram-connected") and sent()[-1]["chat_id"] == "-100123")
    with g.expect_navigation():
        g.click("#telegram-disconnect")
        agree(g)

    # A bot that another program reads
    with g.expect_navigation():
        check(g, "123:busy")
    if g.get_attribute("#telegram-setup", "data-state") == "waiting":
        g.wait_for_selector("#telegram-problem", timeout=15000)
    ok("a bot read elsewhere says so", "Another program" in g.inner_text("#telegram-problem"))


run(test)
