"use strict";
// Downloads: the queue as it goes, and freeing space.
const queue = document.querySelector("[data-poll]");
let dragging = null;
const unfolded = new Set(); // titles whose chapters are shown
const unfold = () => {
  for (const title of queue.querySelectorAll("[data-manga]")) {
    const isOpen = unfolded.has(title.dataset.manga);
    title.querySelector("ul").hidden = !isOpen;
    title.querySelector("[aria-expanded]").setAttribute("aria-expanded", isOpen);
  }
};
const reloadQueue = async () => {
  try {
    const reply = await fetch(queue.dataset.poll);
    if (!reply.ok) return;
    queue.innerHTML = await reply.text();
    unfold();
  } catch { /* the next poll retries */ }
};
// Never while a row is dragged: it would vanish from under the pointer.
if (queue) setInterval(() => { if (!document.hidden && !dragging) reloadQueue(); }, 2000);

/* ---- the queue: pause, clear, order, try again ---- */
const queueChange = (body) => send(at("/api/downloads"), body).then(reloadQueue);
actions.queue = async (button) => {
  const what = button.dataset.queue;
  const row = button.closest("[data-place]");
  const title = button.closest("[data-manga]");
  if (what === "chapters") {
    if (!unfolded.delete(title.dataset.manga)) unfolded.add(title.dataset.manga);
    return unfold();
  }
  if (what === "clear" && !(await sure(button.dataset.confirm, button.dataset.yes))) return;
  if (what === "up" || what === "down") return queueChange({ op: "move", chapter: +row.dataset.id, to: +row.dataset.place + (what === "up" ? -1 : 1) });
  if (what === "first" || what === "cancel_title") return queueChange({ op: what, manga: +title.dataset.manga });
  if (what === "retry") return queueChange({ op: "retry", chapters: button.dataset.chapters.split(",").map(Number) });
  return queueChange({ op: what });
};
queue?.addEventListener("dragstart", (e) => {
  dragging = e.target.closest(".queue-row");
  if (!dragging) return;
  e.dataTransfer.effectAllowed = "move";
  e.dataTransfer.setData("text/plain", dragging.dataset.id);
  dragging.classList.add("opacity-50");
});
queue?.addEventListener("dragover", (e) => {
  if (dragging && e.target.closest(".queue-row")) e.preventDefault();
});
queue?.addEventListener("drop", async (e) => {
  const target = e.target.closest(".queue-row");
  if (!dragging || !target || target === dragging) return;
  e.preventDefault();
  const moving = dragging;
  dragging = null;
  try {
    await queueChange({ op: "move", chapter: +moving.dataset.id, to: +target.dataset.place });
  } catch {
    notice(tx("js-downloads-not-done"));
  }
});
queue?.addEventListener("dragend", () => {
  dragging?.classList.remove("opacity-50");
  dragging = null;
});

/* ---- new chapters downloaded by Suwayomi ---- */
document.getElementById("auto-download")?.addEventListener("change", async ({ target }) => {
  target.disabled = true;
  try {
    await send(at("/api/check-settings"), { autoDownloadNewChapters: target.checked });
    document.getElementById("auto-download-categories").hidden = !target.checked;
  } catch {
    target.checked = !target.checked;
    notice(tx("js-downloads-not-done"));
  }
  target.disabled = false;
});

actions.do = async (button, row) => {
  await change([+row.dataset.id], button.dataset.do);
  if (button.dataset.do === "cancel") row.remove();
};
// One menu for all titles on the server: it takes the title it was opened for.
document.addEventListener("click", (e) => {
  const title = e.target.closest("[data-open=stored-menu]")?.closest("[data-id]");
  if (!title) return;
  const menu = document.getElementById("stored-menu"), read = menu.querySelector("[data-prune=read]");
  menu.dataset.id = title.dataset.id;
  document.getElementById("stored-menu-title").textContent = title.dataset.name;
  read.disabled = title.dataset.spare === "0";
  read.dataset.confirm = title.dataset.sureRead;
  menu.querySelector("[data-prune=all]").dataset.confirm = title.dataset.sureAll;
});
actions.prune = async (button, row) => {
  if (!(await sure(button.dataset.confirm, button.dataset.yes))) return;
  await send(at("/api/prune"), { manga: row ? +row.dataset.id : null, all: button.dataset.prune === "all" });
  location.reload();
  return "keep";
};
