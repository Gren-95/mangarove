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
  automation.addEventListener("change", () => {
    const form = new FormData(automation);
    // A time that is being typed is not whole yet; the next change sends it.
    if (!automation.checkValidity()) return;
    attempt(send("/api/automation", {
      ahead: +form.get("ahead"), clean: !!form.get("clean"), notify: !!form.get("notify"), categories: form.getAll("categories").map(Number),
      quiet: !!form.get("quiet"), quiet_from: form.get("quiet_from") ?? "", quiet_to: form.get("quiet_to") ?? "",
      source_checks: +(form.get("source_checks") ?? 1), private_names: !!form.get("private_names"),
      download_new: !!form.get("download_new"), download_new_most: +(form.get("download_new_most") ?? 10),
      limit: +(form.get("limit") ?? 0), at_limit: form.get("at_limit") ?? "stop",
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
