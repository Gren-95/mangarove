"use strict";
// Updates: checking for new chapters, and following the check.
/* ---- check for new chapters ---- */
const checking = document.getElementById("check");
let wasRunning = false;
async function pollCheck() {
  let running = wasRunning;
  try {
    const reply = await fetch("/updates/status");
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
  await send("/api/check", { run: button.dataset.check === "run" });
  setTimeout(pollCheck, 500);
};
