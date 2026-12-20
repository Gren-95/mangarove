"use strict";
// The settings of what the server does by itself.
/* ---- automation ---- */
const automation = document.getElementById("automation-form");
if (automation) {
  const state = document.getElementById("automation-state");
  const attempt = async (request, done) => {
    state.textContent = "";
    try { await request; state.textContent = done; } catch { state.textContent = tx("js-automation-failed"); }
  };
  automation.addEventListener("submit", (e) => e.preventDefault());
  automation.addEventListener("change", (e) => {
    if (e.target.closest("[data-telegram]")) return; // connecting a bot is not a setting
    const form = new FormData(automation);
    // A time that is being typed is not whole yet; the next change sends it.
    if (!automation.checkValidity()) return;
    automation.saving = attempt(send(at("/api/automation"), {
      ahead: +form.get("ahead"), clean: !!form.get("clean"), notify: !!form.get("notify"), categories: form.getAll("categories").map(Number),
      quiet: !!form.get("quiet"), quiet_from: form.get("quiet_from") ?? "", quiet_to: form.get("quiet_to") ?? "",
      source_checks: +(form.get("source_checks") ?? 1), private_names: !!form.get("private_names"),
      download_new: !!form.get("download_new"), download_new_most: +(form.get("download_new_most") ?? 10),
      limit: +(form.get("limit") ?? 0), at_limit: form.get("at_limit") ?? "stop", anilist: !!form.get("anilist"), mangaupdates: !!form.get("mangaupdates"), read_sync: !!form.get("read_sync"), notes: form.get("notes") ?? "off",
      language: form.get("language") ?? "",
      favourites: !!form.get("favourites"), favourite_ahead: +(form.get("favourite_ahead") ?? 0), favourites_only: !!form.get("favourites_only"),
    }), tx("js-automation-saved"));
    for (const part of automation.querySelectorAll("[data-favourites]")) part.hidden = !form.get("favourites");
  });
  document.getElementById("test-message")?.addEventListener("click", () => attempt(send(at("/api/automation/test"), {}), tx("js-automation-sent-telegram")));
}

/* ---- notifications on this device (Web Push) ---- */
// Asked for only after the switch is tapped, never on opening a page.
const push = document.getElementById("push");
if (push) {
  const [line, toggle, test] = ["push-state", "push-switch", "push-test"].map((id) => document.getElementById(id));
  const key = Uint8Array.from(atob(push.dataset.key.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));
  const isIos = /iPhone|iPad/.test(navigator.userAgent);
  const isInstalled = matchMedia("(display-mode: standalone)").matches || navigator.standalone;
  const subscription = async () => (await navigator.serviceWorker.ready).pushManager.getSubscription();
  const say = (text) => { line.textContent = text; };
  const reply = async (request) => {
    const answer = await request;
    if (!answer.ok) throw new Error((await answer.text()) || `${answer.status}`);
  };
  const post = (url, body) => fetch(url, { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  async function show() {
    if (!("serviceWorker" in navigator) || !("PushManager" in window) || !("Notification" in window)) { // not text
      return say(isIos && !isInstalled ? tx("js-automation-push-ios") : tx("js-automation-push-none"));
    }
    const current = await subscription();
    if (Notification.permission === "denied") {
      toggle.hidden = !current;
      return say(tx("js-automation-push-blocked"));
    }
    toggle.hidden = false;
    toggle.textContent = current ? tx("js-automation-push-switch-off") : tx("js-automation-push-switch-on");
    test.hidden = !current;
    say(current ? tx("js-automation-push-on") : tx("js-automation-push-off"));
  }
  toggle.addEventListener("click", async () => {
    toggle.disabled = true;
    try {
      const current = await subscription();
      if (current) {
        await reply(post(at("/api/push/remove"), { device: current.endpoint }));
        await current.unsubscribe();
      } else {
        if ((await Notification.requestPermission()) !== "granted") return await show();
        const made = await (await navigator.serviceWorker.ready).pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: key });
        try {
          await reply(post(at("/api/push/subscribe"), { endpoint: made.endpoint }));
        } catch (error) {
          await made.unsubscribe();
          throw error;
        }
        // Telling about new chapters is one switch for every way of telling.
        const on = automation?.querySelector("input[name=notify][value='1']");
        if (on && !on.checked) {
          on.checked = true;
          on.dispatchEvent(new Event("change", { bubbles: true }));
          await automation.saving;
        }
      }
      location.reload(); // the list of devices
    } catch (error) {
      say(tx("js-automation-failed-because", { why: error.message }));
    } finally {
      toggle.disabled = false;
    }
  });
  test.addEventListener("click", async () => {
    test.disabled = true;
    try {
      const current = await subscription();
      await reply(post(at("/api/push/test"), { device: current.endpoint }));
      say(tx("js-automation-push-sent"));
    } catch (error) {
      say(tx("js-automation-failed-because", { why: error.message }));
    }
    test.disabled = false;
  });
  document.getElementById("push-devices")?.addEventListener("click", async (e) => {
    const button = e.target.closest("[data-push-remove]");
    if (!button) return;
    button.disabled = true;
    try {
      await reply(post(at("/api/push/remove"), { device: button.dataset.pushRemove }));
      button.closest("li").remove();
    } catch {
      button.disabled = false;
    }
  });
  show().catch(() => say(tx("js-automation-push-none")));
}

