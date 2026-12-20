"use strict";
// Moving a title to another source.
// On the server, which goes on when the page is closed; the new title's page shows how far it is
// and loads again once it is done.
actions.moveFrom = async (button) => {
  await startWork({ action: "move", from: +button.dataset.moveFrom, to: +button.dataset.moveTo });
  location.replace(at(`/m/${button.dataset.moveTo}`));
  return "keep";
};

/* ---- many titles at once ---- */
const start = document.getElementById("move-start");
if (start) {
  const order = document.getElementById("move-sources");
  order.addEventListener("click", (e) => {
    const button = e.target.closest("[data-step]");
    if (!button) return;
    const item = button.closest("li");
    const other = +button.dataset.step < 0 ? item.previousElementSibling : item.nextElementSibling;
    if (!other) return;
    if (+button.dataset.step < 0) other.before(item); else other.after(item);
    button.focus();
  });
  start.addEventListener("submit", async (e) => {
    e.preventDefault();
    const sources = [...order.children].filter((li) => li.querySelector("input").checked).map((li) => li.dataset.source);
    if (!sources.length) return notice(tx("js-browse-choose-source"));
    const titles = start.dataset.titles.split(",").map(Number);
    try {
      await send(at("/api/moves"), { titles, sources });
      location.href = at("/moves");
    } catch {
      notice(tx("js-browse-failed"));
    }
  });
}

const list = document.getElementById("moves");
if (list) {
  const refresh = async () => {
    try {
      const reply = await fetch(list.dataset.poll);
      if (reply.ok) list.innerHTML = await reply.text();
    } catch { /* the next round tries again */ }
  };
  // While titles are looked for or moved, the list follows.
  setInterval(() => { if (!document.hidden && list.querySelector("[data-busy]")) refresh(); }, 2000);
  list.addEventListener("click", async (e) => {
    const button = e.target.closest("[data-move-item], [data-moves-all]");
    if (!button) return;
    button.disabled = true;
    try {
      if (button.dataset.moveItem) {
        await send(at("/api/moves/item"), { old: +button.closest("[data-old]").dataset.old, action: button.dataset.moveItem });
      } else {
        await send(at("/api/moves/all"), { op: button.dataset.movesAll });
      }
      await refresh();
    } catch {
      button.disabled = false;
      notice(tx("js-browse-failed"));
    }
  });
}

actions.listChoose = async (button) => {
  await send(at("/api/moves/item"), { old: +button.dataset.old, action: "choose", new: +button.dataset.listChoose });
  location.href = at("/moves");
  return "keep";
};
