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
      source_checks: +(form.get("source_checks") ?? 1),
    }), "Saved");
  });
  document.getElementById("test-message")?.addEventListener("click", () => attempt(send("/api/automation/test", {}), "Sent. Check Telegram."));
}