/* ---- the secret address of feeds and dashboards ---- */
document.addEventListener("click", async (e) => {
  const copy = e.target.closest("[data-copy]");
  if (copy) {
    try { await navigator.clipboard.writeText(copy.dataset.copy); copy.lastChild.textContent = tx("js-automation-copied"); } catch { copy.previousElementSibling.select(); }
    return;
  }
  const button = e.target.closest("[data-feed-key]");
  if (!button || (button.dataset.confirm && !(await sure(button.dataset.confirm, button.dataset.yes)))) return;
  try {
    await send(at("/api/feeds"), { op: button.dataset.feedKey });
    location.reload();
  } catch {
    notice(tx("js-automation-failed"));
  }
});

/* ---- webhooks ---- */
const hookAnswer = async (body) => {
  const reply = await fetch(at("/api/webhooks"), { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  if (!reply.ok) throw new Error((await reply.text()) || tx("js-automation-failed"));
};
document.getElementById("new-webhook")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const form = new FormData(e.target);
  const error = document.getElementById("new-webhook-error");
  try {
    await hookAnswer({ op: "add", url: form.get("url"), format: form.get("format"), events: form.getAll("events"), categories: form.getAll("categories").map(Number) });
    location.reload();
  } catch (failure) {
    error.textContent = failure.message;
    error.hidden = false;
  }
});
document.getElementById("webhooks")?.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-webhook]");
  if (!button) return;
  const row = button.closest("li");
  const op = button.dataset.webhook;
  if (op === "remove" && !(await sure(tx("js-automation-webhook-remove"), tx("js-automation-webhook-remove-yes")))) return;
  const result = row.querySelector(".webhook-result");
  button.disabled = true;
  try {
    await hookAnswer({ op, id: row.dataset.id });
    if (op !== "test") return location.reload();
    result.textContent = tx("js-automation-webhook-sent");
  } catch (failure) {
    result.textContent = tx("js-automation-webhook-failed", { why: failure.message });
  } finally {
    button.disabled = false;
  }
  result.hidden = false;
});

/* ---- connecting a Telegram bot ---- */
const telegramSetup = document.getElementById("telegram-setup");
if (telegramSetup) {
  const telegram = async (body) => {
    const reply = await fetch(at("/api/telegram"), { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
    if (!reply.ok) throw new Error((await reply.text()) || tx("js-automation-failed"));
  };
  const showError = (failure) => {
    const error = document.getElementById("telegram-error");
    error.textContent = failure.message;
    error.hidden = false;
  };
  const act = (body) => telegram(body).then(() => location.reload(), showError);
  document.getElementById("telegram-check")?.addEventListener("click", () => act({ op: "token", token: document.getElementById("telegram-token").value }));
  document.getElementById("telegram-chat-save")?.addEventListener("click", () => act({ op: "chat", chat: document.getElementById("telegram-chat").value }));
  document.getElementById("telegram-disconnect")?.addEventListener("click", async () => {
    if (await sure(tx("js-automation-telegram-stop"), tx("js-automation-telegram-stop-yes"))) act({ op: "disconnect" });
  });
  // While waiting for Start: look again until it is connected or something went wrong.
  if (telegramSetup.dataset.state === "waiting") {
    const look = setInterval(async () => {
      const state = await fetch(at("/api/telegram")).then((r) => r.json()).catch(() => null);
      if (state && (state.state !== "connecting" || state.problem)) {
        clearInterval(look);
        location.reload();
      }
    }, 2000);
  }
}
