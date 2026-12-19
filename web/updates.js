"use strict";
// The number on the app's icon is about these chapters: seen now.
navigator.clearAppBadge?.().catch(() => {});
// Updates: checking for new chapters, and following the check.
/* ---- check for new chapters ---- */
const checking = document.getElementById("check");
let wasRunning = false;
async function pollCheck() {
  let running = wasRunning;
  try {
    const reply = await fetch(at("/updates/status"));
    if (reply.ok) {
      checking.innerHTML = await reply.text();
      running = !!checking.querySelector("[data-running]");
    }
  } catch { /* the next poll retries */ }
  if (wasRunning && !running) return location.reload();
  wasRunning = running;
  if (running) setTimeout(pollCheck, 1500);
}
if (checking?.querySelector("[data-running]")) pollCheck();
actions.check = async (button) => {
  await send(at("/api/check"), { run: button.dataset.check === "run" });
  setTimeout(pollCheck, 500);
};

/* ---- what is checked: Suwayomi's own rules ---- */
const rules = document.getElementById("what-is-checked");
rules?.addEventListener("change", async ({ target }) => {
  const name = target.dataset.rule;
  if (!name) return;
  target.disabled = true;
  try {
    await send(at("/api/check-settings"), { [name]: target.type === "checkbox" ? target.checked : +target.value });
  } catch {
    if (target.type === "checkbox") target.checked = !target.checked;
    notice("That did not work. Please try again.");
  }
  target.disabled = false;
});
actions.checkCategory = async (button) => {
  await send(at("/api/check"), { run: true, categories: [+button.dataset.checkCategory] });
  setTimeout(pollCheck, 500);
};
