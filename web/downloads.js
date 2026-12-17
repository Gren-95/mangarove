"use strict";
// Downloads: the queue as it goes, and freeing space.
const queue = document.querySelector("[data-poll]");
if (queue) {
  setInterval(async () => {
    if (document.hidden) return;
    try {
      const reply = await fetch(queue.dataset.poll);
      if (reply.ok) queue.innerHTML = await reply.text();
    } catch { /* the next poll retries */ }
  }, 2000);
}

actions.do = async (button, row) => {
  await change([+row.dataset.id], button.dataset.do);
  if (button.dataset.do === "cancel") row.remove();
};
actions.prune = async (button, row) => {
  if (!confirm(button.dataset.confirm)) return;
  await send("/api/prune", { manga: row ? +row.dataset.id : null, all: button.dataset.prune === "all" });
  location.reload();
  return "keep";
};
