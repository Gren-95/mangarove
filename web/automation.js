"use strict";
// The settings of what the server does by itself.
/* ---- automation ---- */
const automation = document.getElementById("automation-form");
if (automation) {
  const state = document.getElementById("automation-state");
  const attempt = async (request, done) => {
    state.textContent = "";
    try { await request; state.textContent = done; } catch { state.textContent = "That did not work. Please try again."; }
  };
  automation.addEventListener("submit", (e) => e.preventDefault());
  automation.addEventListener("change", (e) => {
    if (e.target.closest("[data-telegram]")) return; // connecting a bot is not a setting
    const form = new FormData(automation);
    // A time that is being typed is not whole yet; the next change sends it.
    if (!automation.checkValidity()) return;
    attempt(send("/api/automation", {
      ahead: +form.get("ahead"), clean: !!form.get("clean"), notify: !!form.get("notify"), categories: form.getAll("categories").map(Number),
      quiet: !!form.get("quiet"), quiet_from: form.get("quiet_from") ?? "", quiet_to: form.get("quiet_to") ?? "",
      source_checks: +(form.get("source_checks") ?? 1), private_names: !!form.get("private_names"),
      download_new: !!form.get("download_new"), download_new_most: +(form.get("download_new_most") ?? 10),
      limit: +(form.get("limit") ?? 0), at_limit: form.get("at_limit") ?? "stop", anilist: !!form.get("anilist"),
    }), "Saved");
  });
  document.getElementById("test-message")?.addEventListener("click", () => attempt(send("/api/automation/test", {}), "Sent. Check Telegram."));
}

/* ---- the secret address of feeds and dashboards ---- */
document.addEventListener("click", async (e) => {
  const copy = e.target.closest("[data-copy]");
  if (copy) {
    try { await navigator.clipboard.writeText(copy.dataset.copy); copy.lastChild.textContent = "Copied"; } catch { copy.previousElementSibling.select(); }
    return;
  }
  const button = e.target.closest("[data-feed-key]");
  if (!button || (button.dataset.confirm && !confirm(button.dataset.confirm))) return;
  try {
    await send("/api/feeds", { op: button.dataset.feedKey });
    location.reload();
  } catch {
    alert("That did not work. Please try again.");
  }
});

/* ---- webhooks ---- */
const hookAnswer = async (body) => {
  const reply = await fetch("/api/webhooks", { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  if (!reply.ok) throw new Error((await reply.text()) || "That did not work. Please try again.");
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
  if (op === "remove" && !confirm("Remove this webhook?")) return;
  const result = row.querySelector(".webhook-result");
  button.disabled = true;
  try {
    await hookAnswer({ op, id: row.dataset.id });
    if (op !== "test") return location.reload();
    result.textContent = "Sent. The receiver answered.";
  } catch (failure) {
    result.textContent = `It did not arrive: ${failure.message}`;
  } finally {
    button.disabled = false;
  }
  result.hidden = false;
});

/* ---- connecting a Telegram bot ---- */
const telegramSetup = document.getElementById("telegram-setup");
if (telegramSetup) {
  const telegram = async (body) => {
    const reply = await fetch("/api/telegram", { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
    if (!reply.ok) throw new Error((await reply.text()) || "That did not work. Please try again.");
  };
  const showError = (failure) => {
    const error = document.getElementById("telegram-error");
    error.textContent = failure.message;
    error.hidden = false;
  };
  const act = (body) => telegram(body).then(() => location.reload(), showError);
  document.getElementById("telegram-check")?.addEventListener("click", () => act({ op: "token", token: document.getElementById("telegram-token").value }));
  document.getElementById("telegram-chat-save")?.addEventListener("click", () => act({ op: "chat", chat: document.getElementById("telegram-chat").value }));
  document.getElementById("telegram-disconnect")?.addEventListener("click", () => {
    if (confirm("Stop sending messages to Telegram? The bot itself stays as it is.")) act({ op: "disconnect" });
  });
  // While waiting for Start: look again until it is connected or something went wrong.
  if (telegramSetup.dataset.state === "waiting") {
    const look = setInterval(async () => {
      const state = await fetch("/api/telegram").then((r) => r.json()).catch(() => null);
      if (state && (state.state !== "connecting" || state.problem)) {
        clearInterval(look);
        location.reload();
      }
    }, 2000);
  }
}
