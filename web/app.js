"use strict";
// What every page but the reader shares. Each page adds its own script for the rest.
const send = (url, body) =>
  fetch(url, { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) })
    .then((reply) => { if (!reply.ok) throw new Error(reply.status); markChanged(); });
const change = (ids, action) => send("/api/chapters", { ids, action });

const category = (body) => send("/api/category", body);

/* ---- buttons: data-<action> runs what a page script put in `actions` ---- */
// An action returns "keep" to leave the button disabled, for example while it is queued.
const actions = {
  reload: () => location.reload(),
  mangaDo: async (button, row) => {
    if (button.dataset.confirm && !confirm(button.dataset.confirm)) return;
    await send("/api/manga", { id: +row.dataset.id, action: button.dataset.mangaDo });
    button.dataset.after ? location.assign(button.dataset.after) : location.reload();
    return "keep";
  },
};
document.addEventListener("click", async (e) => {
  const button = e.target.closest("button");
  if (!button || button.closest("dialog, #automation, #device")) return;
  const name = Object.keys(actions).find((key) => key in button.dataset);
  if (!name) return;
  button.disabled = true;
  try {
    if ((await actions[name](button, button.closest("[data-id]"))) === "keep") return;
  } catch {
    alert("That did not work. Please try again.");
  }
  button.disabled = false;
});

/* ---- menus that open an address ---- */
for (const menu of document.querySelectorAll("[data-go]")) menu.addEventListener("change", () => location.replace(menu.value));
addEventListener("pageshow", () => {
  // A page restored from memory still shows the choice that led away from it.
  for (const menu of document.querySelectorAll("[data-go]")) {
    menu.selectedIndex = Math.max(0, [...menu.options].findIndex((option) => option.defaultSelected));
  }
});

/* ---- always, never or as usual: what Suwayomi does with a category ---- */
document.addEventListener("change", async ({ target }) => {
  if (!target.matches("select[data-include]")) return;
  target.disabled = true;
  try {
    await send("/api/categories/include", { id: +target.dataset.category, what: target.dataset.include, value: target.value });
  } catch {
    alert("That did not work. Please try again.");
  }
  target.disabled = false;
});
